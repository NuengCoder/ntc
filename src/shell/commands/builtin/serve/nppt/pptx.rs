//! PPTX reader for `serve nppt`.
//!
//! Parses the PresentationML package into the shared slide model: slide size,
//! shapes, solid fills, outlines, text bodies, image fills/crops, groups and
//! hyperlinks. It supports the DrawingML subset used by PowerPoint decks like
//! `report.pptx` and is forgiving about unsupported elements (they are
//! skipped, not fatal).

use super::model::{
    AssetInfo, Crop, ImageRef, Paragraph, Presentation, Shape, Slide, TextBox, TextRun,
};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::Read;
use std::path::Path;

const EMU_PER_PX: f64 = 9525.0;
const MAX_MEDIA_BYTES: u64 = 64 * 1024 * 1024;

// ── XML tree helper ──────────────────────────────────────────────────────

#[derive(Debug, Clone)]
enum XmlChild {
    Text(String),
    Elem(XmlElem),
}

#[derive(Debug, Clone)]
struct XmlElem {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<XmlChild>,
}

fn local(name: &str) -> &str {
    name.rsplit_once(':').map(|(_, b)| b).unwrap_or(name)
}

impl XmlElem {
    fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| local(k).eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    /// Attribute that has a namespace prefix (e.g. `r:id` on `p:sldId`,
    /// where a plain `id` attribute also exists).
    fn attr_prefixed(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k.contains(':') && local(k).eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    fn child_elems(&self) -> impl Iterator<Item = &XmlElem> {
        self.children.iter().filter_map(|c| match c {
            XmlChild::Elem(e) => Some(e),
            _ => None,
        })
    }

    fn child(&self, tag: &str) -> Option<&XmlElem> {
        self.child_elems().find(|e| local(&e.name) == tag)
    }

    fn text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&mut out);
        out
    }

    fn collect_text(&self, out: &mut String) {
        for c in &self.children {
            match c {
                XmlChild::Text(t) => out.push_str(t),
                XmlChild::Elem(e) => e.collect_text(out),
            }
        }
    }

    fn find_descendant(&self, tag: &str) -> Option<&XmlElem> {
        if let Some(c) = self.child(tag) {
            return Some(c);
        }
        for c in self.child_elems() {
            if let Some(found) = c.find_descendant(tag) {
                return Some(found);
            }
        }
        None
    }
}

fn decode_entity_ref(ent: &str) -> Option<String> {
    match ent {
        "amp" => Some("&".to_string()),
        "lt" => Some("<".to_string()),
        "gt" => Some(">".to_string()),
        "quot" => Some("\"".to_string()),
        "apos" => Some("'".to_string()),
        _ if ent.starts_with("#x") || ent.starts_with("#X") => u32::from_str_radix(&ent[2..], 16)
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string()),
        _ if ent.starts_with('#') => ent[1..]
            .parse::<u32>()
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string()),
        _ => None,
    }
}

fn unescape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '&' {
            out.push(c);
            continue;
        }
        let mut ent = String::new();
        while let Some(&n) = chars.peek() {
            if n == ';' {
                chars.next();
                break;
            }
            if ent.len() > 12 {
                break;
            }
            ent.push(n);
            chars.next();
        }
        if let Some(d) = decode_entity_ref(&ent) {
            out.push_str(&d);
        } else {
            out.push('&');
            out.push_str(&ent);
        }
    }
    out
}

fn parse_xml(input: &str) -> Result<Vec<XmlChild>, String> {
    let mut reader = Reader::from_str(input);
    reader.config_mut().trim_text(false);
    let root = XmlElem {
        name: String::new(),
        attrs: Vec::new(),
        children: Vec::new(),
    };
    let mut stack: Vec<XmlElem> = vec![root];
    loop {
        let ev = match reader.read_event() {
            Ok(ev) => ev,
            Err(e) => return Err(format!("XML parse error: {}", e)),
        };
        match ev {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(ev, Event::Empty(_));
                let name = e.name().as_ref().to_ascii_lowercase();
                let mut attrs = Vec::new();
                for attr in e.attributes().with_checks(false).flatten() {
                    let key = attr.key.as_ref().to_ascii_lowercase();
                    let raw = attr.value.to_string();
                    attrs.push((key, unescape_xml(&raw)));
                }
                let elem = XmlElem {
                    name,
                    attrs,
                    children: Vec::new(),
                };
                if empty {
                    if let Some(top) = stack.last_mut() {
                        top.children.push(XmlChild::Elem(elem));
                    }
                } else {
                    stack.push(elem);
                }
            }
            Event::End(_) => {
                if stack.len() > 1 {
                    let done = stack.pop().unwrap();
                    if let Some(top) = stack.last_mut() {
                        top.children.push(XmlChild::Elem(done));
                    }
                }
            }
            Event::Text(t) => {
                let text = unescape_xml(t.as_ref());
                if let Some(top) = stack.last_mut() {
                    top.children.push(XmlChild::Text(text));
                }
            }
            Event::CData(t) => {
                let text = t.as_ref().to_string();
                if let Some(top) = stack.last_mut() {
                    top.children.push(XmlChild::Text(text));
                }
            }
            Event::GeneralRef(r) => {
                let name = r.into_inner();
                let text = decode_entity_ref(&name).unwrap_or_else(|| format!("&{};", name));
                if let Some(top) = stack.last_mut() {
                    top.children.push(XmlChild::Text(text));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(stack
        .into_iter()
        .next()
        .map(|r| r.children)
        .unwrap_or_default())
}

fn root_elem(children: &[XmlChild]) -> Option<&XmlElem> {
    children.iter().find_map(|c| match c {
        XmlChild::Elem(e) => Some(e),
        _ => None,
    })
}

// ── ZIP helpers ──────────────────────────────────────────────────────────

fn zip_actual_name<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Option<String> {
    let mut found = None;
    for n in zip.file_names() {
        if n == name {
            return Some(n.to_string());
        }
        if found.is_none() && n.eq_ignore_ascii_case(name) {
            found = Some(n.to_string());
        }
    }
    found
}

fn read_zip_text<R: Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
    name: &str,
) -> Option<String> {
    let actual = zip_actual_name(zip, name)?;
    let mut f = zip.by_name(&actual).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    let s = String::from_utf8_lossy(&buf);
    Some(s.trim_start_matches('\u{feff}').to_string())
}

fn rels_path_for(part: &str) -> String {
    match part.rsplit_once('/') {
        Some((dir, file)) => format!("{}/_rels/{}.rels", dir, file),
        None => format!("_rels/{}.rels", part),
    }
}

fn normalize_zip_path(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            s => out.push(s),
        }
    }
    out.join("/")
}

fn resolve_target(base_part: &str, target: &str) -> String {
    if let Some(rest) = target.strip_prefix('/') {
        return normalize_zip_path(rest);
    }
    let dir = base_part.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    if dir.is_empty() {
        normalize_zip_path(target)
    } else {
        normalize_zip_path(&format!("{}/{}", dir, target))
    }
}

#[derive(Debug, Clone)]
struct Rel {
    target: String,
    external: bool,
}

fn parse_rels<R: Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
    part: &str,
) -> HashMap<String, Rel> {
    let mut out = HashMap::new();
    let Some(text) = read_zip_text(zip, &rels_path_for(part)) else {
        return out;
    };
    let Ok(children) = parse_xml(&text) else {
        return out;
    };
    let Some(root) = root_elem(&children) else {
        return out;
    };
    for rel in root.child_elems() {
        if local(&rel.name) != "relationship" {
            continue;
        }
        let Some(id) = rel.attr("id") else { continue };
        let Some(target) = rel.attr("target") else { continue };
        let external = rel
            .attr("targetmode")
            .map(|m| m.eq_ignore_ascii_case("external"))
            .unwrap_or(false);
        let resolved = if external {
            target.to_string()
        } else {
            resolve_target(part, target)
        };
        out.insert(
            id.to_string(),
            Rel {
                target: resolved,
                external,
            },
        );
    }
    out
}

// ── Theme & colors ───────────────────────────────────────────────────────

#[derive(Debug, Clone)]
struct Theme {
    colors: HashMap<String, String>,
    clr_map: HashMap<String, String>,
    major_latin: String,
    major_ea: String,
    minor_latin: String,
    minor_ea: String,
}

impl Default for Theme {
    fn default() -> Self {
        let mut colors = HashMap::new();
        for (k, v) in [
            ("dk1", "000000"),
            ("lt1", "FFFFFF"),
            ("dk2", "44546A"),
            ("lt2", "E7E6E6"),
            ("accent1", "4472C4"),
            ("accent2", "ED7D31"),
            ("accent3", "A5A5A5"),
            ("accent4", "FFC000"),
            ("accent5", "5B9BD5"),
            ("accent6", "70AD47"),
            ("hlink", "0563C1"),
            ("folhlink", "954F72"),
        ] {
            colors.insert(k.to_string(), v.to_string());
        }
        let mut clr_map = HashMap::new();
        for (k, v) in [
            ("bg1", "lt1"),
            ("tx1", "dk1"),
            ("bg2", "lt2"),
            ("tx2", "dk2"),
            ("accent1", "accent1"),
            ("accent2", "accent2"),
            ("accent3", "accent3"),
            ("accent4", "accent4"),
            ("accent5", "accent5"),
            ("accent6", "accent6"),
            ("hlink", "hlink"),
            ("folhlink", "folhlink"),
        ] {
            clr_map.insert(k.to_string(), v.to_string());
        }
        Theme {
            colors,
            clr_map,
            major_latin: "Calibri Light".to_string(),
            major_ea: "DengXian Light".to_string(),
            minor_latin: "Calibri".to_string(),
            minor_ea: "DengXian".to_string(),
        }
    }
}

fn norm_font_name(name: &str) -> String {
    let t = name.trim();
    match t {
        "等线" => "DengXian".to_string(),
        "等线 Light" => "DengXian Light".to_string(),
        "微软雅黑" => "Microsoft YaHei".to_string(),
        "微软雅黑 Light" => "Microsoft YaHei Light".to_string(),
        _ => t.to_string(),
    }
}

fn color_hex_node(el: &XmlElem) -> Option<String> {
    match local(&el.name) {
        "srgbclr" => Some(el.attr("val")?.trim_start_matches('#').to_ascii_uppercase()),
        "sysclr" => {
            let val = el
                .attr("lastclr")
                .or_else(|| el.attr("val"))
                .unwrap_or("000000");
            let v = val.trim_start_matches('#').to_ascii_uppercase();
            if v.len() == 6 {
                Some(v)
            } else {
                match v.as_str() {
                    "WINDOW" | "WINDOWTEXT" => None,
                    _ => None,
                }
            }
        }
        "prstclr" => match el.attr("val")?.to_ascii_lowercase().as_str() {
            "white" => Some("FFFFFF".to_string()),
            "black" => Some("000000".to_string()),
            "red" => Some("FF0000".to_string()),
            "green" => Some("008000".to_string()),
            "blue" => Some("0000FF".to_string()),
            "gray" | "grey" => Some("808080".to_string()),
            _ => None,
        },
        _ => None,
    }
}

fn scheme_color_name(el: &XmlElem) -> Option<String> {
    match local(&el.name) {
        "schemeclr" => Some(el.attr("val")?.to_ascii_lowercase()),
        _ => None,
    }
}

fn format_color(hex: &str, alpha: Option<f64>) -> String {
    let h = hex.trim_start_matches('#');
    let hex6 = if h.len() >= 6 { &h[..6] } else { "000000" };
    let r = u8::from_str_radix(&hex6[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex6[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex6[4..6], 16).unwrap_or(0);
    match alpha {
        Some(a) if a < 0.999 => format!("rgba({},{},{},{:.3})", r, g, b, a),
        _ => format!("#{:02X}{:02X}{:02X}", r, g, b),
    }
}

fn parse_color_node(el: &XmlElem, theme: &Theme) -> Option<String> {
    let alpha = el
        .child("alpha")
        .and_then(|a| a.attr("val"))
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| (v / 100000.0).clamp(0.0, 1.0));
    if let Some(name) = scheme_color_name(el) {
        let mapped = theme
            .clr_map
            .get(&name)
            .map(|s| s.as_str())
            .unwrap_or(name.as_str());
        let hex = theme
            .colors
            .get(mapped)
            .or_else(|| theme.colors.get(&name))
            .cloned()
            .unwrap_or_else(|| "000000".to_string());
        return Some(format_color(&hex, alpha));
    }
    if local(&el.name) == "sysclr" {
        let raw = el.attr("lastclr").unwrap_or("000000").to_string();
        let hex = if raw.eq_ignore_ascii_case("window") {
            "FFFFFF".to_string()
        } else if raw.eq_ignore_ascii_case("windowtext") {
            "000000".to_string()
        } else {
            raw
        };
        return Some(format_color(&hex, alpha));
    }
    color_hex_node(el).map(|hex| format_color(&hex, alpha))
}

fn parse_color_container(el: &XmlElem, theme: &Theme) -> Option<String> {
    for c in el.child_elems() {
        if matches!(
            local(&c.name),
            "srgbclr" | "schemeclr" | "sysclr" | "prstclr"
        ) {
            return parse_color_node(c, theme);
        }
    }
    None
}

fn parse_solid_fill(parent: &XmlElem, theme: &Theme) -> Option<String> {
    if parent.child("nofill").is_some() {
        return None;
    }
    let sf = parent.child("solidfill")?;
    parse_color_container(sf, theme)
}

fn resolve_theme_font(raw: &str, theme: &Theme) -> String {
    let t = raw.trim();
    match t {
        "+mj-lt" => theme.major_latin.clone(),
        "+mn-lt" => theme.minor_latin.clone(),
        "+mj-ea" => theme.major_ea.clone(),
        "+mn-ea" => theme.minor_ea.clone(),
        "+mj-cs" => theme.major_latin.clone(),
        "+mn-cs" => theme.minor_latin.clone(),
        _ => norm_font_name(t),
    }
}

fn read_theme<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>) -> Theme {
    let mut theme = Theme::default();
    // Find the master's theme relationship if present.
    let mut theme_part = "ppt/theme/theme1.xml".to_string();
    let master_part = "ppt/slideMasters/slideMaster1.xml";
    if let Some(rels_text) = read_zip_text(zip, &rels_path_for(master_part)) {
        if let Ok(children) = parse_xml(&rels_text) {
            if let Some(root) = root_elem(&children) {
                for rel in root.child_elems() {
                    let kind = rel.attr("type").unwrap_or("");
                    if kind.ends_with("/theme") {
                        if let Some(t) = rel.attr("target") {
                            theme_part = resolve_target(master_part, t);
                            break;
                        }
                    }
                }
            }
        }
    }
    // Master color map (bg1 -> lt1, tx1 -> dk1, ...).
    if let Some(text) = read_zip_text(zip, master_part) {
        if let Ok(children) = parse_xml(&text) {
            if let Some(root) = root_elem(&children) {
                if let Some(cmap) = root.find_descendant("clrmap") {
                    for (k, v) in &cmap.attrs {
                        let key = local(k).to_ascii_lowercase();
                        if !key.is_empty() && !key.starts_with("xmlns") && key != "name" {
                            theme.clr_map.insert(key, v.to_ascii_lowercase());
                        }
                    }
                }
            }
        }
    }
    let Some(text) = read_zip_text(zip, &theme_part) else {
        return theme;
    };
    let Ok(children) = parse_xml(&text) else {
        return theme;
    };
    let Some(root) = root_elem(&children) else {
        return theme;
    };
    if let Some(scheme) = root.find_descendant("clrscheme") {
        for entry in scheme.child_elems() {
            let key = local(&entry.name).to_ascii_lowercase();
            for c in entry.child_elems() {
                if let Some(hex) = color_hex_node(c) {
                    theme.colors.insert(key.clone(), hex);
                    break;
                }
            }
        }
    }
    if let Some(font_scheme) = root.find_descendant("fontscheme") {
        let parse_group = |tag: &str| -> Option<(String, String)> {
            let group = font_scheme.child(tag)?;
            let latin = group
                .child("latin")
                .and_then(|e| e.attr("typeface"))
                .map(norm_font_name)
                .unwrap_or_default();
            let mut ea = group
                .child("ea")
                .and_then(|e| e.attr("typeface"))
                .map(norm_font_name)
                .unwrap_or_default();
            if ea.is_empty() {
                if let Some(hans) = group.child_elems().find(|e| {
                    local(&e.name) == "font"
                        && e.attr("script")
                            .map(|s| s.eq_ignore_ascii_case("Hans"))
                            .unwrap_or(false)
                }) {
                    ea = hans.attr("typeface").map(norm_font_name).unwrap_or_default();
                }
            }
            Some((latin, ea))
        };
        if let Some((l, e)) = parse_group("majorfont") {
            if !l.is_empty() {
                theme.major_latin = l;
            }
            if !e.is_empty() {
                theme.major_ea = e;
            }
        }
        if let Some((l, e)) = parse_group("minorfont") {
            if !l.is_empty() {
                theme.minor_latin = l;
            }
            if !e.is_empty() {
                theme.minor_ea = e;
            }
        }
    }
    theme
}

// ── Text style parsing ───────────────────────────────────────────────────

#[derive(Debug, Clone)]
struct RunProps {
    size: f64,
    bold: bool,
    italic: bool,
    underline: bool,
    color: String,
    latin: String,
    ea: String,
    spacing: f64,
    link: Option<String>,
}

impl RunProps {
    fn base(theme: &Theme) -> Self {
        RunProps {
            size: 24.0,
            bold: false,
            italic: false,
            underline: false,
            color: "#000000".to_string(),
            latin: theme.minor_latin.clone(),
            ea: theme.minor_ea.clone(),
            spacing: 0.0,
            link: None,
        }
    }

    fn font_css(&self) -> String {
        let l = self.latin.trim();
        let e = self.ea.trim();
        if !l.is_empty() && !e.is_empty() && !l.eq_ignore_ascii_case(e) {
            format!("{}, {}", l, e)
        } else if !l.is_empty() {
            l.to_string()
        } else if !e.is_empty() {
            e.to_string()
        } else {
            "sans-serif".to_string()
        }
    }
}

fn apply_rpr(
    base: &mut RunProps,
    rpr: &XmlElem,
    theme: &Theme,
    rels: &HashMap<String, Rel>,
) {
    if let Some(v) = rpr.attr("sz").and_then(|s| s.trim().parse::<f64>().ok()) {
        base.size = (v / 75.0).max(1.0);
    }
    if let Some(v) = rpr.attr("b") {
        base.bold = v != "0" && !v.eq_ignore_ascii_case("false");
    }
    if let Some(v) = rpr.attr("i") {
        base.italic = v != "0" && !v.eq_ignore_ascii_case("false");
    }
    if let Some(v) = rpr.attr("u") {
        base.underline = v != "none" && v != "0";
    }
    if let Some(v) = rpr.attr("spc").and_then(|s| s.trim().parse::<f64>().ok()) {
        base.spacing = v / 75.0;
    }
    if let Some(sf) = rpr.child("solidfill") {
        if let Some(c) = parse_color_container(sf, theme) {
            base.color = c;
        }
    }
    if let Some(latin) = rpr.child("latin") {
        if let Some(f) = latin.attr("typeface") {
            let resolved = resolve_theme_font(f, theme);
            if !resolved.is_empty() {
                base.latin = resolved;
            }
        }
    }
    if let Some(ea) = rpr.child("ea") {
        if let Some(f) = ea.attr("typeface") {
            let resolved = resolve_theme_font(f, theme);
            if !resolved.is_empty() {
                base.ea = resolved;
            }
        }
    }
    if let Some(link) = rpr.child("hlinkclick") {
        if let Some(rid) = link.attr_prefixed("id").or_else(|| link.attr("id")) {
            if let Some(rel) = rels.get(rid) {
                if rel.external {
                    base.link = Some(rel.target.clone());
                }
            }
        }
    }
}

fn parse_text_body(
    txbody: &XmlElem,
    theme: &Theme,
    defaults: &RunProps,
    rels: &HashMap<String, Rel>,
    shape_link: Option<&str>,
) -> Option<TextBox> {
    let body_pr = txbody.child("bodypr");
    let inset = |key: &str, default_emu: f64| -> f64 {
        body_pr
            .and_then(|b| b.attr(key))
            .and_then(|v| v.trim().parse::<f64>().ok())
            .unwrap_or(default_emu)
            / EMU_PER_PX
    };
    let inset_left = inset("lins", 91440.0);
    let inset_top = inset("tins", 45720.0);
    let inset_right = inset("rins", 91440.0);
    let inset_bottom = inset("bins", 45720.0);
    let wrap = body_pr
        .and_then(|b| b.attr("wrap"))
        .map(|w| !w.eq_ignore_ascii_case("none"))
        .unwrap_or(true);
    let anchor = match body_pr.and_then(|b| b.attr("anchor")).unwrap_or("t") {
        "ctr" => "middle",
        "b" => "bottom",
        _ => "top",
    };
    let font_scale = body_pr
        .and_then(|b| b.child("normautofit"))
        .and_then(|n| n.attr("fontscale"))
        .and_then(|v| v.trim().parse::<f64>().ok())
        .map(|v| (v / 100000.0).clamp(0.01, 1.0))
        .unwrap_or(1.0);

    let mut paragraphs = Vec::new();
    for p in txbody.child_elems() {
        if local(&p.name) != "p" {
            continue;
        }
        let mut base = defaults.clone();
        let ppr = p.child("ppr");
        if let Some(ppr) = ppr {
            if let Some(def) = ppr.child("defrpr") {
                apply_rpr(&mut base, def, theme, rels);
            }
        }
        if let Some(ppr) = ppr {
            // Paragraph-level hyperlink fallback.
            if base.link.is_none() {
                if let Some(link) = ppr.child("hlinkclick") {
                    if let Some(rid) = link.attr_prefixed("id").or_else(|| link.attr("id")) {
                        if let Some(rel) = rels.get(rid) {
                            if rel.external {
                                base.link = Some(rel.target.clone());
                            }
                        }
                    }
                }
            }
        }
        let align = match ppr
            .and_then(|ppr| ppr.attr("algn"))
            .map(|s| s.to_ascii_lowercase())
            .as_deref()
        {
            Some("ctr") => "center",
            Some("r") => "right",
            Some("just") | Some("dist") => "justify",
            _ => "left",
        };
        let mut line_pct = 1.0_f64;
        let mut space_before = 0.0_f64;
        let mut space_after = 0.0_f64;
        let latin_ln_brk = ppr
            .and_then(|p| p.attr("latinlnbrk"))
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        if let Some(ppr) = ppr {
            if let Some(lnspc) = ppr.child("lnspc") {
                if let Some(pct) = lnspc.child("spcpct") {
                    if let Some(v) = pct.attr("val").and_then(|s| s.parse::<f64>().ok()) {
                        line_pct = (v / 100000.0).max(0.05);
                    }
                }
            }
            if let Some(before) = ppr.child("spcbef") {
                if let Some(pts) = before.child("spcpts") {
                    if let Some(v) = pts.attr("val").and_then(|s| s.parse::<f64>().ok()) {
                        space_before = v / 75.0;
                    }
                }
            }
            if let Some(after) = ppr.child("spcaft") {
                if let Some(pts) = after.child("spcpts") {
                    if let Some(v) = pts.attr("val").and_then(|s| s.parse::<f64>().ok()) {
                        space_after = v / 75.0;
                    }
                }
            }
        }

        let mut runs: Vec<TextRun> = Vec::new();
        for node in p.child_elems() {
            let tag = local(&node.name);
            if tag != "r" && tag != "fld" && tag != "br" {
                continue;
            }
            let mut st = base.clone();
            if let Some(rpr) = node.child("rpr") {
                apply_rpr(&mut st, rpr, theme, rels);
            }
            if st.link.is_none() {
                if let Some(link) = shape_link {
                    st.link = Some(link.to_string());
                }
            }
            let text = if tag == "br" {
                "\n".to_string()
            } else {
                node.child("t").map(|t| t.text()).unwrap_or_default()
            };
            if text.is_empty() {
                continue;
            }
            runs.push(TextRun {
                text,
                font: st.font_css(),
                size: st.size * font_scale,
                bold: st.bold,
                italic: st.italic,
                underline: st.underline,
                color: st.color.clone(),
                spacing: st.spacing * font_scale,
                link: st.link.clone(),
            });
        }
        // Keep whitespace-only runs (blank lines in code cards); skip only
        // paragraphs with no runs at all.
        let has_text = runs.iter().any(|r| !r.text.is_empty());
        if !has_text {
            continue;
        }
        let max_size = runs
            .iter()
            .map(|r| r.size)
            .fold(0.0_f64, |a, b| a.max(b));
        if max_size <= 0.0 {
            continue;
        }
        let line_height = max_size * line_pct * 1.2;
        paragraphs.push(Paragraph {
            align: align.to_string(),
            line_height,
            space_before,
            space_after,
            latin_ln_brk,
            runs,
        });
    }
    if paragraphs.is_empty() {
        return None;
    }
    Some(TextBox {
        inset_left,
        inset_top,
        inset_right,
        inset_bottom,
        wrap,
        anchor: anchor.to_string(),
        paragraphs,
    })
}

fn parse_default_run_props(root: &XmlElem, theme: &Theme) -> RunProps {
    let mut base = RunProps::base(theme);
    if let Some(defaults) = root.child("defaulttextstyle") {
        if let Some(def) = defaults.find_descendant("defrpr") {
            apply_rpr(&mut base, def, theme, &HashMap::new());
        }
    }
    base
}

// ── Shape parsing ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
struct Xform {
    ox: f64,
    oy: f64,
    sx: f64,
    sy: f64,
}

impl Xform {
    fn identity() -> Self {
        Xform {
            ox: 0.0,
            oy: 0.0,
            sx: 1.0,
            sy: 1.0,
        }
    }

    fn map_x(&self, emu: f64) -> f64 {
        self.ox + emu * self.sx
    }

    fn map_y(&self, emu: f64) -> f64 {
        self.oy + emu * self.sy
    }
}

fn child_f64(el: &XmlElem, key: &str) -> Option<f64> {
    el.attr(key)
        .and_then(|v| v.trim().parse::<f64>().ok())
}

fn parse_xfrm(xfrm: &XmlElem) -> Option<(f64, f64, f64, f64)> {
    let off = xfrm.child("off")?;
    let ext = xfrm.child("ext")?;
    Some((
        child_f64(off, "x").unwrap_or(0.0),
        child_f64(off, "y").unwrap_or(0.0),
        child_f64(ext, "cx").unwrap_or(0.0),
        child_f64(ext, "cy").unwrap_or(0.0),
    ))
}

fn parse_radius(geom: Option<&XmlElem>, w_px: f64, h_px: f64) -> Option<f64> {
    let geom = geom?;
    if !geom.attr("prst").map(|p| p.eq_ignore_ascii_case("roundRect")).unwrap_or(false) {
        return None;
    }
    let adj = geom
        .child("avlst")
        .and_then(|av| av.child("gd"))
        .and_then(|gd| gd.attr("fmla"))
        .and_then(|f| f.split_whitespace().nth(1))
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(16667.0)
        .clamp(0.0, 50000.0);
    let radius = (adj / 100000.0) * w_px.min(h_px);
    Some(radius)
}

fn parse_geom_name(geom: Option<&XmlElem>) -> String {
    geom.and_then(|g| g.attr("prst"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "rect".to_string())
}

fn parse_rotation(xfrm: &XmlElem) -> f64 {
    child_f64(xfrm, "rot").unwrap_or(0.0) / 60000.0
}

fn parse_line(sp_pr: &XmlElem, xf: &Xform, theme: &Theme) -> (Option<String>, Option<f64>) {
    let Some(ln) = sp_pr.child("ln") else {
        return (None, None);
    };
    if ln.child("nofill").is_some() {
        return (None, None);
    }
    let Some(sf) = ln.child("solidfill") else {
        return (None, None);
    };
    let Some(color) = parse_color_container(sf, theme) else {
        return (None, None);
    };
    let w_emu = child_f64(ln, "w").unwrap_or(12700.0);
    let scale = (xf.sx.abs() + xf.sy.abs()) / 2.0;
    (Some(color), Some((w_emu / EMU_PER_PX) * scale))
}

struct ParseCtx<'a> {
    theme: &'a Theme,
    defaults: &'a RunProps,
    rels: &'a HashMap<String, Rel>,
    assets: &'a mut BTreeMap<String, AssetInfo>,
}

fn shape_link_from_cnv(cnv: Option<&XmlElem>, rels: &HashMap<String, Rel>) -> Option<String> {
    let click = cnv?.child("hlinkclick")?;
    let rid = click.attr_prefixed("id").or_else(|| click.attr("id"))?;
    rels.get(rid).filter(|r| r.external).map(|r| r.target.clone())
}

fn parse_sp(
    sp: &XmlElem,
    ctx: &mut ParseCtx,
    xform: &Xform,
    out: &mut Vec<Shape>,
) {
    let Some(sp_pr) = sp.child("sppr") else {
        return;
    };
    let Some(xfrm) = sp_pr.child("xfrm") else {
        return;
    };
    let Some((ox, oy, cx, cy)) = parse_xfrm(xfrm) else {
        return;
    };
    let x = xform.map_x(ox) / EMU_PER_PX;
    let y = xform.map_y(oy) / EMU_PER_PX;
    let w = (cx * xform.sx) / EMU_PER_PX;
    let h = (cy * xform.sy) / EMU_PER_PX;
    if !(w.is_finite() && h.is_finite() && x.is_finite() && y.is_finite()) {
        return;
    }
    let geom = sp_pr.child("prstgeom");
    let geom_name = parse_geom_name(geom);
    let radius = parse_radius(geom, w, h);
    let rotation = parse_rotation(xfrm);
    let fill = parse_solid_fill(sp_pr, ctx.theme);
    let (stroke, stroke_width) = parse_line(sp_pr, xform, ctx.theme);

    let cnv = sp
        .child("nvsppr")
        .and_then(|nv| nv.child("cnvpr"))
        .or_else(|| sp.child("nvcxnsppr").and_then(|nv| nv.child("cnvpr")));
    let id = cnv.and_then(|c| c.attr("id")).unwrap_or("").to_string();
    let name = cnv.and_then(|c| c.attr("name")).unwrap_or("").to_string();
    let link = shape_link_from_cnv(cnv, ctx.rels);

    let text = sp
        .child("txbody")
        .and_then(|tb| parse_text_body(tb, ctx.theme, ctx.defaults, ctx.rels, link.as_deref()));

    if fill.is_none() && stroke.is_none() && text.is_none() {
        return;
    }
    out.push(Shape {
        id,
        name,
        kind: "shape".to_string(),
        geom: geom_name,
        x,
        y,
        w,
        h,
        rotation,
        radius,
        fill,
        stroke,
        stroke_width,
        link,
        image: None,
        text,
    });
}

fn parse_pic(
    pic: &XmlElem,
    ctx: &mut ParseCtx,
    xform: &Xform,
    out: &mut Vec<Shape>,
) {
    let Some(sp_pr) = pic.child("sppr") else {
        return;
    };
    let Some(xfrm) = sp_pr.child("xfrm") else {
        return;
    };
    let Some((ox, oy, cx, cy)) = parse_xfrm(xfrm) else {
        return;
    };
    let x = xform.map_x(ox) / EMU_PER_PX;
    let y = xform.map_y(oy) / EMU_PER_PX;
    let w = (cx * xform.sx) / EMU_PER_PX;
    let h = (cy * xform.sy) / EMU_PER_PX;
    let geom = sp_pr.child("prstgeom");
    let geom_name = parse_geom_name(geom);
    let radius = parse_radius(geom, w, h);
    let rotation = parse_rotation(xfrm);
    let cnv = pic
        .child("nvpicpr")
        .and_then(|nv| nv.child("cnvpr"));
    let id = cnv.and_then(|c| c.attr("id")).unwrap_or("").to_string();
    let name = cnv.and_then(|c| c.attr("name")).unwrap_or("").to_string();
    let link = shape_link_from_cnv(cnv, ctx.rels);

    let Some(blip_fill) = pic.child("blipfill") else {
        return;
    };
    let Some(blip) = blip_fill.child("blip") else {
        return;
    };
    let Some(rid) = blip.attr_prefixed("embed").or_else(|| blip.attr("embed")) else {
        return;
    };
    let Some(rel) = ctx.rels.get(rid) else {
        return;
    };
    let asset = rel.target.clone();
    if !asset.starts_with("ppt/media/") || asset.contains("..") || asset.contains('\\') {
        return;
    }
    let mime = mime_guess::from_path(&asset)
        .first_or_octet_stream()
        .to_string();
    ctx.assets
        .entry(asset.clone())
        .or_insert(AssetInfo { mime });

    let crop = blip_fill.child("srcrect").map(|src| {
        let frac = |key: &str| -> f64 {
            child_f64(src, key)
                .map(|v| (v / 100000.0).clamp(0.0, 1.0))
                .unwrap_or(0.0)
        };
        Crop {
            l: frac("l"),
            r: frac("r"),
            t: frac("t"),
            b: frac("b"),
        }
    });
    let has_crop = crop
        .as_ref()
        .map(|c| c.l > 0.0 || c.r > 0.0 || c.t > 0.0 || c.b > 0.0)
        .unwrap_or(false);

    out.push(Shape {
        id,
        name,
        kind: "image".to_string(),
        geom: geom_name,
        x,
        y,
        w,
        h,
        rotation,
        radius,
        fill: None,
        stroke: None,
        stroke_width: None,
        link,
        image: Some(ImageRef {
            asset,
            crop: if has_crop { crop } else { None },
        }),
        text: None,
    });
}

fn parse_group(
    grp: &XmlElem,
    ctx: &mut ParseCtx,
    xform: &Xform,
    out: &mut Vec<Shape>,
) {
    let mut child_xform = *xform;
    if let Some(grp_pr) = grp.child("grpsppr") {
        if let Some(xfrm) = grp_pr.child("xfrm") {
            if let Some((ox, oy, cx, cy)) = parse_xfrm(xfrm) {
                let ch_off = xfrm.child("choff");
                let ch_ext = xfrm.child("chext");
                let ch_ox = ch_off.and_then(|e| child_f64(e, "x")).unwrap_or(0.0);
                let ch_oy = ch_off.and_then(|e| child_f64(e, "y")).unwrap_or(0.0);
                let ch_cx = ch_ext.and_then(|e| child_f64(e, "cx")).unwrap_or(cx);
                let ch_cy = ch_ext.and_then(|e| child_f64(e, "cy")).unwrap_or(cy);
                let gx = if ch_cx.abs() > 0.0001 { cx / ch_cx } else { 1.0 };
                let gy = if ch_cy.abs() > 0.0001 { cy / ch_cy } else { 1.0 };
                child_xform = Xform {
                    ox: xform.ox + (ox - ch_ox * gx) * xform.sx,
                    oy: xform.oy + (oy - ch_oy * gy) * xform.sy,
                    sx: gx * xform.sx,
                    sy: gy * xform.sy,
                };
            }
        }
    }
    for child in grp.child_elems() {
        match local(&child.name) {
            "sp" => parse_sp(child, ctx, &child_xform, out),
            "cxnsp" => parse_sp(child, ctx, &child_xform, out),
            "pic" => parse_pic(child, ctx, &child_xform, out),
            "grpsp" => parse_group(child, ctx, &child_xform, out),
            _ => {}
        }
    }
}

fn parse_slide(
    root: &XmlElem,
    index: u32,
    theme: &Theme,
    defaults: &RunProps,
    rels: &HashMap<String, Rel>,
    assets: &mut BTreeMap<String, AssetInfo>,
) -> Slide {
    let mut shapes = Vec::new();
    let mut background = None;
    let Some(csld) = root.child("csld") else {
        return Slide {
            index,
            background,
            shapes,
        };
    };
    if let Some(bg) = csld.child("bg") {
        if let Some(bg_pr) = bg.child("bgpr") {
            background = parse_solid_fill(bg_pr, theme);
        } else if let Some(bg_ref) = bg.child("bgref") {
            background = parse_color_container(bg_ref, theme);
        }
    }
    if let Some(sp_tree) = csld.child("sptree") {
        let mut ctx = ParseCtx {
            theme,
            defaults,
            rels,
            assets,
        };
        let xform = Xform::identity();
        for child in sp_tree.child_elems() {
            match local(&child.name) {
                "sp" => parse_sp(child, &mut ctx, &xform, &mut shapes),
                "cxnsp" => parse_sp(child, &mut ctx, &xform, &mut shapes),
                "pic" => parse_pic(child, &mut ctx, &xform, &mut shapes),
                "grpsp" => parse_group(child, &mut ctx, &xform, &mut shapes),
                _ => {}
            }
        }
    }
    Slide {
        index,
        background,
        shapes,
    }
}

// ── Public API ───────────────────────────────────────────────────────────

pub fn load_presentation(path: &Path) -> Result<Presentation, String> {
    let file = File::open(path).map_err(|e| format!("Cannot open presentation: {}", e))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| format!("Invalid PPTX file: {}", e))?;
    let theme = read_theme(&mut zip);
    let pres_part = "ppt/presentation.xml";
    let pres_text = read_zip_text(&mut zip, pres_part)
        .ok_or_else(|| "Invalid PPTX file: missing ppt/presentation.xml".to_string())?;
    let pres_children = parse_xml(&pres_text)?;
    let pres_root =
        root_elem(&pres_children).ok_or_else(|| "Invalid presentation XML".to_string())?;

    let sld_sz = pres_root.child("sldsz");
    let width_emu = sld_sz.and_then(|s| child_f64(s, "cx")).unwrap_or(12192000.0);
    let height_emu = sld_sz.and_then(|s| child_f64(s, "cy")).unwrap_or(6858000.0);
    let width = width_emu / EMU_PER_PX;
    let height = height_emu / EMU_PER_PX;

    let defaults = parse_default_run_props(pres_root, &theme);
    let pres_rels = parse_rels(&mut zip, pres_part);

    let mut slide_parts: Vec<String> = Vec::new();
    if let Some(list) = pres_root.child("sldidlst") {
        for item in list.child_elems() {
            if local(&item.name) != "sldid" {
                continue;
            }
            if let Some(rid) = item.attr_prefixed("id").or_else(|| item.attr("id")) {
                if let Some(rel) = pres_rels.get(rid) {
                    slide_parts.push(rel.target.clone());
                }
            }
        }
    }

    let mut slides = Vec::new();
    let mut assets: BTreeMap<String, AssetInfo> = BTreeMap::new();
    for (idx, part) in slide_parts.iter().enumerate() {
        let Some(text) = read_zip_text(&mut zip, part) else {
            continue;
        };
        let children = parse_xml(&text)?;
        let Some(root) = root_elem(&children) else {
            continue;
        };
        let rels = parse_rels(&mut zip, part);
        let slide = parse_slide(
            root,
            (idx + 1) as u32,
            &theme,
            &defaults,
            &rels,
            &mut assets,
        );
        slides.push(slide);
    }

    Ok(Presentation {
        format: "pptx".to_string(),
        width,
        height,
        slides,
        assets,
    })
}

pub fn read_asset(path: &Path, id: &str) -> Result<(Vec<u8>, String), String> {
    let clean = id.trim();
    if !clean.starts_with("ppt/media/")
        || clean.contains("..")
        || clean.contains('\\')
        || clean.contains('\0')
    {
        return Err("Asset is not allowed".to_string());
    }
    let file = File::open(path).map_err(|e| format!("Cannot open presentation: {}", e))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| format!("Invalid PPTX file: {}", e))?;
    let actual = zip_actual_name(&mut zip, clean).ok_or_else(|| "Asset not found".to_string())?;
    let mut entry = zip.by_name(&actual).map_err(|_| "Asset not found".to_string())?;
    if entry.size() > MAX_MEDIA_BYTES {
        return Err("Asset is too large".to_string());
    }
    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry
        .read_to_end(&mut buf)
        .map_err(|e| format!("Cannot read asset: {}", e))?;
    let mime = mime_guess::from_path(&actual)
        .first_or_octet_stream()
        .to_string();
    Ok((buf, mime))
}

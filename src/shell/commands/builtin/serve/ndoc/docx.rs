//! DOCX reader/writer for `serve ndoc`.
//!
//! Reads and writes a clean WordprocessingML package with paragraphs, runs,
//! fonts, sizes, colors, headings, lists, tables and embedded images.

use super::model::{
    compact_runs, emu_to_px, normalize_hex, normalize_model, px_to_emu, Asset, Block, BorderSpec,
    DocModel, ImageBlock, ListInfo, Page, ParaFmt, Run, RunStyle, Table, TableCell, TabStop,
};
use base64::Engine as _;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read, Write};
use std::path::Path;

const MAX_MEDIA_PART_BYTES: u64 = 64 * 1024 * 1024;

// ── XML tree helper (forgiving) ──────────────────────────────────────────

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

    fn descendants<'a>(&'a self, tag: &str, out: &mut Vec<&'a XmlElem>) {
        for c in self.child_elems() {
            if local(&c.name) == tag {
                out.push(c);
            }
            c.descendants(tag, out);
        }
    }

    fn find_descendant(&self, tag: &str) -> Option<&XmlElem> {
        let mut out = Vec::new();
        self.descendants(tag, &mut out);
        out.into_iter().next()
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
        let decoded = match ent.as_str() {
            "amp" => Some("&".to_string()),
            "lt" => Some("<".to_string()),
            "gt" => Some(">".to_string()),
            "quot" => Some("\"".to_string()),
            "apos" => Some("'".to_string()),
            _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32).map(|c| c.to_string())
            }
            _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32).map(|c| c.to_string()),
            _ => None,
        };
        if let Some(d) = decoded {
            out.push_str(&d);
        } else {
            out.push('&');
            out.push_str(&ent);
            if !ent.is_empty() || true {
                // entity had no trailing semicolon: preserve what was consumed
            }
        }
    }
    out
}

// The event loop above needs to know Empty vs Start. Re-implement cleanly
// with a separate reader pass because quick-xml events are consumed once.
fn parse_xml(input: &str) -> Result<Vec<XmlChild>, String> {
    let mut reader = Reader::from_str(input);
    let root = XmlElem {
        name: String::new(),
        attrs: Vec::new(),
        children: Vec::new(),
    };
    let mut stack: Vec<XmlElem> = vec![root];
    loop {
        let ev = match reader.read_event() {
            Ok(ev) => ev,
            Err(e) => return Err(crate::t!("cmd.serve.ndoc_msg_docx_xml_parse", e)),
        };
        match ev {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(ev, Event::Empty(_));
                let name = e.name().as_ref().to_lowercase();
                let mut attrs = Vec::new();
                for attr in e.attributes().with_checks(false).flatten() {
                    let key = attr.key.as_ref().to_lowercase();
                    let raw = attr.value.as_ref().to_string();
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

// ── DOCX reading ─────────────────────────────────────────────────────────

fn read_zip_text<R: Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
    name: &str,
) -> Option<String> {
    let actual = {
        let mut found = None;
        for n in zip.file_names() {
            if n == name {
                found = Some(n.to_string());
                break;
            }
            if found.is_none() && n.eq_ignore_ascii_case(name) {
                found = Some(n.to_string());
            }
        }
        found?
    };
    let mut f = zip.by_name(&actual).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    let s = String::from_utf8_lossy(&buf).trim_start_matches('\u{feff}').to_string();
    Some(s)
}

/// Remove characters that are illegal in XML 1.0 (some Word producers leave
/// stray control characters in document.xml, which makes strict parsers fail).
fn clean_xml_text(s: &str) -> String {
    if !s
        .chars()
        .any(|c| (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r')
    {
        return s.to_string();
    }
    s.chars()
        .filter(|c| (*c as u32) >= 0x20 || matches!(c, '\t' | '\n' | '\r'))
        .collect()
}

fn read_zip_bytes<R: Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
    name: &str,
) -> Option<Vec<u8>> {
    let mut f = zip.by_name(name).ok()?;
    if f.size() > MAX_MEDIA_PART_BYTES {
        return None;
    }
    let mut buf = Vec::with_capacity(f.size() as usize);
    f.read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn part_path(target: &str) -> String {
    let t = target.trim().trim_start_matches('/');
    if t.starts_with("word/") {
        t.to_string()
    } else if let Some(rest) = t.strip_prefix("../") {
        rest.to_string()
    } else {
        format!("word/{}", t)
    }
}

fn mime_from_name(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        _ => "application/octet-stream",
    }
}

fn read_rels(zip: &mut zip::ZipArchive<File>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some(xml) = read_zip_text(zip, "word/_rels/document.xml.rels") else {
        return map;
    };
    let Ok(tree) = parse_xml(&xml) else {
        return map;
    };
    let Some(root) = root_elem(&tree) else {
        return map;
    };
    for e in root.child_elems() {
        if local(&e.name) != "relationship" {
            continue;
        }
        let id = e.attr("id").unwrap_or("").to_string();
        let target = e.attr("target").unwrap_or("").to_string();
        // Keep external targets too: hyperlinks use TargetMode="External".
        // Image reads only look inside the zip, so an external image target
        // simply fails to resolve as a media part.
        if !id.is_empty() && !target.is_empty() {
            map.insert(id, target);
        }
    }
    map
}

#[derive(Debug, Clone, Default)]
struct NumLevel {
    fmt: String,
    lvl_text: String,
    start: u32,
    add_suffix: bool,
    indent_left: Option<f64>,
    hanging: Option<f64>,
}

type Numbering = HashMap<u32, HashMap<u32, NumLevel>>;

fn parse_num_level(lvl: &XmlElem) -> (u32, NumLevel) {
    let ilvl = lvl
        .attr("ilvl")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0)
        .min(8);
    let start = lvl
        .child("start")
        .and_then(|x| x.attr("val"))
        .and_then(|v| v.trim().parse::<u32>().ok())
        .unwrap_or(1)
        .max(1);
    let fmt = lvl
        .child("numfmt")
        .and_then(|x| x.attr("val"))
        .unwrap_or("bullet")
        .trim()
        .to_ascii_lowercase();
    let lvl_text = lvl
        .child("lvltext")
        .and_then(|x| x.attr("val"))
        .unwrap_or("")
        .to_string();
    let suff = lvl
        .child("suff")
        .and_then(|x| x.attr("val"))
        .unwrap_or("tab")
        .trim()
        .to_ascii_lowercase();
    let mut indent_left = None;
    let mut hanging = None;
    if let Some(ind) = lvl.child("ppr").and_then(|p| p.child("ind")) {
        if let Some(v) = ind
            .attr("left")
            .or_else(|| ind.attr("start"))
            .and_then(|v| v.parse::<f64>().ok())
        {
            indent_left = Some((v / 15.0).max(0.0));
        }
        if let Some(v) = ind.attr("hanging").and_then(|v| v.parse::<f64>().ok()) {
            if v > 0.0 {
                hanging = Some(v / 15.0);
            }
        }
    }
    (
        ilvl,
        NumLevel {
            fmt,
            lvl_text,
            start,
            add_suffix: suff != "nothing",
            indent_left,
            hanging,
        },
    )
}

fn read_numbering(zip: &mut zip::ZipArchive<File>) -> Numbering {
    let mut out: Numbering = HashMap::new();
    let Some(xml) = read_zip_text(zip, "word/numbering.xml") else {
        return out;
    };
    let Ok(tree) = parse_xml(&xml) else {
        return out;
    };
    let Some(root) = root_elem(&tree) else {
        return out;
    };
    let mut abstract_map: HashMap<u32, HashMap<u32, NumLevel>> = HashMap::new();
    for e in root.child_elems() {
        if local(&e.name) == "abstractnum" {
            let aid = e
                .attr("abstractnumid")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0);
            let mut levels = HashMap::new();
            for lvl in e.child_elems().filter(|x| local(&x.name) == "lvl") {
                let (ilvl, info) = parse_num_level(lvl);
                levels.insert(ilvl, info);
            }
            abstract_map.insert(aid, levels);
        }
    }
    for e in root.child_elems() {
        if local(&e.name) == "num" {
            let num_id = e
                .attr("numid")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0);
            let aid = e
                .child("abstractnumid")
                .and_then(|x| x.attr("val"))
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0);
            let mut levels = abstract_map.get(&aid).cloned().unwrap_or_default();
            for ov in e.child_elems().filter(|x| local(&x.name) == "lvloverride") {
                let ilvl = ov
                    .attr("ilvl")
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(0)
                    .min(8);
                if let Some(lvl) = ov.child("lvl") {
                    let (_, info) = parse_num_level(lvl);
                    levels.insert(ilvl, info);
                }
                if let Some(st) = ov
                    .child("startoverride")
                    .and_then(|x| x.attr("val"))
                    .and_then(|v| v.parse::<u32>().ok())
                {
                    if let Some(info) = levels.get_mut(&ilvl) {
                        info.start = st.max(1);
                    }
                }
            }
            out.insert(num_id, levels);
        }
    }
    out
}

fn format_number(n: u32, fmt: &str) -> String {
    let n = n.max(1);
    match fmt.to_ascii_lowercase().as_str() {
        "decimalzero" => format!("{:02}", n),
        "lowerletter" | "upperletter" => {
            let upper = fmt.eq_ignore_ascii_case("upperletter");
            let mut v = n;
            let mut s = String::new();
            while v > 0 {
                v -= 1;
                let c = (b'a' + (v % 26) as u8) as char;
                s.push(if upper { c.to_ascii_uppercase() } else { c });
                v /= 26;
            }
            s.chars().rev().collect()
        }
        "lowerroman" | "upperroman" => {
            let mut v = n;
            let table = [
                (1000, "m"), (900, "cm"), (500, "d"), (400, "cd"),
                (100, "c"), (90, "xc"), (50, "l"), (40, "xl"),
                (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i"),
            ];
            let mut s = String::new();
            for (val, sym) in table {
                while v >= val {
                    s.push_str(sym);
                    v -= val;
                }
            }
            if fmt.eq_ignore_ascii_case("upperroman") {
                s.to_ascii_uppercase()
            } else {
                s
            }
        }
        _ => n.to_string(),
    }
}

fn bullet_symbol(lvl_text: &str) -> String {
    match lvl_text.chars().next() {
        Some('\u{f06c}') | Some('•') | Some('●') => "•".to_string(),
        Some('\u{f06e}') | Some('○') | Some('◦') => "◦".to_string(),
        Some('\u{f075}') | Some('▪') | Some('■') => "▪".to_string(),
        Some(c) if (c as u32) >= 0xf000 => "•".to_string(),
        Some(c) => c.to_string(),
        None => "•".to_string(),
    }
}

struct NumLabel {
    kind: String,
    format: String,
    label: String,
    indent_left: Option<f64>,
    hanging: Option<f64>,
}

fn next_numbering(ctx: &mut ReadCtx, num_id: u32, ilvl: u8) -> Option<NumLabel> {
    let levels = ctx.numbering.get(&num_id)?.clone();
    let lvl = levels.get(&(ilvl as u32)).cloned().unwrap_or_default();
    let fmt = if lvl.fmt.is_empty() {
        "bullet".to_string()
    } else {
        lvl.fmt.clone()
    };
    if fmt == "bullet" {
        return Some(NumLabel {
            kind: "bullet".to_string(),
            format: fmt,
            label: bullet_symbol(&lvl.lvl_text),
            indent_left: lvl.indent_left,
            hanging: lvl.hanging,
        });
    }
    let counters = ctx.num_counters.entry(num_id).or_insert_with(|| vec![0u32; 9]);
    if counters.len() < 9 {
        counters.resize(9, 0);
    }
    let idx = ilvl.min(8) as usize;
    let start = lvl.start.max(1);
    if counters[idx] < start {
        counters[idx] = start;
    } else {
        counters[idx] = counters[idx].saturating_add(1);
    }
    for c in counters.iter_mut().skip(idx + 1) {
        *c = 0;
    }
    let mut label = String::new();
    if lvl.lvl_text.is_empty() {
        label = format!("{}.", counters[idx]);
    } else {
        let chars: Vec<char> = lvl.lvl_text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '%' && i + 1 < chars.len() && ('1'..='9').contains(&chars[i + 1]) {
                let lv = (chars[i + 1] as u8 - b'1') as usize;
                let val = if counters[lv] == 0 {
                    levels
                        .get(&(lv as u32))
                        .map(|l| l.start.max(1))
                        .unwrap_or(1)
                } else {
                    counters[lv]
                };
                let lvf = levels
                    .get(&(lv as u32))
                    .map(|l| l.fmt.clone())
                    .unwrap_or_else(|| fmt.clone());
                label.push_str(&format_number(val, &lvf));
                i += 2;
            } else {
                label.push(chars[i]);
                i += 1;
            }
        }
    }
    if lvl.add_suffix && !label.is_empty() && !label.chars().last().map(|c| c.is_whitespace()).unwrap_or(false) {
        label.push(' ');
    }
    Some(NumLabel {
        kind: "number".to_string(),
        format: fmt,
        label,
        indent_left: lvl.indent_left,
        hanging: lvl.hanging,
    })
}

fn parse_flag(e: &XmlElem) -> bool {
    match e.attr("val") {
        Some(v) => {
            let v = v.to_ascii_lowercase();
            v != "false" && v != "0" && v != "none" && v != "off"
        }
        None => true,
    }
}

fn highlight_hex(name: &str) -> Option<String> {
    let n = name.trim().to_ascii_lowercase();
    if n.is_empty() || n == "none" {
        return None;
    }
    if let Some(h) = normalize_hex(&n) {
        return Some(h);
    }
    let hex = match n.as_str() {
        "yellow" => "#ffff00",
        "green" => "#00ff00",
        "cyan" | "aqua" => "#00ffff",
        "magenta" | "fuchsia" => "#ff00ff",
        "blue" => "#0000ff",
        "red" => "#ff0000",
        "darkblue" => "#000080",
        "darkred" => "#800000",
        "darkgreen" => "#008000",
        "darkcyan" => "#008080",
        "darkmagenta" => "#800080",
        "darkyellow" => "#808000",
        "darkgray" | "darkgrey" => "#808080",
        "lightgray" | "lightgrey" => "#d3d3d3",
        "black" => "#000000",
        "white" => "#ffffff",
        _ => return None,
    };
    Some(hex.to_string())
}

fn read_run_style(rpr: &XmlElem) -> RunStyle {
    let mut st = RunStyle::default();
    for c in rpr.child_elems() {
        match local(&c.name) {
            "rfonts" => {
                if let Some(f) = c.attr("ascii").or_else(|| c.attr("hansi")) {
                    if !f.trim().is_empty() {
                        st.font_family = Some(f.trim().to_string());
                    }
                }
                if let Some(f) = c.attr("eastasia") {
                    if !f.trim().is_empty() {
                        st.font_family_ea = Some(f.trim().to_string());
                    }
                }
            }
            "sz" => {
                if let Some(v) = c.attr("val").and_then(|s| s.parse::<f64>().ok()) {
                    if v > 0.0 {
                        st.font_size_pt = Some(v / 2.0);
                    }
                }
            }
            "b" => st.bold = Some(parse_flag(c)),
            "i" => st.italic = Some(parse_flag(c)),
            "u" => st.underline = Some(parse_flag(c)),
            "strike" | "dstrike" => st.strike = Some(parse_flag(c)),
            "color" => {
                if let Some(v) = c.attr("val") {
                    if !v.eq_ignore_ascii_case("auto") {
                        st.color = highlight_hex(v);
                    }
                }
            }
            "highlight" => {
                if let Some(v) = c.attr("val") {
                    st.highlight = highlight_hex(v);
                }
            }
            "shd" => {
                if let Some(v) = c.attr("fill") {
                    if !v.eq_ignore_ascii_case("auto") && !v.eq_ignore_ascii_case("ffffff") {
                        st.highlight = highlight_hex(v);
                    }
                }
            }
            _ => {}
        }
    }
    st.normalize_empty();
    st
}

#[derive(Debug, Clone, Default)]
struct PprProps {
    fmt: ParaFmt,
    align: Option<String>,
    indent_left: Option<f64>,
    num_present: bool,
    num_id: Option<u32>,
    num_ilvl: Option<u8>,
}

fn merge_para_fmt(base: &ParaFmt, own: &ParaFmt) -> ParaFmt {
    let mut f = base.clone();
    if own.space_before.is_some() {
        f.space_before = own.space_before;
    }
    if own.space_after.is_some() {
        f.space_after = own.space_after;
    }
    if own.line_height.is_some() {
        f.line_height = own.line_height;
        f.line_exact_pt = None;
    }
    if own.line_exact_pt.is_some() {
        f.line_exact_pt = own.line_exact_pt;
        f.line_height = None;
    }
    if own.indent_first.is_some() {
        f.indent_first = own.indent_first;
    }
    if own.indent_right.is_some() {
        f.indent_right = own.indent_right;
    }
    if own.page_break_before.is_some() {
        f.page_break_before = own.page_break_before;
    }
    if own.keep_next.is_some() {
        f.keep_next = own.keep_next;
    }
    if own.border_bottom.is_some() {
        f.border_bottom = own.border_bottom.clone();
    }
    if own.tabs.is_some() {
        f.tabs = own.tabs.clone();
    }
    if own.shading.is_some() {
        f.shading = own.shading.clone();
    }
    if own.contextual_spacing.is_some() {
        f.contextual_spacing = own.contextual_spacing;
    }
    f
}

fn parse_border_spec(el: &XmlElem) -> Option<BorderSpec> {
    let val = el.attr("val").unwrap_or("single").trim().to_ascii_lowercase();
    if matches!(val.as_str(), "none" | "nil" | "0") {
        return None;
    }
    let sz = el.attr("sz").and_then(|s| s.parse::<f64>().ok()).unwrap_or(4.0);
    if sz <= 0.0 {
        return None;
    }
    let color = match el.attr("color").unwrap_or("auto") {
        v if v.eq_ignore_ascii_case("auto") => "#000000".to_string(),
        v => highlight_hex(v).unwrap_or_else(|| "#000000".to_string()),
    };
    Some(BorderSpec {
        width_pt: (sz / 8.0).max(0.25),
        color,
    })
}

fn parse_ppr(ppr: &XmlElem) -> PprProps {
    let mut out = PprProps::default();
    if let Some(jc) = ppr.child("jc").and_then(|x| x.attr("val")) {
        out.align = Some(parse_align_val(jc));
    }
    if let Some(np) = ppr.child("numpr") {
        out.num_present = true;
        out.num_id = np
            .child("numid")
            .and_then(|x| x.attr("val"))
            .and_then(|v| v.trim().parse::<u32>().ok());
        out.num_ilvl = np
            .child("ilvl")
            .and_then(|x| x.attr("val"))
            .and_then(|v| v.trim().parse::<u8>().ok())
            .map(|v| v.min(8));
    }
    if let Some(sp) = ppr.child("spacing") {
        if let Some(v) = sp.attr("before").and_then(|v| v.parse::<f64>().ok()) {
            out.fmt.space_before = Some((v / 20.0).max(0.0));
        }
        if let Some(v) = sp.attr("after").and_then(|v| v.parse::<f64>().ok()) {
            out.fmt.space_after = Some((v / 20.0).max(0.0));
        }
        if let Some(v) = sp.attr("line").and_then(|v| v.parse::<f64>().ok()) {
            let rule = sp.attr("linerule").unwrap_or("auto").to_ascii_lowercase();
            if v > 0.0 {
                if rule == "exact" {
                    out.fmt.line_exact_pt = Some(v / 20.0);
                } else {
                    out.fmt.line_height = Some(v / 240.0);
                }
            }
        }
    }
    if let Some(ind) = ppr.child("ind") {
        if let Some(v) = ind
            .attr("left")
            .or_else(|| ind.attr("start"))
            .and_then(|v| v.parse::<f64>().ok())
        {
            out.indent_left = Some((v / 15.0).max(0.0));
        }
        if let Some(v) = ind
            .attr("right")
            .or_else(|| ind.attr("end"))
            .and_then(|v| v.parse::<f64>().ok())
        {
            out.fmt.indent_right = Some((v / 15.0).max(0.0));
        }
        if let Some(v) = ind.attr("hanging").and_then(|v| v.parse::<f64>().ok()) {
            out.fmt.indent_first = Some(-(v / 15.0));
        } else if let Some(v) = ind.attr("firstline").and_then(|v| v.parse::<f64>().ok()) {
            out.fmt.indent_first = Some(v / 15.0);
        }
    }
    if let Some(kn) = ppr.child("keepnext") {
        out.fmt.keep_next = Some(parse_flag(kn));
    }
    if let Some(cs) = ppr.child("contextualspacing") {
        out.fmt.contextual_spacing = Some(parse_flag(cs));
    }
    if let Some(pb) = ppr.child("pagebreakbefore") {
        out.fmt.page_break_before = Some(parse_flag(pb));
    }
    if let Some(bottom) = ppr.child("pbdr").and_then(|b| b.child("bottom")) {
        out.fmt.border_bottom = parse_border_spec(bottom);
    }
    if let Some(shd) = ppr.child("shd") {
        if let Some(fill) = shd.attr("fill") {
            let v = fill.trim();
            if !v.eq_ignore_ascii_case("auto") && !v.eq_ignore_ascii_case("ffffff") {
                if let Some(h) = highlight_hex(v) {
                    out.fmt.shading = Some(h);
                }
            }
        }
    }
    if let Some(tabs) = ppr.child("tabs") {
        let mut list = Vec::new();
        for tab in tabs.child_elems().filter(|x| local(&x.name) == "tab") {
            let val = tab.attr("val").unwrap_or("left").trim().to_ascii_lowercase();
            if !matches!(val.as_str(), "left" | "start" | "center" | "right" | "end") {
                continue;
            }
            let pos = tab
                .attr("pos")
                .and_then(|v| v.parse::<f64>().ok())
                .map(|v| v / 15.0)
                .unwrap_or(0.0);
            if pos <= 0.0 {
                continue;
            }
            let align = match val.as_str() {
                "center" => "center",
                "right" | "end" => "right",
                _ => "left",
            };
            let leader = match tab.attr("leader").unwrap_or("").trim().to_ascii_lowercase().as_str() {
                "dot" => "dot",
                "dash" | "hyphen" => "dash",
                _ => "",
            };
            list.push(TabStop {
                pos_px: pos,
                align: align.to_string(),
                leader: leader.to_string(),
            });
        }
        if !list.is_empty() {
            out.fmt.tabs = Some(list);
        }
    }
    out
}

struct ReadCtx<'a> {
    zip: &'a mut zip::ZipArchive<File>,
    rels: HashMap<String, String>,
    numbering: Numbering,
    num_counters: HashMap<u32, Vec<u32>>,
    default_fmt: ParaFmt,
    default_para: Option<StyleDef>,
    styles: HashMap<String, StyleDef>,
    assets: HashMap<String, Asset>,
    next_img: usize,
    warnings: Vec<String>,
}

fn media_asset(ctx: &mut ReadCtx, rid: &str, width: f64, height: f64, alt: String) -> Option<(String, ImageBlock)> {
    let target = ctx.rels.get(rid)?.clone();
    let path = part_path(&target);
    let bytes = read_zip_bytes(ctx.zip, &path)?;
    if bytes.is_empty() {
        return None;
    }
    let filename = target
        .rsplit('/')
        .next()
        .unwrap_or("image.bin")
        .to_string();
    let ext = filename.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif") {
        ctx.warnings
            .push(crate::t!("cmd.serve.ndoc_warn_image_format", filename));
        return None;
    }
    if bytes.len() > super::model::MAX_IMAGE_BYTES {
        ctx.warnings
            .push(crate::t!("cmd.serve.ndoc_warn_image_size", filename));
        return None;
    }
    let mime = mime_from_name(&filename).to_string();
    if !super::model::image_bytes_match_mime(&mime, &bytes) {
        ctx.warnings
            .push(crate::t!("cmd.serve.ndoc_warn_image_invalid", filename));
        return None;
    }
    ctx.next_img += 1;
    let id = format!("img{}", ctx.next_img);
    ctx.assets.insert(
        id.clone(),
        Asset {
            mime,
            filename: filename.clone(),
            data_base64: base64::engine::general_purpose::STANDARD.encode(&bytes),
            width: Some(width),
            height: Some(height),
        },
    );
    Some((
        id.clone(),
        ImageBlock {
            id: String::new(),
            asset_id: id,
            width,
            height,
            align: "center".to_string(),
            alt,
        },
    ))
}

fn parse_drawing(ctx: &mut ReadCtx, drawing: &XmlElem) -> (Option<ImageBlock>, Option<String>) {
    let Some(blip) = drawing.find_descendant("blip") else {
        return (None, None);
    };
    let Some(embed) = blip.attr("embed") else {
        return (None, None);
    };
    let mut extent = drawing.find_descendant("extent");
    if extent.is_none() {
        extent = drawing.find_descendant("ext");
    }
    let cx = extent
        .and_then(|e| e.attr("cx"))
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(320.0 * 9525.0);
    let cy = extent
        .and_then(|e| e.attr("cy"))
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(200.0 * 9525.0);
    let doc_pr = drawing.find_descendant("docpr");
    let alt = doc_pr
        .and_then(|d| d.attr("descr").or_else(|| d.attr("name")))
        .unwrap_or("")
        .to_string();
    let filename = ctx.rels.get(embed).map(|target| {
        target
            .rsplit('/')
            .next()
            .unwrap_or("image.bin")
            .to_string()
    });
    match media_asset(ctx, embed, emu_to_px(cx), emu_to_px(cy), alt) {
        Some((_, img)) => (Some(img), None),
        None => (None, filename),
    }
}

fn parse_paragraph_content(
    elem: &XmlElem,
    ctx: &mut ReadCtx,
    inherited_style: RunStyle,
) -> (Vec<Run>, Vec<ImageBlock>, Vec<String>, bool) {
    let mut runs: Vec<Run> = Vec::new();
    let mut images: Vec<ImageBlock> = Vec::new();
    let mut placeholders: Vec<String> = Vec::new();
    let mut page_break = false;
    for c in elem.child_elems() {
        match local(&c.name) {
            "pPr" | "rPr" => {}
            "r" => {
                let mut style = inherited_style.clone();
                if let Some(rpr) = c.child("rpr") {
                    if let Some(rs) = rpr.child("rstyle").and_then(|x| x.attr("val")) {
                        let k = rs.trim().to_ascii_lowercase();
                        if let Some(def) = ctx.styles.get(&k).or_else(|| ctx.styles.get(&k.replace(' ', ""))) {
                            style = merge_run_style(&style, &def.run.clone());
                        }
                    }
                    let own = read_run_style(rpr);
                    style = merge_run_style(&style, &own);
                }
                for rc in c.child_elems() {
                    match local(&rc.name) {
                        "rPr" => {}
                        "t" => {
                            let text = rc.text();
                            if !text.is_empty() {
                                runs.push(Run { text, style: style.clone() });
                            }
                        }
                        "br" => {
                            if rc.attr("type").map(|v| v.eq_ignore_ascii_case("page")).unwrap_or(false) {
                                page_break = true;
                            } else {
                                runs.push(Run { text: "\n".to_string(), style: style.clone() });
                            }
                        }
                        "cr" => runs.push(Run { text: "\n".to_string(), style: style.clone() }),
                        "tab" => runs.push(Run { text: "\t".to_string(), style: style.clone() }),
                        "drawing" => {
                            let (img, placeholder) = parse_drawing(ctx, rc);
                            if let Some(img) = img {
                                images.push(img);
                            }
                            if let Some(name) = placeholder {
                                placeholders.push(name);
                            }
                        }
                        _ => {}
                    }
                }
            }
            "hyperlink" => {
                let mut hstyle = inherited_style.clone();
                if let Some(rid) = c.attr("id") {
                    if let Some(url) = ctx.rels.get(rid) {
                        hstyle.link = Some(url.clone());
                    }
                }
                if hstyle.link.is_none() {
                    if let Some(anchor) = c.attr("anchor") {
                        if !anchor.is_empty() {
                            hstyle.link = Some(format!("#{}", anchor));
                        }
                    }
                }
                let (mut sub_runs, mut sub_imgs, mut sub_placeholders, sub_pb) =
                    parse_paragraph_content(c, ctx, hstyle);
                runs.append(&mut sub_runs);
                images.append(&mut sub_imgs);
                placeholders.append(&mut sub_placeholders);
                page_break = page_break || sub_pb;
            }
            "ins" | "smarttag" | "sdt" | "sdtcontent" => {
                let (mut sub_runs, mut sub_imgs, mut sub_placeholders, sub_pb) =
                    parse_paragraph_content(c, ctx, inherited_style.clone());
                runs.append(&mut sub_runs);
                images.append(&mut sub_imgs);
                placeholders.append(&mut sub_placeholders);
                page_break = page_break || sub_pb;
            }
            _ => {}
        }
    }
    (compact_runs(runs), images, placeholders, page_break)
}

fn merge_run_style(base: &RunStyle, own: &RunStyle) -> RunStyle {
    RunStyle {
        font_family: own.font_family.clone().or_else(|| base.font_family.clone()),
        font_family_ea: own.font_family_ea.clone().or_else(|| base.font_family_ea.clone()),
        font_size_pt: own.font_size_pt.or(base.font_size_pt),
        bold: own.bold.or(base.bold),
        italic: own.italic.or(base.italic),
        underline: own.underline.or(base.underline),
        strike: own.strike.or(base.strike),
        color: own.color.clone().or_else(|| base.color.clone()),
        highlight: own.highlight.clone().or_else(|| base.highlight.clone()),
        link: own.link.clone().or_else(|| base.link.clone()),
        page_field: own.page_field.clone().or_else(|| base.page_field.clone()),
    }
}

fn parse_paragraph(
    elem: &XmlElem,
    ctx: &mut ReadCtx,
    inherited_style: &RunStyle,
) -> (Vec<Block>, bool) {
    let mut align = "left".to_string();
    let mut style = "normal".to_string();
    let mut list: Option<ListInfo> = None;
    let mut indent_left: Option<f64> = None;
    let mut direct_indent = false;
    let mut run_style = inherited_style.clone();
    let mut fmt = ctx.default_fmt.clone();
    let mut num_ref: Option<(u32, u8)> = None;
    let chosen_style: Option<StyleDef>;
    let ppr = elem.child("ppr");
    if let Some(ps) = ppr
        .and_then(|p| p.child("pstyle"))
        .and_then(|x| x.attr("val"))
    {
        let key = ps.trim().to_ascii_lowercase();
        let key_ns = key.replace(' ', "");
        chosen_style = ctx
            .styles
            .get(&key)
            .or_else(|| ctx.styles.get(&key_ns))
            .cloned();
        // Fallback for style ids even if styles.xml was missing.
        if chosen_style.is_none() {
            if let Some(h) = style_heading_kind(&key, &key) {
                style = h;
            }
        }
    } else {
        chosen_style = ctx.default_para.clone();
    }
    if let Some(def) = chosen_style {
        run_style = merge_run_style(&run_style, &def.run);
        fmt = merge_para_fmt(&fmt, &def.fmt);
        if let Some(a) = def.align {
            align = a;
        }
        if let Some(h) = def.heading {
            style = h;
        }
        indent_left = def.indent_left;
        num_ref = def.num_ref;
    }
    if let Some(ppr) = ppr {
        let props = parse_ppr(ppr);
        fmt = merge_para_fmt(&fmt, &props.fmt);
        if let Some(a) = props.align {
            align = a;
        }
        if props.indent_left.is_some() {
            indent_left = props.indent_left;
            direct_indent = true;
        }
        if props.num_present {
            if let Some(nid) = props.num_id.or(num_ref.map(|n| n.0)) {
                if nid == 0 {
                    num_ref = None;
                } else {
                    let ilvl = props
                        .num_ilvl
                        .or_else(|| {
                            if props.num_id.is_some() {
                                Some(0)
                            } else {
                                num_ref.map(|n| n.1)
                            }
                        })
                        .unwrap_or(0)
                        .min(8);
                    num_ref = Some((nid, ilvl));
                }
            } else if let Some(lv) = props.num_ilvl {
                if let Some(n) = num_ref {
                    num_ref = Some((n.0, lv.min(8)));
                }
            }
        }
    }
    if let Some((num_id, ilvl)) = num_ref {
        if let Some(nl) = next_numbering(ctx, num_id, ilvl) {
            if !direct_indent {
                if let Some(l) = nl.indent_left {
                    indent_left = Some(l);
                }
            }
            list = Some(ListInfo {
                kind: nl.kind,
                level: ilvl,
                start: None,
                format: Some(nl.format),
                label: Some(nl.label),
                hanging: nl.hanging,
            });
        }
    }
    let indent_left = indent_left.filter(|v| v.is_finite() && *v > 0.5);
    let (runs, images, placeholders, has_page_break) =
        parse_paragraph_content(elem, ctx, run_style);
    let runs_empty = runs.is_empty();
    let images_empty = images.is_empty() && placeholders.is_empty();
    let image_align = align.clone();
    let fmt_opt = if fmt.is_empty() { None } else { Some(Box::new(fmt)) };
    let mut out = Vec::new();
    if runs_empty && images_empty && has_page_break {
        out.push(Block::Pagebreak { id: String::new() });
    } else {
        if !runs_empty || images_empty {
            out.push(Block::Paragraph {
                id: String::new(),
                style,
                align,
                list,
                indent_left,
                fmt: fmt_opt.clone(),
                runs,
            });
        }
        for img in images {
            out.push(Block::Image {
                id: img.id,
                asset_id: img.asset_id,
                width: img.width,
                height: img.height,
                align: image_align.clone(),
                alt: img.alt,
            });
        }
        for name in placeholders {
            out.push(Block::Paragraph {
                id: String::new(),
                style: "normal".to_string(),
                align: "left".to_string(),
                list: None,
                indent_left: None,
                fmt: None,
                runs: vec![Run::plain(format!("[Image not supported: {}]", name))],
            });
        }
        if has_page_break && runs_empty && images_empty {
            out.push(Block::Pagebreak { id: String::new() });
        }
    }
    (out, has_page_break)
}

fn parse_table(elem: &XmlElem, ctx: &mut ReadCtx, inherited_style: &RunStyle) -> Block {
    let mut header = false;
    let mut widths: Vec<f64> = Vec::new();
    if let Some(grid) = elem.child("tblgrid") {
        for col in grid.child_elems().filter(|e| local(&e.name) == "gridcol") {
            if let Some(w) = col.attr("w").and_then(|v| v.parse::<f64>().ok()) {
                widths.push(w.max(1.0));
            }
        }
    }
    let mut rows: Vec<Vec<TableCell>> = Vec::new();
    let mut first_row = true;
    for tr in elem.child_elems().filter(|e| local(&e.name) == "tr") {
        if first_row {
            if let Some(trpr) = tr.child("trpr") {
                if trpr.child("tblheader").is_some() {
                    header = true;
                }
            }
        }
        let mut cells = Vec::new();
        for tc in tr.child_elems().filter(|e| local(&e.name) == "tc") {
            let mut blocks = Vec::new();
            for child in tc.child_elems() {
                match local(&child.name) {
                    "p" => {
                        let (mut b, _) = parse_paragraph(child, ctx, inherited_style);
                        blocks.append(&mut b);
                    }
                    "tbl" => blocks.push(parse_table(child, ctx, inherited_style)),
                    _ => {}
                }
            }
            if blocks.is_empty() {
                blocks.push(Block::empty_paragraph());
            }
            cells.push(TableCell {
                blocks,
                align: None,
                            fmt: None,
});
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
        first_row = false;
    }
    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if widths.len() < cols {
        widths = vec![1.0; cols];
    }
    widths.truncate(cols);
    Block::Table {
        id: String::new(),
        header,
        widths,
        rows,
            fmt: None,
}
}

#[derive(Debug, Clone, Default)]
struct StyleDef {
    run: RunStyle,
    align: Option<String>,
    heading: Option<String>,
    fmt: ParaFmt,
    indent_left: Option<f64>,
    num_ref: Option<(u32, u8)>,
}

fn style_heading_kind(id: &str, name: &str) -> Option<String> {
    for raw in [id, name] {
        let v = raw.trim().to_ascii_lowercase().replace([' ', '_'], "");
        if v == "title" {
            return Some("title".to_string());
        }
        if let Some(rest) = v.strip_prefix("heading") {
            if let Ok(lvl) = rest.trim().parse::<u8>() {
                return Some(format!("h{}", lvl.clamp(1, 3)));
            }
        }
    }
    None
}

fn parse_align_val(jc: &str) -> String {
    match jc.to_ascii_lowercase().as_str() {
        "center" => "center".to_string(),
        "right" | "end" => "right".to_string(),
        "both" | "distribute" => "justify".to_string(),
        _ => "left".to_string(),
    }
}

/// Read `word/styles.xml`: the document defaults plus every named paragraph
/// and character style (run formatting, paragraph formatting, numbering and
/// heading kind), with basedOn resolved.
fn parse_styles(zip: &mut zip::ZipArchive<File>) -> (RunStyle, ParaFmt, Option<StyleDef>, HashMap<String, StyleDef>) {
    let mut default_style = RunStyle::default();
    let mut default_fmt = ParaFmt::default();
    let mut default_para: Option<StyleDef> = None;
    let mut out: HashMap<String, StyleDef> = HashMap::new();
    let Some(xml) = read_zip_text(zip, "word/styles.xml") else {
        return (default_style, default_fmt, default_para, out);
    };
    let Ok(tree) = parse_xml(&xml) else {
        return (default_style, default_fmt, default_para, out);
    };
    let Some(root) = root_elem(&tree) else {
        return (default_style, default_fmt, default_para, out);
    };
    if let Some(doc_defaults) = root.child("docdefaults") {
        if let Some(rpr) = doc_defaults.child("rprdefault").and_then(|x| x.child("rpr")) {
            default_style = read_run_style(rpr);
        }
        if let Some(ppr) = doc_defaults.child("pprdefault").and_then(|x| x.child("ppr")) {
            default_fmt = parse_ppr(ppr).fmt;
        }
    }
    struct RawStyle {
        based_on: Option<String>,
        name: String,
        run: RunStyle,
        align: Option<String>,
        fmt: ParaFmt,
        indent_left: Option<f64>,
        num_id: Option<u32>,
        num_ilvl: Option<u8>,
        is_default: bool,
        is_para_default: bool,
    }
    let mut raw: HashMap<String, RawStyle> = HashMap::new();
    for st in root.child_elems().filter(|e| local(&e.name) == "style") {
        let Some(id) = st.attr("styleid").map(|s| s.to_string()) else {
            continue;
        };
        let stype = st.attr("type").unwrap_or("paragraph").to_ascii_lowercase();
        if stype != "paragraph" && stype != "character" {
            continue;
        }
        let name = st
            .child("name")
            .and_then(|n| n.attr("val"))
            .unwrap_or(&id)
            .to_string();
        let based_on = st.child("basedon").and_then(|b| b.attr("val")).map(|s| s.to_string());
        let run = st.child("rpr").map(read_run_style).unwrap_or_default();
        let mut fmt = ParaFmt::default();
        let mut align = None;
        let mut indent_left = None;
        let mut num_id = None;
        let mut num_ilvl = None;
        if let Some(ppr) = st.child("ppr") {
            let props = parse_ppr(ppr);
            fmt = props.fmt;
            align = props.align;
            indent_left = props.indent_left;
            if props.num_present {
                num_id = props.num_id;
                num_ilvl = props.num_ilvl;
            }
        }
        let is_default = st
            .attr("default")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let is_para_default = is_default && stype == "paragraph";
        raw.insert(
            id,
            RawStyle {
                based_on,
                name,
                run,
                align,
                fmt,
                indent_left,
                num_id,
                num_ilvl,
                is_default,
                is_para_default,
            },
        );
    }
    fn resolve(
        id: &str,
        raw: &HashMap<String, RawStyle>,
        memo: &mut HashMap<String, StyleDef>,
        visiting: &mut Vec<String>,
    ) -> StyleDef {
        if let Some(s) = memo.get(id) {
            return s.clone();
        }
        let Some(r) = raw.get(id) else {
            return StyleDef::default();
        };
        if visiting.iter().any(|v| v == id) {
            return StyleDef::default();
        }
        visiting.push(id.to_string());
        let base = r
            .based_on
            .as_deref()
            .map(|b| resolve(b, raw, memo, visiting))
            .unwrap_or_default();
        visiting.pop();
        let num_ref = if r.num_id.is_some() || r.num_ilvl.is_some() {
            let nid = r.num_id.or(base.num_ref.map(|n| n.0));
            let ilvl = r
                .num_ilvl
                .or_else(|| {
                    if r.num_id.is_some() {
                        Some(0)
                    } else {
                        base.num_ref.map(|n| n.1)
                    }
                })
                .unwrap_or(0)
                .min(8);
            nid.map(|n| (n, ilvl))
        } else {
            base.num_ref
        };
        let def = StyleDef {
            run: merge_run_style(&base.run, &r.run),
            align: r.align.clone().or(base.align),
            heading: style_heading_kind(id, &r.name).or(base.heading),
            fmt: merge_para_fmt(&base.fmt, &r.fmt),
            indent_left: r.indent_left.or(base.indent_left),
            num_ref,
        };
        memo.insert(id.to_string(), def.clone());
        def
    }
    let ids: Vec<String> = raw.keys().cloned().collect();
    let mut memo: HashMap<String, StyleDef> = HashMap::new();
    for id in &ids {
        let mut visiting = Vec::new();
        let def = resolve(id, &raw, &mut memo, &mut visiting);
        if let Some(r) = raw.get(id) {
            let id_l = id.to_ascii_lowercase();
            let name_l = r.name.to_ascii_lowercase();
            let name_ns = name_l.replace(' ', "");
            out.insert(id_l, def.clone());
            out.insert(name_l, def.clone());
            out.insert(name_ns, def.clone());
            if r.is_default && r.is_para_default {
                default_para = Some(def.clone());
            }
        }
    }
    (default_style, default_fmt, default_para, out)
}

fn parse_body_blocks(
    container: &XmlElem,
    ctx: &mut ReadCtx,
    inherited_style: &RunStyle,
) -> Vec<Block> {
    let mut blocks = Vec::new();
    for child in container.child_elems() {
        match local(&child.name) {
            "p" => {
                let (mut b, _) = parse_paragraph(child, ctx, inherited_style);
                blocks.append(&mut b);
            }
            "tbl" => {
                let t = parse_table(child, ctx, inherited_style);
                blocks.push(t);
            }
            "sdt" => {
                if let Some(content) = child.child("sdtcontent") {
                    let mut b = parse_body_blocks(content, ctx, inherited_style);
                    blocks.append(&mut b);
                }
            }
            _ => {}
        }
    }
    blocks
}

pub fn read_docx(path: &Path) -> Result<(DocModel, Vec<String>), String> {
    let file =
        File::open(path).map_err(|e| crate::t!("cmd.serve.ndoc_msg_docx_open_failed", e))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| crate::t!("cmd.serve.ndoc_msg_docx_invalid", e))?;
    let rels = read_rels(&mut zip);
    let numbering = read_numbering(&mut zip);
    let (default_style, default_fmt, default_para, styles) = parse_styles(&mut zip);
    let doc_xml = read_zip_text(&mut zip, "word/document.xml")
        .ok_or_else(|| crate::t!("cmd.serve.ndoc_msg_docx_missing_document"))?;
    let doc_xml = clean_xml_text(&doc_xml);
    let tree = parse_xml(&doc_xml)?;
    let root = root_elem(&tree).ok_or_else(|| crate::t!("cmd.serve.ndoc_msg_docx_bad_xml"))?;
    let body = root
        .child("body")
        .ok_or_else(|| crate::t!("cmd.serve.ndoc_msg_docx_missing_body"))?;

    let mut ctx = ReadCtx {
        zip: &mut zip,
        rels,
        numbering,
        num_counters: HashMap::new(),
        default_fmt,
        default_para,
        styles,
        assets: HashMap::new(),
        next_img: 0,
        warnings: Vec::new(),
    };
    let blocks = parse_body_blocks(body, &mut ctx, &default_style);

    let mut page = Page::default();
    if let Some(sect) = body.find_descendant("sectpr") {
        if let Some(pgsz) = sect.child("pgsz") {
            if let Some(w) = pgsz.attr("w").and_then(|v| v.parse::<f64>().ok()) {
                if w > 0.0 {
                    page.width = w / 15.0;
                }
            }
            if let Some(h) = pgsz.attr("h").and_then(|v| v.parse::<f64>().ok()) {
                if h > 0.0 {
                    page.height = h / 15.0;
                }
            }
            if let Some(ori) = pgsz.attr("orient") {
                if ori.eq_ignore_ascii_case("landscape") {
                    page.orientation = "landscape".to_string();
                }
            }
        }
        if let Some(mar) = sect.child("pgmar") {
            if let Some(v) = mar.attr("top").and_then(|v| v.parse::<f64>().ok()) {
                page.margin_top = (v / 15.0).max(0.0);
            }
            if let Some(v) = mar.attr("right").and_then(|v| v.parse::<f64>().ok()) {
                page.margin_right = (v / 15.0).max(0.0);
            }
            if let Some(v) = mar.attr("bottom").and_then(|v| v.parse::<f64>().ok()) {
                page.margin_bottom = (v / 15.0).max(0.0);
            }
            if let Some(v) = mar.attr("left").and_then(|v| v.parse::<f64>().ok()) {
                page.margin_left = (v / 15.0).max(0.0);
            }
            if let Some(v) = mar.attr("header").and_then(|v| v.parse::<f64>().ok()) {
                page.header = (v / 15.0).max(0.0);
            }
            if let Some(v) = mar.attr("footer").and_then(|v| v.parse::<f64>().ok()) {
                page.footer = (v / 15.0).max(0.0);
            }
        }
    }

    let lower = doc_xml.to_ascii_lowercase();
    let mut warnings = ctx.warnings;
    let has_unsupported = has_xml_tag(&lower, "<w:headerreference")
        || has_xml_tag(&lower, "<w:footerreference")
        || has_xml_tag(&lower, "<w:commentrangestart")
        || has_xml_tag(&lower, "<w:commentreference")
        || has_xml_tag(&lower, "<w:ins")
        || has_xml_tag(&lower, "<w:del")
        || has_xml_tag(&lower, "<m:omath")
        || has_xml_tag(&lower, "<w:sdt")
        || has_xml_tag(&lower, "<w:object")
        || has_xml_tag(&lower, "<w:fldchar")
        || has_xml_tag(&lower, "<w:instrtext");
    if has_unsupported {
        warnings.push(crate::t!("cmd.serve.ndoc_warn_docx_features"));
    }

    let mut doc = DocModel {
        version: 1,
        format: "docx".to_string(),
        page,
        blocks,
        assets: ctx.assets,
            sections: None,
};
    normalize_model(&mut doc, "docx");
    Ok((doc, warnings))
}

// ── DOCX writing ─────────────────────────────────────────────────────────

/// True when `needle` (a lowercase opening tag prefix such as `<w:ins`)
/// appears in `lower` followed by a tag-name delimiter, so `<w:insideH>`
/// does not match `<w:ins`.
fn has_xml_tag(lower: &str, needle: &str) -> bool {
    let mut rest = lower;
    while let Some(pos) = rest.find(needle) {
        let after = &rest[pos + needle.len()..];
        if after.is_empty()
            || after.starts_with([' ', '\t', '\r', '\n', '>', '/'])
        {
            return true;
        }
        rest = after;
    }
    false
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

fn hex_no_hash(v: &str) -> Option<String> {
    normalize_hex(v).map(|h| h.trim_start_matches('#').to_ascii_uppercase())
}

fn image_ext(mime: &str, filename: &str) -> String {
    match mime.to_ascii_lowercase().as_str() {
        "image/png" => "png".to_string(),
        "image/jpeg" | "image/jpg" => "jpg".to_string(),
        "image/gif" => "gif".to_string(),
        _ => {
            let ext = filename.rsplit('.').next().unwrap_or("png").to_ascii_lowercase();
            match ext.as_str() {
                "png" | "jpg" | "jpeg" | "gif" => ext,
                _ => "png".to_string(),
            }
        }
    }
}

struct MediaOut {
    rid: String,
    file_name: String,
    ext: String,
    bytes: Vec<u8>,
}

struct WriteCtx<'a> {
    doc: &'a DocModel,
    media: HashMap<String, MediaOut>,
    used_media: Vec<String>,
    warnings: Vec<String>,
    next_doc_pr: usize,
    links: Vec<(String, String)>, // (url, rId)
}

impl<'a> WriteCtx<'a> {
    fn link_rid(&mut self, url: &str) -> String {
        if let Some((_, rid)) = self.links.iter().find(|(u, _)| u == url) {
            return rid.clone();
        }
        let rid = format!("rIdLink{}", self.links.len() + 1);
        self.links.push((url.to_string(), rid.clone()));
        rid
    }

    fn asset_for(&mut self, asset_id: &str) -> Option<&MediaOut> {
        if !self.media.contains_key(asset_id) {
            let asset = self.doc.assets.get(asset_id)?;
            let mut b64 = asset.data_base64.trim();
            if let Some(rest) = b64.strip_prefix("data:") {
                b64 = rest.split_once(',').map(|(_, x)| x).unwrap_or("");
            }
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(b64)
                .ok()?;
            if bytes.is_empty() {
                return None;
            }
            let ext = image_ext(&asset.mime, &asset.filename);
            let n = self.media.len() + 1;
            let rid = format!("rIdImg{}", n);
            let file_name = format!("image{}.{}", n, ext);
            self.media.insert(
                asset_id.to_string(),
                MediaOut {
                    rid,
                    file_name,
                    ext,
                    bytes,
                },
            );
        }
        self.media.get(asset_id)
    }
}

fn write_runs(xml: &mut String, runs: &[Run]) {
    for run in runs {
        if run.text.is_empty() {
            continue;
        }
        let st = &run.style;
        xml.push_str("<w:r>");
        let has_rpr = !st.is_empty();
        if has_rpr {
            xml.push_str("<w:rPr>");
            if st.font_family.is_some() || st.font_family_ea.is_some() {
                let mut attrs = String::new();
                if let Some(f) = &st.font_family {
                    let f = xml_escape(f);
                    attrs.push_str(&format!(" w:ascii=\"{}\" w:hAnsi=\"{}\"", f, f));
                }
                if let Some(f) = &st.font_family_ea {
                    attrs.push_str(&format!(" w:eastAsia=\"{}\"", xml_escape(f)));
                }
                xml.push_str(&format!("<w:rFonts{} />", attrs));
            }
            if let Some(b) = st.bold {
                if b {
                    xml.push_str("<w:b/>");
                }
            }
            if let Some(i) = st.italic {
                if i {
                    xml.push_str("<w:i/>");
                }
            }
            if let Some(u) = st.underline {
                if u {
                    xml.push_str("<w:u w:val=\"single\"/>");
                }
            }
            if let Some(s) = st.strike {
                if s {
                    xml.push_str("<w:strike/>");
                }
            }
            if let Some(c) = &st.color {
                if let Some(h) = hex_no_hash(c) {
                    xml.push_str(&format!("<w:color w:val=\"{}\"/>", h));
                }
            }
            if let Some(h) = &st.highlight {
                if let Some(h) = hex_no_hash(h) {
                    xml.push_str(&format!(
                        "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>",
                        h
                    ));
                }
            }
            if let Some(sz) = st.font_size_pt {
                let half = (sz * 2.0).round().clamp(2.0, 400.0) as i32;
                xml.push_str(&format!("<w:sz w:val=\"{}\"/><w:szCs w:val=\"{}\"/>", half, half));
            }
            xml.push_str("</w:rPr>");
        }
        let mut first_line = true;
        for line in run.text.split('\n') {
            if !first_line {
                xml.push_str("<w:br/>");
            }
            first_line = false;
            let mut first_tab = true;
            for part in line.split('\t') {
                if !first_tab {
                    xml.push_str("<w:tab/>");
                }
                first_tab = false;
                if !part.is_empty() {
                    xml.push_str("<w:t xml:space=\"preserve\">");
                    xml.push_str(&xml_escape(part));
                    xml.push_str("</w:t>");
                }
            }
        }
        xml.push_str("</w:r>");
    }
}

fn write_runs_linked(xml: &mut String, runs: &[Run], ctx: &mut WriteCtx<'_>) {
    let mut i = 0usize;
    while i < runs.len() {
        let link = runs[i].style.link.clone();
        let start = i;
        i += 1;
        while i < runs.len() && runs[i].style.link == link {
            i += 1;
        }
        if let Some(url) = link {
            if !url.trim().is_empty() {
                let rid = ctx.link_rid(&url);
                xml.push_str(&format!("<w:hyperlink r:id=\"{}\">", rid));
                write_runs(xml, &runs[start..i]);
                xml.push_str("</w:hyperlink>");
                continue;
            }
        }
        write_runs(xml, &runs[start..i]);
    }
}

fn write_paragraph(
    xml: &mut String,
    id: &str,
    style: &str,
    align: &str,
    list: &Option<ListInfo>,
    indent_left: Option<f64>,
    fmt: Option<&ParaFmt>,
    runs: &[Run],
    ctx: &mut WriteCtx<'_>,
) {
    let _ = id;
    xml.push_str("<w:p>");
    let mut ppr = String::new();
    match style {
        "title" => ppr.push_str("<w:pStyle w:val=\"Title\"/>"),
        "h1" => ppr.push_str("<w:pStyle w:val=\"Heading1\"/>"),
        "h2" => ppr.push_str("<w:pStyle w:val=\"Heading2\"/>"),
        "h3" => ppr.push_str("<w:pStyle w:val=\"Heading3\"/>"),
        _ => {}
    }
    if let Some(f) = fmt {
        if f.keep_next == Some(true) {
            ppr.push_str("<w:keepNext/>");
        }
        if f.page_break_before == Some(true) {
            ppr.push_str("<w:pageBreakBefore/>");
        }
    }
    if let Some(li) = list {
        let num_id = if li.kind == "number" { 2 } else { 1 };
        let ilvl = li.level.min(8);
        ppr.push_str(&format!(
            "<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"{}\"/></w:numPr>",
            ilvl, num_id
        ));
    }
    if let Some(f) = fmt {
        let mut sp = String::new();
        if let Some(v) = f.space_before {
            sp.push_str(&format!(" w:before=\"{}\"", (v * 20.0).round().max(0.0) as i32));
        }
        if let Some(v) = f.space_after {
            sp.push_str(&format!(" w:after=\"{}\"", (v * 20.0).round().max(0.0) as i32));
        }
        if let Some(v) = f.line_exact_pt {
            sp.push_str(&format!(
                " w:line=\"{}\" w:lineRule=\"exact\"",
                (v * 20.0).round().max(1.0) as i32
            ));
        } else if let Some(v) = f.line_height {
            sp.push_str(&format!(
                " w:line=\"{}\" w:lineRule=\"auto\"",
                (v * 240.0).round().max(1.0) as i32
            ));
        }
        if !sp.is_empty() {
            ppr.push_str(&format!("<w:spacing{} />", sp));
        }
        if f.contextual_spacing == Some(true) {
            ppr.push_str("<w:contextualSpacing/>");
        }
    }
    let mut ind = String::new();
    if let Some(left) = indent_left {
        if left > 0.0 {
            ind.push_str(&format!(" w:left=\"{}\"", (left * 15.0).round() as i32));
        }
    }
    let mut hang_px: Option<f64> = None;
    if let Some(f) = fmt {
        if let Some(right) = f.indent_right {
            if right > 0.0 {
                ind.push_str(&format!(" w:right=\"{}\"", (right * 15.0).round() as i32));
            }
        }
        if let Some(first) = f.indent_first {
            if first < 0.0 {
                hang_px = Some(-first);
            } else if first > 0.0 {
                ind.push_str(&format!(" w:firstLine=\"{}\"", (first * 15.0).round() as i32));
            }
        }
    }
    if hang_px.is_none() {
        if let Some(li) = list {
            if let Some(h) = li.hanging {
                if h > 0.0 {
                    hang_px = Some(h);
                }
            }
        }
    }
    if let Some(h) = hang_px {
        ind.push_str(&format!(" w:hanging=\"{}\"", (h * 15.0).round() as i32));
    }
    if !ind.is_empty() {
        ppr.push_str(&format!("<w:ind{} />", ind));
    }
    let jc = match align {
        "center" => Some("center"),
        "right" => Some("right"),
        "justify" => Some("both"),
        _ => None,
    };
    if let Some(j) = jc {
        ppr.push_str(&format!("<w:jc w:val=\"{}\"/>", j));
    }
    if let Some(f) = fmt {
        if let Some(sh) = &f.shading {
            if let Some(h) = hex_no_hash(sh) {
                ppr.push_str(&format!(
                    "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>",
                    h
                ));
            }
        }
        if let Some(tabs) = &f.tabs {
            if !tabs.is_empty() {
                ppr.push_str("<w:tabs>");
                for t in tabs {
                    let val = match t.align.as_str() {
                        "center" => "center",
                        "right" => "right",
                        _ => "left",
                    };
                    let mut extra = String::new();
                    if !t.leader.is_empty() {
                        extra.push_str(&format!(" w:leader=\"{}\"", xml_escape(&t.leader)));
                    }
                    ppr.push_str(&format!(
                        "<w:tab w:val=\"{}\" w:pos=\"{}\"{} />",
                        val,
                        (t.pos_px * 15.0).round().max(1.0) as i32,
                        extra
                    ));
                }
                ppr.push_str("</w:tabs>");
            }
        }
    }
    if !ppr.is_empty() {
        xml.push_str("<w:pPr>");
        xml.push_str(&ppr);
        xml.push_str("</w:pPr>");
    }
    write_runs_linked(xml, runs, ctx);
    xml.push_str("</w:p>");
}

fn write_table(xml: &mut String, table: &Table, ctx: &mut WriteCtx<'_>) {
    let content_twips = ((ctx.doc.page.width - ctx.doc.page.margin_left - ctx.doc.page.margin_right)
        * 15.0)
        .max(1440.0);
    let cols = table.rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if cols == 0 {
        return;
    }
    let mut weights = table.widths.clone();
    while weights.len() < cols {
        weights.push(1.0);
    }
    weights.truncate(cols);
    for w in weights.iter_mut() {
        if !w.is_finite() || *w <= 0.0 {
            *w = 1.0;
        }
    }
    let sum: f64 = weights.iter().sum();
    let widths: Vec<i32> = weights
        .iter()
        .map(|w| ((w / sum) * content_twips).round().max(240.0) as i32)
        .collect();

    xml.push_str("<w:tbl>");
    xml.push_str(
        "<w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblBorders>\
         <w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"B0B0B0\"/>\
         <w:left w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"B0B0B0\"/>\
         <w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"B0B0B0\"/>\
         <w:right w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"B0B0B0\"/>\
         <w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"B0B0B0\"/>\
         <w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"B0B0B0\"/>\
         </w:tblBorders></w:tblPr>",
    );
    xml.push_str("<w:tblGrid>");
    for w in &widths {
        xml.push_str(&format!("<w:gridCol w:w=\"{}\"/>", w));
    }
    xml.push_str("</w:tblGrid>");
    for (ri, row) in table.rows.iter().enumerate() {
        xml.push_str("<w:tr>");
        if ri == 0 && table.header {
            xml.push_str("<w:trPr><w:tblHeader/></w:trPr>");
        }
        for (ci, cell) in row.iter().enumerate() {
            let w = widths.get(ci).copied().unwrap_or(1440);
            xml.push_str("<w:tc><w:tcPr>");
            xml.push_str(&format!("<w:tcW w:w=\"{}\" w:type=\"dxa\"/>", w));
            if ri == 0 && table.header {
                xml.push_str("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"D9EAD3\"/>");
            }
            xml.push_str("</w:tcPr>");
            if cell.blocks.is_empty() {
                write_paragraph(xml, "", "normal", "left", &None, None, None, &[], ctx);
            } else {
                for b in &cell.blocks {
                    write_block(xml, b, ctx);
                }
            }
            xml.push_str("</w:tc>");
        }
        xml.push_str("</w:tr>");
    }
    xml.push_str("</w:tbl>");
}

fn write_image(xml: &mut String, id: &str, asset_id: &str, width: f64, height: f64, align: &str, alt: &str, ctx: &mut WriteCtx<'_>) {
    let _ = id;
    let Some(media) = ctx.asset_for(asset_id) else {
        ctx.warnings
            .push(crate::t!("cmd.serve.ndoc_warn_image_no_asset", asset_id));
        return;
    };
    let rid = media.rid.clone();
    let file_name = media.file_name.clone();
    ctx.next_doc_pr += 1;
    let n = ctx.next_doc_pr;
    let cx = px_to_emu(width) as i64;
    let cy = px_to_emu(height) as i64;
    let jc = match align {
        "left" => "left",
        "right" => "right",
        _ => "center",
    };
    xml.push_str("<w:p><w:pPr>");
    xml.push_str(&format!("<w:jc w:val=\"{}\"/>", jc));
    xml.push_str("</w:pPr><w:r><w:drawing>");
    xml.push_str(&format!(
        "<wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">\
         <wp:extent cx=\"{}\" cy=\"{}\"/>\
         <wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/>\
         <wp:docPr id=\"{}\" name=\"Picture {}\" descr=\"{}\"/>\
         <wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect=\"1\"/></wp:cNvGraphicFramePr>\
         <a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
         <pic:pic><pic:nvPicPr><pic:cNvPr id=\"{}\" name=\"{}\"/><pic:cNvPicPr/></pic:nvPicPr>\
         <pic:blipFill><a:blip r:embed=\"{}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
         <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm>\
         <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr>\
         </pic:pic></a:graphicData></a:graphic></wp:inline>",
        cx,
        cy,
        n,
        n,
        xml_escape(alt),
        n,
        xml_escape(&file_name),
        rid,
        cx,
        cy
    ));
    xml.push_str("</w:drawing></w:r></w:p>");
}

fn write_block(xml: &mut String, block: &Block, ctx: &mut WriteCtx<'_>) {
    match block {
        Block::Paragraph {
            id,
            style,
            align,
            list,
            indent_left,
            fmt,
            runs,
        } => write_paragraph(xml, id, style, align, list, *indent_left, fmt.as_deref(), runs, ctx),
        Block::Table {
            id,
            header,
            widths,
            rows,
            fmt: _,
        } => {
            let t = Table {
                id: id.clone(),
                header: *header,
                widths: widths.clone(),
                rows: rows.clone(),
                            fmt: None,
};
            write_table(xml, &t, ctx);
        }
        Block::Image {
            id,
            asset_id,
            width,
            height,
            align,
            alt,
        } => write_image(xml, id, asset_id, *width, *height, align, alt, ctx),
        Block::Pagebreak { .. } => {
            xml.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");
        }
    }
}

fn styles_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="22"/><w:szCs w:val="22"/></w:rPr></w:rPrDefault>
<w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>
<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>
<w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/><w:rPr><w:b/><w:sz w:val="56"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:pPr><w:keepNext/><w:spacing w:before="240" w:after="120"/></w:pPr><w:rPr><w:b/><w:sz w:val="36"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/><w:pPr><w:keepNext/><w:spacing w:before="200" w:after="80"/></w:pPr><w:rPr><w:b/><w:sz w:val="28"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:basedOn w:val="Normal"/><w:pPr><w:keepNext/><w:spacing w:before="160" w:after="60"/></w:pPr><w:rPr><w:b/><w:sz w:val="24"/></w:rPr></w:style>
</w:styles>"#
        .to_string()
}

fn numbering_xml() -> String {
    let mut levels = String::new();
    for lvl in 0..6u32 {
        let left = 720 * (lvl + 1);
        let hanging = 360;
        let bullet_char = if lvl % 2 == 0 { "•" } else { "◦" };
        levels.push_str(&format!(
            "<w:lvl w:ilvl=\"{}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"bullet\"/><w:lvlText w:val=\"{}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"{}\"/></w:pPr></w:lvl>",
            lvl, bullet_char, left, hanging
        ));
    }
    let mut dec_levels = String::new();
    for lvl in 0..6u32 {
        let left = 720 * (lvl + 1);
        let hanging = 360;
        let text = format!("%{}.", lvl + 1);
        dec_levels.push_str(&format!(
            "<w:lvl w:ilvl=\"{}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"{}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"{}\"/></w:pPr></w:lvl>",
            lvl, text, left, hanging
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<w:numbering xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
<w:abstractNum w:abstractNumId=\"0\"><w:multiLevelType w:val=\"hybridMultilevel\"/>{}</w:abstractNum>\
<w:abstractNum w:abstractNumId=\"1\"><w:multiLevelType w:val=\"hybridMultilevel\"/>{}</w:abstractNum>\
<w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num>\
<w:num w:numId=\"2\"><w:abstractNumId w:val=\"1\"/></w:num>\
</w:numbering>",
        levels, dec_levels
    )
}

fn content_types_xml(has_images: bool, image_exts: &[String]) -> String {
    let mut defaults = String::from(
        "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>",
    );
    if has_images {
        let mut seen = std::collections::HashSet::new();
        for ext in image_exts {
            if !seen.insert(ext.clone()) {
                continue;
            }
            let mime = match ext.as_str() {
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "gif" => "image/gif",
                _ => "application/octet-stream",
            };
            defaults.push_str(&format!("<Default Extension=\"{}\" ContentType=\"{}\"/>", ext, mime));
        }
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
{}<Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
<Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/>\
<Override PartName=\"/word/numbering.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml\"/>\
<Override PartName=\"/word/settings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml\"/>\
<Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/>\
<Override PartName=\"/docProps/app.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.extended-properties+xml\"/>\
</Types>",
        defaults
    )
}

fn document_rels_xml(media: &HashMap<String, MediaOut>, links: &[(String, String)]) -> String {
    let mut items: Vec<&MediaOut> = media.values().collect();
    items.sort_by(|a, b| a.rid.cmp(&b.rid));
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n\
<Relationship Id=\"rIdStyles\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\n\
<Relationship Id=\"rIdNumbering\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering\" Target=\"numbering.xml\"/>\n\
<Relationship Id=\"rIdSettings\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings\" Target=\"settings.xml\"/>\n",
    );
    for m in items {
        out.push_str(&format!(
            "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"media/{}\"/>\n",
            m.rid, m.file_name
        ));
    }
    for (url, rid) in links {
        out.push_str(&format!(
            "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>\n",
            rid,
            xml_escape(url)
        ));
    }
    out.push_str("</Relationships>");
    out
}

fn root_rels_xml() -> &'static str {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/>\
<Relationship Id=\"rId3\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties\" Target=\"docProps/app.xml\"/>\
</Relationships>"
}

fn core_xml(title: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" \
xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" \
xmlns:dcmitype=\"http://purl.org/dc/dcmitype/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\
<dc:title>{}</dc:title><dc:creator>ntc ndoc</dc:creator><cp:lastModifiedBy>ntc ndoc</cp:lastModifiedBy>\
<dcterms:created xsi:type=\"dcterms:W3CDTF\">2026-01-01T00:00:00Z</dcterms:created>\
<dcterms:modified xsi:type=\"dcterms:W3CDTF\">2026-01-01T00:00:00Z</dcterms:modified>\
</cp:coreProperties>",
        xml_escape(title)
    )
}

fn app_xml() -> &'static str {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\" \
xmlns:vt=\"http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes\">\
<Application>ntc ndoc</Application><DocSecurity>0</DocSecurity><ScaleCrop>false</ScaleCrop>\
<Company></Company><LinksUpToDate>false</LinksUpToDate><SharedDoc>false</SharedDoc>\
<HyperlinksChanged>false</HyperlinksChanged><AppVersion>1.0</AppVersion></Properties>"
}

fn settings_xml() -> &'static str {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<w:settings xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
<w:zoom w:percent=\"100\"/><w:defaultTabStop w:val=\"720\"/></w:settings>"
}

pub fn write_docx(doc: &DocModel) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut ctx = WriteCtx {
        doc,
        media: HashMap::new(),
        used_media: Vec::new(),
        warnings: Vec::new(),
        next_doc_pr: 0,
        links: Vec::new(),
    };
    let title = doc
        .blocks
        .iter()
        .find_map(|b| match b {
            Block::Paragraph { runs, .. } if !runs.is_empty() => {
                let t: String = runs.iter().map(|r| r.text.as_str()).collect();
                if t.trim().is_empty() {
                    None
                } else {
                    Some(t)
                }
            }
            _ => None,
        })
        .unwrap_or_else(|| "Document".to_string());

    let mut body_xml = String::new();
    for block in &doc.blocks {
        write_block(&mut body_xml, block, &mut ctx);
    }
    let _ = &ctx.used_media;

    let page = &doc.page;
    let w_twips = (page.width * 15.0).round().max(1440.0) as i32;
    let h_twips = (page.height * 15.0).round().max(1440.0) as i32;
    let orient = if page.orientation == "landscape" {
        " w:orient=\"landscape\""
    } else {
        ""
    };
    let sect = format!(
        "<w:sectPr><w:pgSz w:w=\"{}\" w:h=\"{}\"{} />\
         <w:pgMar w:top=\"{}\" w:right=\"{}\" w:bottom=\"{}\" w:left=\"{}\" w:header=\"{}\" w:footer=\"{}\" w:gutter=\"0\"/>\
         </w:sectPr>",
        w_twips,
        h_twips,
        orient,
        (page.margin_top * 15.0).round().max(0.0) as i32,
        (page.margin_right * 15.0).round().max(0.0) as i32,
        (page.margin_bottom * 15.0).round().max(0.0) as i32,
        (page.margin_left * 15.0).round().max(0.0) as i32,
        (page.header * 15.0).round().max(0.0) as i32,
        (page.footer * 15.0).round().max(0.0) as i32
    );

    let document_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" \
xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
<w:body>{}{}</w:body></w:document>",
        body_xml, sect
    );

    let has_images = !ctx.media.is_empty();
    let document_rels = document_rels_xml(&ctx.media, &ctx.links);
    let mut media_items: Vec<MediaOut> = ctx.media.into_values().collect();
    media_items.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    let image_exts: Vec<String> = media_items.iter().map(|m| m.ext.clone()).collect();

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut cursor);
        let opt = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let mut add = |name: &str, bytes: &[u8]| -> Result<(), String> {
            zw.start_file(name, opt)
                .map_err(|e| crate::t!("cmd.serve.ndoc_msg_docx_zip_write", e))?;
            zw.write_all(bytes)
                .map_err(|e| crate::t!("cmd.serve.ndoc_msg_docx_zip_write", e))?;
            Ok(())
        };
        add("[Content_Types].xml", content_types_xml(has_images, &image_exts).as_bytes())?;
        add("_rels/.rels", root_rels_xml().as_bytes())?;
        add("docProps/core.xml", core_xml(&title).as_bytes())?;
        add("docProps/app.xml", app_xml().as_bytes())?;
        add("word/document.xml", document_xml.as_bytes())?;
        add("word/_rels/document.xml.rels", document_rels.as_bytes())?;
        add("word/styles.xml", styles_xml().as_bytes())?;
        add("word/numbering.xml", numbering_xml().as_bytes())?;
        add("word/settings.xml", settings_xml().as_bytes())?;
        for m in &media_items {
            add(&format!("word/media/{}", m.file_name), &m.bytes)?;
        }
        zw.finish()
            .map_err(|e| crate::t!("cmd.serve.ndoc_msg_docx_zip_finish", e))?;
    }
    Ok((cursor.into_inner(), ctx.warnings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::commands::builtin::serve::ndoc::model::ListInfo;

    fn sample_doc() -> DocModel {
        let mut doc = DocModel::default();
        doc.assets.insert(
            "img1".to_string(),
            Asset {
                mime: "image/png".to_string(),
                filename: "pixel.png".to_string(),
                data_base64: "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2n1cAAAAASUVORK5CYII=".to_string(),
                width: Some(1.0),
                height: Some(1.0),
            },
        );
        doc.blocks = vec![
            Block::Paragraph {
                id: "p1".to_string(),
                style: "h1".to_string(),
                align: "center".to_string(),
                list: None,
                indent_left: None,
                runs: vec![Run {
                    text: "Hello".to_string(),
                    style: RunStyle {
                        font_family: Some("Calibri".to_string()),
                        font_size_pt: Some(18.0),
                        bold: Some(true),
                        italic: Some(true),
                        underline: Some(true),
                        strike: Some(false),
                        color: Some("#ff0000".to_string()),
                        highlight: Some("#ffff00".to_string()),
                        link: None,
                                            font_family_ea: None,
                        page_field: None,
},
                }],
                            fmt: None,
},
            Block::Paragraph {
                id: "p2".to_string(),
                style: "normal".to_string(),
                align: "left".to_string(),
                list: Some(ListInfo {
                    kind: "bullet".to_string(),
                    level: 0,
                    start: None, ..Default::default() }),
                indent_left: None,
                runs: vec![Run::plain("First item")],
                            fmt: None,
},
            Block::Paragraph {
                id: "p3".to_string(),
                style: "normal".to_string(),
                align: "left".to_string(),
                list: Some(ListInfo {
                    kind: "number".to_string(),
                    level: 1,
                    start: None, ..Default::default() }),
                indent_left: None,
                runs: vec![Run::plain("Second item")],
                            fmt: None,
},
            Block::Table {
                id: "t1".to_string(),
                header: true,
                widths: vec![1.0, 2.0],
                rows: vec![
                    vec![
                        TableCell {
                            blocks: vec![Block::paragraph(vec![Run::plain("A")])],
                            align: None,
                                                    fmt: None,
},
                        TableCell {
                            blocks: vec![Block::paragraph(vec![Run::plain("B")])],
                            align: None,
                                                    fmt: None,
},
                    ],
                    vec![
                        TableCell {
                            blocks: vec![Block::paragraph(vec![Run::plain("1")])],
                            align: None,
                                                    fmt: None,
},
                        TableCell {
                            blocks: vec![Block::paragraph(vec![Run::plain("2")])],
                            align: None,
                                                    fmt: None,
},
                    ],
                ],
                            fmt: None,
},
            Block::Image {
                id: "img".to_string(),
                asset_id: "img1".to_string(),
                width: 120.0,
                height: 80.0,
                align: "center".to_string(),
                alt: "pixel".to_string(),
            },
        ];
        doc
    }

    #[test]
    fn docx_roundtrips_styles_lists_tables_images() {
        let doc = sample_doc();
        let (bytes, warnings) = write_docx(&doc).expect("write");
        assert!(warnings.is_empty(), "warnings: {:?}", warnings);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.docx");
        std::fs::write(&path, &bytes).unwrap();
        let (loaded, read_warnings) = read_docx(&path).expect("read");
        assert!(read_warnings.is_empty(), "read warnings: {:?}", read_warnings);

        let p0 = loaded.blocks[0].as_paragraph().expect("first paragraph");
        assert_eq!(p0.style, "h1");
        assert_eq!(p0.align, "center");
        assert_eq!(p0.runs[0].text, "Hello");
        assert_eq!(p0.runs[0].style.font_family.as_deref(), Some("Calibri"));
        assert_eq!(p0.runs[0].style.font_size_pt, Some(18.0));
        assert_eq!(p0.runs[0].style.bold, Some(true));
        assert_eq!(p0.runs[0].style.italic, Some(true));
        assert_eq!(p0.runs[0].style.underline, Some(true));
        assert_eq!(p0.runs[0].style.color.as_deref(), Some("#ff0000"));
        assert_eq!(p0.runs[0].style.highlight.as_deref(), Some("#ffff00"));

        let l0 = loaded.blocks[1].as_paragraph().expect("bullet");
        let li0 = l0.list.as_ref().expect("list info");
        assert_eq!(li0.kind, "bullet");
        let l1 = loaded.blocks[2].as_paragraph().expect("number");
        let li1 = l1.list.as_ref().expect("list info");
        assert_eq!(li1.kind, "number");
        assert_eq!(li1.level, 1);

        match &loaded.blocks[3] {
            Block::Table { header, rows, .. } => {
                assert!(*header);
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[0][0].blocks[0].as_paragraph().unwrap().text(), "A");
            }
            other => panic!("expected table, got {:?}", other),
        }
        match &loaded.blocks[4] {
            Block::Image { asset_id, width, height, alt, .. } => {
                assert_eq!(asset_id, "img1");
                assert_eq!(*width, 120.0);
                assert_eq!(*height, 80.0);
                assert_eq!(alt, "pixel");
                assert!(loaded.assets.get("img1").is_some());
            }
            other => panic!("expected image, got {:?}", other),
        }
    }

    #[test]
    fn docx_roundtrips_hyperlinks_and_style_alignment() {
        let mut doc = DocModel::default();
        doc.format = "docx".to_string();
        doc.blocks.clear();
        doc.blocks.push(Block::Paragraph {
            id: "p1".into(),
            style: "h1".into(),
            align: "center".into(),
            list: None,
            indent_left: None,
            runs: vec![
                Run::plain("Visit "),
                Run {
                    text: "example".into(),
                    style: RunStyle {
                        link: Some("https://example.com/a?b=1&c=2".into()),
                        underline: Some(true),
                        ..Default::default()
                    },
                },
            ],
                    fmt: None,
});
        let (bytes, _) = write_docx(&doc).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("link.docx");
        std::fs::write(&path, &bytes).unwrap();
        let (read, _) = read_docx(&path).unwrap();
        let p = read.blocks[0].as_paragraph().unwrap();
        assert_eq!(p.align, "center");
        assert_eq!(p.style, "h1");
        assert!(p.runs.iter().any(|r| r.style.link.as_deref() == Some("https://example.com/a?b=1&c=2")));
    }

    #[test]
    fn malformed_or_truncated_docx_returns_clear_error() {
        let dir = tempfile::tempdir().unwrap();
        let junk = dir.path().join("junk.docx");
        std::fs::write(&junk, b"this is not a zip package").unwrap();
        let err = read_docx(&junk).unwrap_err();
        assert!(err.to_lowercase().contains("docx") || err.to_lowercase().contains("zip"), "{err}");

        let doc = sample_doc();
        let (bytes, _) = write_docx(&doc).unwrap();
        let trunc = dir.path().join("trunc.docx");
        std::fs::write(&trunc, &bytes[..bytes.len() / 2]).unwrap();
        let err = read_docx(&trunc).unwrap_err();
        assert!(!err.is_empty());

        let missing = dir.path().join("does-not-exist.docx");
        assert!(read_docx(&missing).is_err());
    }

    #[test]
    fn has_xml_tag_respects_tag_boundaries() {
        assert!(has_xml_tag("<w:body><w:ins w:id=\"1\"/>", "<w:ins"));
        assert!(!has_xml_tag("<w:tblborders><w:insideh/></w:tblborders>", "<w:ins"));
        assert!(has_xml_tag("<w:commentreference w:id=\"0\"/>", "<w:commentreference"));
    }
}


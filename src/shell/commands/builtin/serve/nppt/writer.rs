//! PPTX writer for editable `serve nppt` sessions.
//!
//! Slides are regenerated from the edited presentation model so the saved file
//! matches the canvas. Unrelated package parts (theme, masters, layouts, media)
//! are copied unchanged.

use super::model::{Paragraph, Presentation, Shape, Slide, TextBox, TextRun};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const EMU_PER_PX: f64 = 9525.0;

#[derive(Debug, Clone)]
pub struct UploadedAsset {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub ext: String,
}

struct Package {
    order: Vec<String>,
    files: HashMap<String, Vec<u8>>,
}

impl Package {
    fn read(path: &Path) -> Result<Self, String> {
        let file = fs::File::open(path).map_err(|e| format!("Cannot open presentation: {}", e))?;
        let mut zip =
            ZipArchive::new(file).map_err(|e| format!("Invalid PPTX file: {}", e))?;
        let mut order = Vec::new();
        let mut files = HashMap::new();
        for i in 0..zip.len() {
            let mut entry = zip
                .by_index(i)
                .map_err(|e| format!("Cannot read PPTX entry: {}", e))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_string();
            let mut bytes = Vec::new();
            entry
                .read_to_end(&mut bytes)
                .map_err(|e| format!("Cannot read PPTX entry: {}", e))?;
            if !files.contains_key(&name) {
                order.push(name.clone());
            }
            files.insert(name, bytes);
        }
        Ok(Self { order, files })
    }

    fn get(&self, name: &str) -> Option<&Vec<u8>> {
        self.files.get(name)
    }

    fn put(&mut self, name: &str, bytes: Vec<u8>) {
        if !self.files.contains_key(name) && !self.order.iter().any(|n| n == name) {
            self.order.push(name.to_string());
        }
        self.files.insert(name.to_string(), bytes);
    }

    fn remove(&mut self, name: &str) {
        self.files.remove(name);
    }

    fn write(&self, path: &Path) -> Result<(), String> {
        let tmp = path.with_extension(format!(
            "{}.nppt-tmp",
            path.extension().and_then(|e| e.to_str()).unwrap_or("pptx")
        ));
        {
            let file = fs::File::create(&tmp)
                .map_err(|e| format!("Cannot write temporary file: {}", e))?;
            let mut zw = ZipWriter::new(file);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for name in &self.order {
                if let Some(bytes) = self.files.get(name) {
                    zw.start_file(name.as_str(), opts)
                        .map_err(|e| format!("Cannot write PPTX: {}", e))?;
                    zw.write_all(bytes)
                        .map_err(|e| format!("Cannot write PPTX: {}", e))?;
                }
            }
            zw.finish()
                .map_err(|e| format!("Cannot finish PPTX: {}", e))?;
        }
        let backup = path.with_extension(format!(
            "{}.nppt-bak",
            path.extension().and_then(|e| e.to_str()).unwrap_or("pptx")
        ));
        let had_original = path.exists();
        if had_original {
            let _ = fs::remove_file(&backup);
            fs::rename(path, &backup).map_err(|e| format!("Cannot replace presentation: {}", e))?;
        }
        if let Err(e) = fs::rename(&tmp, path) {
            if had_original {
                let _ = fs::rename(&backup, path);
            }
            let _ = fs::remove_file(&tmp);
            return Err(format!("Cannot replace presentation: {}", e));
        }
        if had_original {
            let _ = fs::remove_file(&backup);
        }
        Ok(())
    }
}

fn esc_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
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

fn esc_text(s: &str) -> String {
    esc_attr(s)
}

fn emu(v: f64) -> f64 {
    (v * EMU_PER_PX).round()
}

fn parse_css_color(raw: &str) -> Result<(u8, u8, u8, Option<u32>), String> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let h = hex.trim();
        let parse2 = |range: std::ops::Range<usize>| -> Result<u8, String> {
            u8::from_str_radix(h.get(range).ok_or_else(|| "Invalid color".to_string())?, 16)
                .map_err(|_| "Invalid color".to_string())
        };
        if h.len() == 6 {
            return Ok((parse2(0..2)?, parse2(2..4)?, parse2(4..6)?, None));
        }
        if h.len() == 8 {
            let alpha = (parse2(6..8)? as f64 / 255.0 * 100000.0).round() as u32;
            return Ok((parse2(0..2)?, parse2(2..4)?, parse2(4..6)?, Some(alpha)));
        }
        return Err(format!("Invalid color '{}'", raw));
    }
    let lower = s.to_ascii_lowercase();
    if lower.starts_with("rgb(") || lower.starts_with("rgba(") {
        let open = s.find('(').ok_or_else(|| "Invalid color".to_string())?;
        let close = s.rfind(')').ok_or_else(|| "Invalid color".to_string())?;
        let parts: Vec<&str> = s[open + 1..close].split(',').map(|p| p.trim()).collect();
        if parts.len() != 3 && parts.len() != 4 {
            return Err(format!("Invalid color '{}'", raw));
        }
        let channel = |p: &str| -> Result<u8, String> {
            let v: f64 = p.parse().map_err(|_| "Invalid color".to_string())?;
            Ok(v.round().clamp(0.0, 255.0) as u8)
        };
        let r = channel(parts[0])?;
        let g = channel(parts[1])?;
        let b = channel(parts[2])?;
        let alpha = if parts.len() == 4 {
            let a: f64 = parts[3].parse().map_err(|_| "Invalid color".to_string())?;
            Some((a.clamp(0.0, 1.0) * 100000.0).round() as u32)
        } else {
            None
        };
        return Ok((r, g, b, alpha));
    }
    Err(format!("Invalid color '{}'", raw))
}

fn color_xml(tag: &str, raw: &str) -> Result<String, String> {
    let (r, g, b, alpha) = parse_css_color(raw)?;
    let mut out = format!(
        "<a:{}><a:srgbClr val=\"{:02X}{:02X}{:02X}\">",
        tag, r, g, b
    );
    if let Some(a) = alpha {
        out.push_str(&format!("<a:alpha val=\"{}\"/>", a));
    }
    out.push_str("</a:srgbClr>");
    out.push_str(&format!("</a:{}>", tag));
    Ok(out)
}

fn solid_fill_xml(color: &str) -> Result<String, String> {
    color_xml("solidFill", color)
}

fn font_parts(font: &str) -> (String, String) {
    let mut parts = font.split(',').map(|p| p.trim().replace('"', "").replace('\'', ""));
    let latin = parts.next().filter(|s| !s.is_empty()).unwrap_or_else(|| "Calibri".to_string());
    let ea = parts
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| latin.clone());
    (latin, ea)
}

fn validation_error(msg: &str) -> Result<(), String> {
    Err(msg.to_string())
}

fn validate_and_collect_uploads(
    pres: &Presentation,
    uploads: &HashMap<String, UploadedAsset>,
    package: &mut Package,
) -> Result<(), String> {
    if !pres.width.is_finite() || !pres.height.is_finite() || pres.width < 1.0 || pres.height < 1.0 {
        return validation_error("Invalid slide size");
    }
    if pres.slides.is_empty() || pres.slides.len() > 500 {
        return validation_error("A presentation needs 1 to 500 slides");
    }
    let mut total_shapes = 0usize;
    let mut used_uploads: HashSet<String> = HashSet::new();
    for slide in &pres.slides {
        if let Some(bg) = &slide.background {
            parse_css_color(bg)?;
        }
        total_shapes += slide.shapes.len();
        if total_shapes > 20000 {
            return validation_error("Too many shapes");
        }
        for sh in &slide.shapes {
            if !(sh.x.is_finite()
                && sh.y.is_finite()
                && sh.w.is_finite()
                && sh.h.is_finite()
                && sh.rotation.is_finite())
            {
                return validation_error("Shape has invalid geometry");
            }
            if sh.w < 0.0 || sh.h < 0.0 || sh.w > 50000.0 || sh.h > 50000.0 {
                return validation_error("Shape size is out of range");
            }
            if sh.x.abs() > 50000.0 || sh.y.abs() > 50000.0 {
                return validation_error("Shape position is out of range");
            }
            let geom = sh.geom.trim();
            if !geom.is_empty()
                && !geom
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                return validation_error("Invalid shape geometry");
            }
            if let Some(fill) = &sh.fill {
                parse_css_color(fill)?;
            }
            if let Some(stroke) = &sh.stroke {
                parse_css_color(stroke)?;
            }
            if let Some(w) = sh.stroke_width {
                if !w.is_finite() || w < 0.0 || w > 1000.0 {
                    return validation_error("Invalid stroke width");
                }
            }
            if let Some(r) = sh.radius {
                if !r.is_finite() || r < 0.0 {
                    return validation_error("Invalid corner radius");
                }
            }
            if let Some(img) = &sh.image {
                let asset = img.asset.trim();
                if asset.starts_with("upload:") {
                    if !uploads.contains_key(asset) {
                        return Err("Image upload is no longer available; upload it again".to_string());
                    }
                    used_uploads.insert(asset.to_string());
                } else if !package.files.contains_key(asset) {
                    return Err(format!("Image asset '{}' is missing", asset));
                }
            }
            if let Some(tb) = &sh.text {
                for par in &tb.paragraphs {
                    for run in &par.runs {
                        if let Some(link) = &run.link {
                            if !link.trim().is_empty() && !is_safe_link(link) {
                                return validation_error("Unsupported hyperlink URL");
                            }
                        }
                    }
                }
            }
            if let Some(link) = &sh.link {
                if !link.trim().is_empty() && !is_safe_link(link) {
                    return validation_error("Unsupported hyperlink URL");
                }
            }
        }
    }
    // Insert referenced pending uploads under deterministic media names.
    let mut sorted: Vec<String> = used_uploads.into_iter().collect();
    sorted.sort();
    for (idx, token) in sorted.iter().enumerate() {
        let up = uploads.get(token).ok_or_else(|| "Missing upload".to_string())?;
        let raw = token.strip_prefix("upload:").unwrap_or(token);
        let stem: String = raw
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' { c } else { '_' })
            .collect();
        let stem = if stem.is_empty() || stem == "." || stem == ".." {
            format!("image_{}.{}", idx + 1, up.ext)
        } else if !stem.contains('.') {
            format!("{}.{}", stem, up.ext)
        } else {
            stem
        };
        let part = format!("ppt/media/{}", stem);
        if !package.files.contains_key(&part) {
            package.put(&part, up.bytes.clone());
        }
    }
    Ok(())
}

fn is_safe_link(link: &str) -> bool {
    let l = link.trim().to_ascii_lowercase();
    l.starts_with("http://")
        || l.starts_with("https://")
        || l.starts_with("mailto:")
        || l.starts_with("tel:")
        || l.starts_with("file:")
        || l.starts_with('#')
}

fn sanitize_name(name: &str, fallback: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control())
        .take(80)
        .collect();
    if cleaned.trim().is_empty() {
        fallback.to_string()
    } else {
        cleaned
    }
}

fn media_part_for_asset(asset: &str, uploads: &HashMap<String, UploadedAsset>) -> Option<String> {
    if let Some(raw) = asset.strip_prefix("upload:") {
        let stem: String = raw
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' { c } else { '_' })
            .collect();
        let stem = if stem.is_empty() || stem == "." || stem == ".." {
            return None;
        } else {
            stem
        };
        if stem.contains('.') {
            Some(format!("ppt/media/{}", stem))
        } else {
            uploads
                .get(asset)
                .map(|u| format!("ppt/media/{}.{}", stem, u.ext))
        }
    } else {
        Some(asset.trim().to_string())
    }
}

struct SlideRels {
    layout_target: String,
    items: Vec<String>,
    next_id: u32,
    images: HashMap<String, String>,
    links: HashMap<String, String>,
}

impl SlideRels {
    fn new(layout_target: &str) -> Self {
        Self {
            layout_target: layout_target.to_string(),
            items: Vec::new(),
            next_id: 2,
            images: HashMap::new(),
            links: HashMap::new(),
        }
    }

    fn add_image(&mut self, part: &str) -> String {
        if let Some(rid) = self.images.get(part) {
            return rid.clone();
        }
        let rid = format!("rId{}", self.next_id);
        self.next_id += 1;
        let target = part.strip_prefix("ppt/").unwrap_or(part);
        let target = if target.starts_with('/') {
            target.to_string()
        } else {
            format!("../{}", target)
        };
        self.items.push(format!(
            "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"{}\"/>",
            rid,
            esc_attr(&target)
        ));
        self.images.insert(part.to_string(), rid.clone());
        rid
    }

    fn add_link(&mut self, url: &str) -> String {
        if let Some(rid) = self.links.get(url) {
            return rid.clone();
        }
        let rid = format!("rId{}", self.next_id);
        self.next_id += 1;
        self.items.push(format!(
            "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>",
            rid,
            esc_attr(url)
        ));
        self.links.insert(url.to_string(), rid.clone());
        rid
    }

    fn to_xml(&self) -> String {
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
        );
        let layout_target = self.layout_target.replace('\\', "/");
        out.push_str(&format!(
            "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout\" Target=\"{}\"/>",
            esc_attr(&layout_target)
        ));
        for item in &self.items {
            out.push_str(item);
        }
        out.push_str("</Relationships>");
        out
    }
}

fn xfrm_xml(sh: &Shape) -> String {
    let rot = if sh.rotation.abs() > 0.0001 {
        format!(" rot=\"{}\"", (sh.rotation * 60000.0).round() as i64)
    } else {
        String::new()
    };
    format!(
        "<a:xfrm{}><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm>",
        rot,
        emu(sh.x) as i64,
        emu(sh.y) as i64,
        emu(sh.w.max(0.0)) as i64,
        emu(sh.h.max(0.0)) as i64,
    )
}

fn geom_xml(sh: &Shape) -> String {
    let raw = sh.geom.trim();
    let prst = if raw.is_empty() { "rect" } else { raw };
    let adj = if prst.eq_ignore_ascii_case("roundRect") {
        let min_dim = sh.w.min(sh.h).max(0.001);
        let radius = sh.radius.unwrap_or(0.0).max(0.0);
        if radius > 0.0 {
            let val = ((radius / min_dim) * 100000.0).round().clamp(0.0, 50000.0) as i64;
            format!("<a:avLst><a:gd name=\"adj\" fmla=\"val {}\"/></a:avLst>", val)
        } else {
            "<a:avLst><a:gd name=\"adj\" fmla=\"val 0\"/></a:avLst>".to_string()
        }
    } else {
        "<a:avLst/>".to_string()
    };
    format!("<a:prstGeom prst=\"{}\">{}</a:prstGeom>", esc_attr(prst), adj)
}

fn line_xml(sh: &Shape) -> Result<String, String> {
    let Some(color) = &sh.stroke else {
        return Ok(String::new());
    };
    let w = sh.stroke_width.unwrap_or(1.0).max(0.0);
    if w <= 0.0 {
        return Ok(String::new());
    }
    let fill = solid_fill_xml(color)?;
    Ok(format!(
        "<a:ln w=\"{}\">{}</a:ln>",
        emu(w) as i64,
        fill
    ))
}

fn shape_fill_xml(sh: &Shape) -> Result<String, String> {
    match &sh.fill {
        Some(color) => solid_fill_xml(color),
        None => Ok("<a:noFill/>".to_string()),
    }
}

fn run_xml(run: &TextRun, rels: &mut SlideRels) -> Result<String, String> {
    let size = (run.size.max(1.0) * 75.0).round() as i64;
    let mut attrs = format!("lang=\"en-US\" sz=\"{}\" dirty=\"0\"", size);
    if run.bold {
        attrs.push_str(" b=\"1\"");
    }
    if run.italic {
        attrs.push_str(" i=\"1\"");
    }
    if run.underline {
        attrs.push_str(" u=\"sng\"");
    }
    if run.spacing.abs() > 0.0001 {
        attrs.push_str(&format!(" spc=\"{}\"", (run.spacing * 75.0).round() as i64));
    }
    let mut rpr = format!("<a:rPr {}>", attrs);
    rpr.push_str(&solid_fill_xml(&run.color)?);
    let (latin, ea) = font_parts(&run.font);
    rpr.push_str(&format!(
        "<a:latin typeface=\"{}\"/><a:ea typeface=\"{}\"/><a:cs typeface=\"{}\"/>",
        esc_attr(&latin),
        esc_attr(&ea),
        esc_attr(&latin)
    ));
    if let Some(link) = &run.link {
        if !link.trim().is_empty() {
            let rid = rels.add_link(link.trim());
            rpr.push_str(&format!(
                "<a:hlinkClick r:id=\"{}\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"/>",
                rid
            ));
        }
    }
    rpr.push_str("</a:rPr>");
    Ok(format!(
        "<a:r>{}<a:t>{}</a:t></a:r>",
        rpr,
        esc_text(&run.text)
    ))
}

fn paragraph_xml(par: &Paragraph, rels: &mut SlideRels) -> Result<String, String> {
    let max_size = par
        .runs
        .iter()
        .map(|r| r.size)
        .fold(0.0_f64, |a, b| a.max(b))
        .max(1.0);
    let pct = if par.line_height > 0.0 {
        (par.line_height / (max_size * 1.2) * 100000.0).round().clamp(1000.0, 1000000.0) as i64
    } else {
        100000
    };
    let algn = match par.align.as_str() {
        "center" => "ctr",
        "right" => "r",
        "justify" => "just",
        _ => "l",
    };
    let mut ppr = format!("<a:pPr algn=\"{}\"", algn);
    if par.latin_ln_brk {
        ppr.push_str(" latinLnBrk=\"1\"");
    }
    ppr.push('>');
    ppr.push_str(&format!(
        "<a:lnSpc><a:spcPct val=\"{}\"/></a:lnSpc>",
        pct
    ));
    if par.space_before > 0.0 {
        ppr.push_str(&format!(
            "<a:spcBef><a:spcPts val=\"{}\"/></a:spcBef>",
            (par.space_before * 75.0).round() as i64
        ));
    }
    if par.space_after > 0.0 {
        ppr.push_str(&format!(
            "<a:spcAft><a:spcPts val=\"{}\"/></a:spcAft>",
            (par.space_after * 75.0).round() as i64
        ));
    }
    ppr.push_str("</a:pPr>");
    let mut out = format!("<a:p>{}", ppr);
    let mut wrote_run = false;
    for run in &par.runs {
        out.push_str(&run_xml(run, rels)?);
        wrote_run = true;
    }
    if !wrote_run {
        let size = (max_size * 75.0).round() as i64;
        out.push_str(&format!(
            "<a:endParaRPr lang=\"en-US\" sz=\"{}\" dirty=\"0\"/>",
            size
        ));
    }
    out.push_str("</a:p>");
    Ok(out)
}

fn text_body_xml(tb: &TextBox, rels: &mut SlideRels) -> Result<String, String> {
    let wrap = if tb.wrap { "square" } else { "none" };
    let anchor = match tb.anchor.as_str() {
        "middle" => "ctr",
        "bottom" => "b",
        _ => "t",
    };
    let mut out = format!(
        "<p:txBody><a:bodyPr wrap=\"{}\" lIns=\"{}\" tIns=\"{}\" rIns=\"{}\" bIns=\"{}\" anchor=\"{}\"><a:normAutofit/></a:bodyPr><a:lstStyle/>",
        wrap,
        emu(tb.inset_left) as i64,
        emu(tb.inset_top) as i64,
        emu(tb.inset_right) as i64,
        emu(tb.inset_bottom) as i64,
        anchor
    );
    for par in &tb.paragraphs {
        out.push_str(&paragraph_xml(par, rels)?);
    }
    out.push_str("</p:txBody>");
    Ok(out)
}

fn shape_xml(
    sh: &Shape,
    shape_id: u32,
    uploads: &HashMap<String, UploadedAsset>,
    rels: &mut SlideRels,
) -> Result<String, String> {
    if sh.kind == "image" {
        let Some(img) = &sh.image else {
            return Ok(String::new());
        };
        let Some(part) = media_part_for_asset(&img.asset, uploads) else {
            return Err("Invalid image asset".to_string());
        };
        let rid = rels.add_image(&part);
        let cname = sanitize_name(&sh.name, &format!("Picture {}", shape_id));
        let mut cnv = format!(
            "<p:cNvPr id=\"{}\" name=\"{}\"/>",
            shape_id,
            esc_attr(&cname)
        );
        if let Some(link) = &sh.link {
            if !link.trim().is_empty() {
                let lrid = rels.add_link(link.trim());
                cnv = format!(
                    "<p:cNvPr id=\"{}\" name=\"{}\"><a:hlinkClick r:id=\"{}\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"/></p:cNvPr>",
                    shape_id,
                    esc_attr(&cname),
                    lrid
                );
            }
        }
        let mut src_rect = String::new();
        if let Some(c) = &img.crop {
            if c.l > 0.0 || c.r > 0.0 || c.t > 0.0 || c.b > 0.0 {
                let pct = |v: f64| -> i64 { (v.clamp(0.0, 1.0) * 100000.0).round() as i64 };
                src_rect = format!(
                    "<a:srcRect l=\"{}\" t=\"{}\" r=\"{}\" b=\"{}\"/>",
                    pct(c.l),
                    pct(c.t),
                    pct(c.r),
                    pct(c.b)
                );
            }
        }
        let geom = if sh.radius.unwrap_or(0.0) > 0.0 {
            geom_xml(sh)
        } else {
            "<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>".to_string()
        };
        let mut sp_pr = format!(
            "<p:spPr>{}{}",
            xfrm_xml(sh),
            geom
        );
        sp_pr.push_str(&line_xml(sh)?);
        sp_pr.push_str("</p:spPr>");
        return Ok(format!(
            "<p:pic><p:nvPicPr>{cnv}<p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"{rid}\"/>{src_rect}<a:stretch><a:fillRect/></a:stretch></p:blipFill>{sp_pr}</p:pic>",
            cnv = cnv,
            rid = rid,
            src_rect = src_rect,
            sp_pr = sp_pr
        ));
    }

    let is_text_box = sh.text.is_some() && sh.fill.is_none() && sh.stroke.is_none();
    let fallback_name = if is_text_box {
        format!("TextBox {}", shape_id)
    } else {
        format!("Shape {}", shape_id)
    };
    let cname = sanitize_name(&sh.name, &fallback_name);
    let mut cnv = format!(
        "<p:cNvPr id=\"{}\" name=\"{}\"/>",
        shape_id,
        esc_attr(&cname)
    );
    if let Some(link) = &sh.link {
        if !link.trim().is_empty() {
            let lrid = rels.add_link(link.trim());
            cnv = format!(
                "<p:cNvPr id=\"{}\" name=\"{}\"><a:hlinkClick r:id=\"{}\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"/></p:cNvPr>",
                shape_id,
                esc_attr(&cname),
                lrid
            );
        }
    }
    let cnv_sp = if is_text_box {
        "<p:cNvSpPr txBox=\"1\"/>"
    } else {
        "<p:cNvSpPr/>"
    };
    let mut sp_pr = format!(
        "<p:spPr>{}{}{}",
        xfrm_xml(sh),
        geom_xml(sh),
        shape_fill_xml(sh)?
    );
    sp_pr.push_str(&line_xml(sh)?);
    sp_pr.push_str("</p:spPr>");
    let tx = if let Some(tb) = &sh.text {
        text_body_xml(tb, rels)?
    } else {
        String::new()
    };
    Ok(format!(
        "<p:sp><p:nvSpPr>{cnv}{cnv_sp}<p:nvPr/></p:nvSpPr>{sp_pr}{tx}</p:sp>",
        cnv = cnv,
        cnv_sp = cnv_sp,
        sp_pr = sp_pr,
        tx = tx
    ))
}

fn slide_xml(
    pres: &Presentation,
    slide: &Slide,
    uploads: &HashMap<String, UploadedAsset>,
    rels: &mut SlideRels,
) -> Result<String, String> {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<p:sld xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\"><p:cSld>",
    );
    if let Some(bg) = &slide.background {
        let fill = solid_fill_xml(bg)?;
        out.push_str(&format!(
            "<p:bg><p:bgPr>{}<a:effectLst/></p:bgPr></p:bg>",
            fill
        ));
    }
    out.push_str(
        "<p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>",
    );
    let mut shape_id = 2u32;
    for sh in &slide.shapes {
        let xml = shape_xml(sh, shape_id, uploads, rels)?;
        if !xml.is_empty() {
            out.push_str(&xml);
            shape_id += 1;
        }
    }
    out.push_str("</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>");
    let _ = pres;
    Ok(out)
}

#[derive(Debug, Clone)]
struct RelEntry {
    id: String,
    rel_type: String,
    target: String,
    target_mode: Option<String>,
}

fn parse_relationships(xml: &str) -> Vec<RelEntry> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut out = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name();
                let local = name.as_ref().rsplit(':').next().unwrap_or("").to_ascii_lowercase();
                if local == "relationship" {
                    let mut id = String::new();
                    let mut rel_type = String::new();
                    let mut target = String::new();
                    let mut target_mode = None;
                    for attr in e.attributes().with_checks(false).flatten() {
                        let key = attr.key.as_ref().to_ascii_lowercase();
                        let v = attr.value.to_string();
                        match key.as_str() {
                            "id" => id = v,
                            "type" => rel_type = v,
                            "target" => target = v,
                            "targetmode" => target_mode = Some(v),
                            _ => {}
                        }
                    }
                    out.push(RelEntry {
                        id,
                        rel_type,
                        target,
                        target_mode,
                    });
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    out
}

#[derive(Debug, Clone)]
struct ContentEntry {
    tag: String,
    attrs: Vec<(String, String)>,
}

fn parse_content_types(xml: &str) -> Vec<ContentEntry> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut out = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name();
                let local = name.as_ref().rsplit(':').next().unwrap_or("").to_string();
                if local.eq_ignore_ascii_case("Default") || local.eq_ignore_ascii_case("Override") {
                    let mut attrs = Vec::new();
                    for attr in e.attributes().with_checks(false).flatten() {
                        attrs.push((
                            attr.key.as_ref().to_string(),
                            attr.value.to_string(),
                        ));
                    }
                    out.push(ContentEntry { tag: local, attrs });
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    out
}

fn find_layout_target(pkg: &Package) -> String {
    let mut candidates: Vec<&String> = pkg
        .order
        .iter()
        .filter(|n| {
            n.starts_with("ppt/slides/_rels/")
                && n.ends_with(".xml.rels")
        })
        .collect();
    candidates.sort();
    for name in candidates {
        if let Some(bytes) = pkg.get(name) {
            if let Ok(text) = String::from_utf8(bytes.clone()) {
                for rel in parse_relationships(&text) {
                    if rel.rel_type.ends_with("/slideLayout") && !rel.target.is_empty() {
                        return rel.target;
                    }
                }
            }
        }
    }
    "../slideLayouts/slideLayout1.xml".to_string()
}

fn content_type_for_ext(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "svg" => Some("image/svg+xml"),
        "bmp" => Some("image/bmp"),
        "tif" | "tiff" => Some("image/tiff"),
        _ => None,
    }
}

pub fn save_presentation(
    path: &Path,
    pres: &Presentation,
    uploads: &HashMap<String, UploadedAsset>,
) -> Result<(), String> {
    let mut pkg = Package::read(path)?;
    let original_pres_xml = pkg
        .get("ppt/presentation.xml")
        .and_then(|b| String::from_utf8(b.clone()).ok())
        .ok_or_else(|| "Invalid PPTX: missing presentation.xml".to_string())?;
    let original_pres_rels = pkg
        .get("ppt/_rels/presentation.xml.rels")
        .and_then(|b| String::from_utf8(b.clone()).ok())
        .unwrap_or_default();
    let original_content_types = pkg
        .get("[Content_Types].xml")
        .and_then(|b| String::from_utf8(b.clone()).ok())
        .ok_or_else(|| "Invalid PPTX: missing [Content_Types].xml".to_string())?;

    validate_and_collect_uploads(pres, uploads, &mut pkg)?;

    let layout_target = find_layout_target(&pkg);
    let slide_count = pres.slides.len();

    // Remove old slide parts and slide relationships.
    let old_names: Vec<String> = pkg
        .order
        .iter()
        .filter(|n| {
            (n.starts_with("ppt/slides/slide") && n.ends_with(".xml"))
                || (n.starts_with("ppt/slides/_rels/slide") && n.ends_with(".xml.rels"))
        })
        .cloned()
        .collect();
    for n in old_names {
        pkg.remove(&n);
    }

    // Generate slides and their relationships.
    for (idx, slide) in pres.slides.iter().enumerate() {
        let n = idx + 1;
        let mut rels = SlideRels::new(&layout_target);
        let xml = slide_xml(pres, slide, uploads, &mut rels)?;
        pkg.put(&format!("ppt/slides/slide{}.xml", n), xml.into_bytes());
        pkg.put(
            &format!("ppt/slides/_rels/slide{}.xml.rels", n),
            rels.to_xml().into_bytes(),
        );
    }

    // Update presentation.xml slide list.
    let mut slide_ids = String::from("<p:sldIdLst>");
    for i in 0..slide_count {
        slide_ids.push_str(&format!(
            "<p:sldId id=\"{}\" r:id=\"rIdNpptSlide{}\"/>",
            256 + i,
            i + 1
        ));
    }
    slide_ids.push_str("</p:sldIdLst>");
    let new_pres_xml = replace_sld_id_list(&original_pres_xml, &slide_ids)
        .ok_or_else(|| "Invalid PPTX: presentation.xml has no slide list".to_string())?;
    pkg.put("ppt/presentation.xml", new_pres_xml.into_bytes());

    // Update presentation relationships: keep non-slide rels, add new slide rels.
    let old_rels = parse_relationships(&original_pres_rels);
    let mut new_rels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    );
    for rel in &old_rels {
        if rel.rel_type.ends_with("/slide") {
            continue;
        }
        let mode = rel
            .target_mode
            .as_ref()
            .map(|m| format!(" TargetMode=\"{}\"", esc_attr(m)))
            .unwrap_or_default();
        new_rels.push_str(&format!(
            "<Relationship Id=\"{}\" Type=\"{}\" Target=\"{}\"{}/>",
            esc_attr(&rel.id),
            esc_attr(&rel.rel_type),
            esc_attr(&rel.target),
            mode
        ));
    }
    for i in 0..slide_count {
        new_rels.push_str(&format!(
            "<Relationship Id=\"rIdNpptSlide{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide\" Target=\"slides/slide{}.xml\"/>",
            i + 1,
            i + 1
        ));
    }
    new_rels.push_str("</Relationships>");
    pkg.put(
        "ppt/_rels/presentation.xml.rels",
        new_rels.into_bytes(),
    );

    // Update [Content_Types].xml: remove old slide overrides, add new slides and
    // uploaded image defaults.
    let ct_entries = parse_content_types(&original_content_types);
    let mut new_ct = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">",
    );
    let mut have_defaults: HashSet<String> = HashSet::new();
    for entry in &ct_entries {
        let attr = |key: &str| -> String {
            entry
                .attrs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        if entry.tag.eq_ignore_ascii_case("Default") {
            let ext = attr("Extension");
            if !ext.is_empty() {
                have_defaults.insert(ext.to_ascii_lowercase());
            }
            new_ct.push_str(&format!(
                "<Default Extension=\"{}\" ContentType=\"{}\"/>",
                esc_attr(&ext),
                esc_attr(&attr("ContentType"))
            ));
        } else {
            let part = attr("PartName");
            if part.starts_with("/ppt/slides/slide") && part.ends_with(".xml") {
                continue;
            }
            new_ct.push_str(&format!(
                "<Override PartName=\"{}\" ContentType=\"{}\"/>",
                esc_attr(&part),
                esc_attr(&attr("ContentType"))
            ));
        }
    }
    for i in 0..slide_count {
        new_ct.push_str(&format!(
            "<Override PartName=\"/ppt/slides/slide{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>",
            i + 1
        ));
    }
    // Add defaults for any media extensions present but missing.
    let extensions: Vec<String> = pkg
        .order
        .iter()
        .filter_map(|n| {
            n.strip_prefix("ppt/media/")
                .and_then(|rest| rest.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()))
        })
        .collect();
    for ext in extensions {
        if have_defaults.contains(&ext) {
            continue;
        }
        if let Some(mime) = content_type_for_ext(&ext) {
            new_ct.push_str(&format!(
                "<Default Extension=\"{}\" ContentType=\"{}\"/>",
                esc_attr(&ext),
                esc_attr(mime)
            ));
            have_defaults.insert(ext);
        }
    }
    new_ct.push_str("</Types>");
    pkg.put("[Content_Types].xml", new_ct.into_bytes());

    // Update docProps/app.xml slide count when present.
    if let Some(app) = pkg.get("docProps/app.xml").and_then(|b| String::from_utf8(b.clone()).ok()) {
        let updated = replace_xml_number(&app, "Slides", slide_count);
        pkg.put("docProps/app.xml", updated.into_bytes());
    }

    pkg.write(path)
}

fn replace_sld_id_list(xml: &str, replacement: &str) -> Option<String> {
    if let Some(start) = xml.find("<p:sldIdLst") {
        let open_end = xml[start..].find('>')? + start;
        if xml[start..open_end].ends_with("/>") {
            let mut out = String::new();
            out.push_str(&xml[..start]);
            out.push_str(replacement);
            out.push_str(&xml[open_end + 1..]);
            return Some(out);
        }
        if let Some(close_rel) = xml[open_end + 1..].find("</p:sldIdLst>") {
            let close = open_end + 1 + close_rel + "</p:sldIdLst>".len();
            let mut out = String::new();
            out.push_str(&xml[..start]);
            out.push_str(replacement);
            out.push_str(&xml[close..]);
            return Some(out);
        }
    }
    // No slide list: insert before closing presentation tag.
    let close = xml.rfind("</p:presentation>")?;
    let mut out = String::new();
    out.push_str(&xml[..close]);
    out.push_str(replacement);
    out.push_str(&xml[close..]);
    Some(out)
}

fn replace_xml_number(xml: &str, tag: &str, value: usize) -> String {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    if let (Some(s), Some(e_rel)) = (xml.find(&open), xml.find(&close)) {
        let start = s + open.len();
        if e_rel >= start {
            let mut out = String::new();
            out.push_str(&xml[..start]);
            out.push_str(&value.to_string());
            out.push_str(&xml[e_rel..]);
            return out;
        }
    }
    xml.to_string()
}


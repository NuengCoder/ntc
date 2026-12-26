//! HTML, Markdown and TXT conversion for `serve ndoc`.

use super::doc;
use super::docx;
use super::model::{
    compact_runs, normalize_hex, normalize_model, Asset, Block, DocModel, ListInfo,
    Paragraph, Run, RunStyle, TableCell,
};
use std::collections::HashMap;
use std::path::Path;

pub fn supported_ext(ext: &str) -> bool {
    matches!(ext, "docx" | "doc" | "html" | "htm" | "md" | "markdown" | "txt")
}

pub fn canonical_format(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "docx" => "docx",
        "doc" => "doc",
        "html" | "htm" => "html",
        "md" | "markdown" => "md",
        "txt" => "txt",
        _ => "txt",
    }
}

pub fn new_document(format: &str) -> DocModel {
    let mut doc = DocModel::default();
    doc.format = canonical_format(format).to_string();
    doc
}

pub fn load_document(path: &Path) -> Result<(DocModel, Vec<String>), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "doc" {
        return doc::read_doc(path);
    }
    if ext == "docx" {
        match docx::read_docx(path) {
            Ok(r) => return Ok(r),
            Err(e) => {
                // Some `.docx` files are actually legacy Word binaries, RTF
                // or plain text; try those before surfacing the error.
                let data = std::fs::read(path).unwrap_or_default();
                if data.len() >= 8 && &data[0..8] == b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1"
                    || data.starts_with(b"{\\rtf")
                {
                    return doc::read_doc(path);
                }
                return Err(e);
            }
        }
    }
    let raw = std::fs::read_to_string(path)
        .map_err(|e| crate::t!("cmd.serve.ndoc_msg_read_failed", e))?;
    let text = raw.trim_start_matches('\u{feff}');
    let fmt = canonical_format(&ext);
    let mut warnings = Vec::new();
    let mut doc = match fmt {
        "html" => parse_html(text, &mut warnings),
        "md" => parse_markdown(text, &mut warnings),
        _ => parse_txt(text),
    };
    doc.format = fmt.to_string();
    normalize_model(&mut doc, fmt);
    Ok((doc, warnings))
}

pub fn serialize_document(ext: &str, doc: &DocModel) -> Result<(Vec<u8>, Vec<String>), String> {
    match canonical_format(ext) {
        "docx" => docx::write_docx(doc),
        "doc" => doc::write_doc(doc),
        "html" => {
            let mut warnings = Vec::new();
            let html = write_html(doc, &mut warnings);
            Ok((html.into_bytes(), warnings))
        }
        "md" => {
            let mut warnings = Vec::new();
            let md = write_markdown(doc, &mut warnings);
            Ok((md.into_bytes(), warnings))
        }
        _ => {
            let mut warnings = Vec::new();
            let txt = write_txt(doc, &mut warnings);
            Ok((txt.into_bytes(), warnings))
        }
    }
}

// ── HTML output ──────────────────────────────────────────────────────────

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn css_style(style: &RunStyle) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(f) = &style.font_family {
        parts.push(format!("font-family:'{}'", f.replace('\'', "")));
    }
    if let Some(sz) = style.font_size_pt {
        parts.push(format!("font-size:{}pt", fmt_num(sz)));
    }
    if style.bold == Some(true) {
        parts.push("font-weight:700".to_string());
    }
    if style.italic == Some(true) {
        parts.push("font-style:italic".to_string());
    }
    let mut deco: Vec<&str> = Vec::new();
    if style.underline == Some(true) {
        deco.push("underline");
    }
    if style.strike == Some(true) {
        deco.push("line-through");
    }
    if !deco.is_empty() {
        parts.push(format!("text-decoration:{}", deco.join(" ")));
    }
    if let Some(c) = style.color.as_deref().and_then(normalize_hex) {
        parts.push(format!("color:{}", c));
    }
    if let Some(c) = style.highlight.as_deref().and_then(normalize_hex) {
        parts.push(format!("background-color:{}", c));
    }
    parts.join(";")
}

fn fmt_num(n: f64) -> String {
    if (n - n.round()).abs() < 0.001 {
        format!("{}", n.round() as i64)
    } else {
        format!("{:.2}", n)
    }
}

fn html_runs(runs: &[Run]) -> String {
    let mut out = String::new();
    for run in runs {
        if run.text.is_empty() {
            continue;
        }
        let mut text = esc(&run.text).replace('\n', "<br>");
        let style = css_style(&run.style);
        if let Some(url) = &run.style.link {
            text = format!("<a href=\"{}\">{}</a>", esc(url), text);
        }
        if !style.is_empty() {
            text = format!("<span style=\"{}\">{}</span>", esc(&style), text);
        }
        out.push_str(&text);
    }
    out
}

fn align_style(align: &str) -> String {
    match align {
        "center" | "right" | "justify" => format!(" style=\"text-align:{}\"", align),
        _ => String::new(),
    }
}

fn html_block(block: &Block, doc: &DocModel, warnings: &mut Vec<String>) -> String {
    match block {
        Block::Paragraph {
            style,
            align,
            list,
            indent_left,
            runs,
            ..
        } => {
            let inner = html_runs(runs);
            if let Some(li) = list {
                let tag = if li.kind == "number" { "ol" } else { "ul" };
                let level = li.level.min(5) as usize;
                let margin = indent_left.unwrap_or(0.0) + (level as f64) * 24.0;
                format!(
                    "<{tag} class=\"ndoc-list\" style=\"margin:4px 0 4px {}pt\"><li data-level=\"{}\"{}>{}</li></{tag}>",
                    fmt_num(margin),
                    li.level.min(5),
                    align_style(align),
                    inner
                )
            } else {
                let tag = match style.as_str() {
                    "title" | "h1" => "h1",
                    "h2" => "h2",
                    "h3" => "h3",
                    _ => "p",
                };
                let class = if style == "title" {
                    " class=\"doc-title\""
                } else if style == "toc" {
                    " class=\"toc-line\""
                } else {
                    ""
                };
                let indent = indent_left
                    .map(|v| format!("margin-left:{}pt;", fmt_num(v)))
                    .unwrap_or_default();
                let mut st = align_style(align);
                if !indent.is_empty() {
                    if st.is_empty() {
                        st = format!(" style=\"{}\"", indent);
                    } else {
                        st = st.replacen("style=\"", &format!("style=\"{}", indent), 1);
                    }
                }
                format!("<{tag}{class}{st}>{}</{tag}>", inner)
            }
        }
        Block::Table {
            header,
            widths,
            rows,
            ..
        } => {
            let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
            if cols == 0 {
                return String::new();
            }
            let mut ws = widths.clone();
            while ws.len() < cols {
                ws.push(1.0);
            }
            ws.truncate(cols);
            let sum: f64 = ws.iter().filter(|w| **w > 0.0).sum::<f64>().max(1.0);
            let mut out = String::from("<table style=\"width:100%;border-collapse:collapse\"><colgroup>");
            for w in &ws {
                let pct = if *w > 0.0 { w / sum * 100.0 } else { 100.0 / cols as f64 };
                out.push_str(&format!("<col style=\"width:{:.2}%\">", pct));
            }
            out.push_str("</colgroup>");
            let mut body_rows: Vec<String> = Vec::new();
            for (ri, row) in rows.iter().enumerate() {
                let is_head = *header && ri == 0;
                body_rows.push(html_table_row(row, is_head, doc, warnings));
            }
            if *header && !body_rows.is_empty() {
                out.push_str("<thead>");
                out.push_str(&body_rows[0]);
                out.push_str("</thead><tbody>");
                for r in &body_rows[1..] {
                    out.push_str(r);
                }
                out.push_str("</tbody>");
            } else {
                out.push_str("<tbody>");
                for r in &body_rows {
                    out.push_str(r);
                }
                out.push_str("</tbody>");
            }
            out.push_str("</table>");
            out
        }
        Block::Image {
            asset_id,
            width,
            height,
            align,
            alt,
            ..
        } => {
            if let Some(asset) = doc.assets.get(asset_id) {
                let mime = if asset.mime.is_empty() { "image/png" } else { &asset.mime };
                let src = format!("data:{};base64,{}", mime, asset.data_base64);
                format!(
                    "<div class=\"ndoc-img-block\" style=\"text-align:{}\"><img data-asset-id=\"{}\" src=\"{}\" alt=\"{}\" style=\"width:{}px;height:{}px;max-width:100%\"></div>",
                    align,
                    esc(asset_id),
                    esc(&src),
                    esc(alt),
                    fmt_num(*width),
                    fmt_num(*height)
                )
            } else {
                warnings.push(crate::t!("cmd.serve.ndoc_warn_html_missing_image", asset_id));
                format!("<p>[Image: {}]</p>", esc(alt))
            }
        }
        Block::Pagebreak { .. } => "<div class=\"ndoc-pagebreak\"></div>".to_string(),
    }
}

fn html_blocks_out(blocks: &[Block], doc: &DocModel, warnings: &mut Vec<String>) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < blocks.len() {
        if let Block::Paragraph {
            list: Some(li),
            ..
        } = &blocks[i]
        {
            let kind = if li.kind == "number" { "number" } else { "bullet" };
            let tag = if kind == "number" { "ol" } else { "ul" };
            out.push_str(&format!(
                "<{tag} class=\"ndoc-list\" style=\"margin:4px 0 8px;padding-left:28px\">"
            ));
            while i < blocks.len() {
                let Block::Paragraph {
                    align,
                    list: Some(next_li),
                    indent_left,
                    runs,
                    ..
                } = &blocks[i]
                else {
                    break;
                };
                let next_kind = if next_li.kind == "number" {
                    "number"
                } else {
                    "bullet"
                };
                if next_kind != kind {
                    break;
                }
                let level = next_li.level.min(5) as usize;
                let margin = indent_left.unwrap_or(0.0) + (level as f64) * 24.0;
                let mut li_style = format!("margin-left:{}pt;", fmt_num(margin));
                if matches!(align.as_str(), "center" | "right" | "justify") {
                    li_style.push_str(&format!("text-align:{};", align));
                }
                out.push_str(&format!(
                    "<li data-level=\"{}\" style=\"{}\">{}</li>",
                    next_li.level.min(5),
                    li_style,
                    html_runs(runs)
                ));
                i += 1;
            }
            out.push_str(&format!("</{tag}>"));
        } else {
            out.push_str(&html_block(&blocks[i], doc, warnings));
            i += 1;
        }
    }
    out
}

fn html_table_row(row: &[TableCell], is_head: bool, doc: &DocModel, warnings: &mut Vec<String>) -> String {
    let tag = if is_head { "th" } else { "td" };
    let mut out = String::from("<tr>");
    for cell in row {
        out.push_str(&format!(
            "<{tag} style=\"border:1px solid #b0b0b0;padding:4px;vertical-align:top\">"
        ));
        if cell.blocks.is_empty() {
            out.push_str("<p></p>");
        } else {
            out.push_str(&html_blocks_out(&cell.blocks, doc, warnings));
        }
        out.push_str(&format!("</{tag}>"));
    }
    out.push_str("</tr>");
    out
}

fn write_html(doc: &DocModel, warnings: &mut Vec<String>) -> String {
    let body = html_blocks_out(&doc.blocks, doc, warnings);
    format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>Document</title>\
<style>\
body{{font-family:Calibri,Arial,sans-serif;font-size:11pt;line-height:1.45;color:#1f1f1f;margin:24px auto;max-width:{}pt;padding:0 16px;background:#fff}}\
h1{{font-size:24pt}}h2{{font-size:18pt}}h3{{font-size:14pt}}\
table{{border-collapse:collapse;margin:8px 0}}\
.ndoc-list{{margin:4px 0;padding-left:28px}}\
.ndoc-img-block{{margin:8px 0}}\
.ndoc-pagebreak{{border-top:1px dashed #bbb;margin:24px 0;page-break-after:always}}\
p{{margin:8px 0}}\
</style></head><body>{}</body></html>\n",
        fmt_num(doc.page.width - doc.page.margin_left - doc.page.margin_right),
        body
    )
}

// ── HTML input ───────────────────────────────────────────────────────────

struct HtmlCtx {
    assets: HashMap<String, Asset>,
    next_img: usize,
    warnings: Vec<String>,
}

fn style_map(style: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for part in style.split(';') {
        if let Some((k, v)) = part.split_once(':') {
            map.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    map
}

fn apply_style_map(style: &mut RunStyle, map: &HashMap<String, String>) {
    for (k, v) in map {
        match k.as_str() {
            "font-family" => {
                let f = v.trim_matches(|c| c == '\'' || c == '"').trim();
                if !f.is_empty() {
                    style.font_family = Some(f.to_string());
                }
            }
            "font-size" => {
                if let Some(sz) = parse_css_size(v) {
                    style.font_size_pt = Some(sz);
                }
            }
            "color" => style.color = normalize_hex(v),
            "background-color" | "background" => {
                if let Some(h) = normalize_hex(v.split_whitespace().next().unwrap_or(v)) {
                    style.highlight = Some(h);
                }
            }
            "font-weight" => {
                let low = v.to_ascii_lowercase();
                if low == "bold" || low == "bolder" || low.parse::<u32>().map(|n| n >= 600).unwrap_or(false) {
                    style.bold = Some(true);
                } else if low == "normal" || low == "400" {
                    style.bold = Some(false);
                }
            }
            "font-style" => {
                if v.to_ascii_lowercase().contains("italic") {
                    style.italic = Some(true);
                }
            }
            "text-decoration" | "text-decoration-line" => {
                let low = v.to_ascii_lowercase();
                if low.contains("underline") {
                    style.underline = Some(true);
                }
                if low.contains("line-through") {
                    style.strike = Some(true);
                }
            }
            _ => {}
        }
    }
}

fn parse_css_size(v: &str) -> Option<f64> {
    let low = v.trim().to_ascii_lowercase();
    if let Some(n) = low.strip_suffix("pt") {
        return n.trim().parse::<f64>().ok().filter(|x| *x > 0.0);
    }
    if let Some(n) = low.strip_suffix("px") {
        return n.trim().parse::<f64>().ok().filter(|x| *x > 0.0).map(|x| x * 0.75);
    }
    None
}

fn parse_css_px(v: &str) -> Option<f64> {
    let low = v.trim().to_ascii_lowercase();
    if let Some(n) = low.strip_suffix("px") {
        return n.trim().parse::<f64>().ok().filter(|x| *x > 0.0);
    }
    if let Some(n) = low.strip_suffix("pt") {
        return n.trim().parse::<f64>().ok().filter(|x| *x > 0.0).map(|x| x * 4.0 / 3.0);
    }
    low.parse::<f64>().ok().filter(|x| *x > 0.0)
}

fn html_text_align(el: &scraper::node::Element) -> String {
    if let Some(a) = el.attr("align") {
        let low = a.to_ascii_lowercase();
        if matches!(low.as_str(), "center" | "right" | "justify") {
            return low;
        }
    }
    if let Some(st) = el.attr("style") {
        let map = style_map(st);
        if let Some(a) = map.get("text-align") {
            let low = a.to_ascii_lowercase();
            if matches!(low.as_str(), "center" | "right" | "justify") {
                return low;
            }
        }
    }
    "left".to_string()
}

fn parse_data_url(src: &str) -> Option<(String, String, String)> {
    let rest = src.strip_prefix("data:")?;
    let (meta, data) = rest.split_once(',')?;
    let raw_mime = meta.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    let mime = match raw_mime.as_str() {
        "image/png" => "image/png",
        "image/jpeg" | "image/jpg" => "image/jpeg",
        "image/gif" => "image/gif",
        _ => return None,
    };
    let ext = match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        _ => "gif",
    };
    let is_b64 = meta.to_ascii_lowercase().contains("base64");
    let bytes = if is_b64 {
        use base64::Engine as _;
        let raw = data.trim();
        if raw.len().saturating_mul(3) / 4 > super::model::MAX_IMAGE_BYTES + 4 {
            return None;
        }
        base64::engine::general_purpose::STANDARD
            .decode(raw)
            .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(raw))
            .ok()?
    } else {
        data.as_bytes().to_vec()
    };
    if bytes.is_empty()
        || bytes.len() > super::model::MAX_IMAGE_BYTES
        || !super::model::image_bytes_match_mime(mime, &bytes)
    {
        return None;
    }
    use base64::Engine as _;
    let data = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some((mime.to_string(), data, ext.to_string()))
}

fn html_img_block(el: &scraper::node::Element, ctx: &mut HtmlCtx) -> Option<Block> {
    let src = el.attr("src")?;
    let alt = el.attr("alt").unwrap_or("").to_string();
    let map = el.attr("style").map(style_map).unwrap_or_default();
    let width = map
        .get("width")
        .and_then(|v| parse_css_px(v))
        .or_else(|| el.attr("width").and_then(parse_css_px))
        .unwrap_or(320.0);
    let height = map
        .get("height")
        .and_then(|v| parse_css_px(v))
        .or_else(|| el.attr("height").and_then(parse_css_px))
        .unwrap_or(200.0);
    if let Some((mime, data, ext)) = parse_data_url(src) {
        ctx.next_img += 1;
        let id = format!("img{}", ctx.next_img);
        ctx.assets.insert(
            id.clone(),
            Asset {
                mime,
                filename: format!("image{}.{}", ctx.next_img, ext),
                data_base64: data,
                width: Some(width),
                height: Some(height),
            },
        );
        Some(Block::Image {
            id: String::new(),
            asset_id: id,
            width,
            height,
            align: "center".to_string(),
            alt,
        })
    } else {
        if src.starts_with("data:") {
            ctx.warnings
                .push(crate::t!("cmd.serve.ndoc_warn_html_invalid_image"));
        } else {
            ctx.warnings
                .push(crate::t!("cmd.serve.ndoc_warn_external_image"));
        }
        Some(Block::Paragraph {
            id: String::new(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            runs: vec![Run::plain(if alt.is_empty() { "[image]" } else { &alt })],
                    fmt: None,
})
    }
}

fn collect_inline(
    node: ego_tree::NodeRef<'_, scraper::node::Node>,
    inherited: &RunStyle,
    out: &mut Vec<Run>,
    ctx: &mut HtmlCtx,
) {
    use scraper::node::Node as DomNode;
    match node.value() {
        DomNode::Text(t) => {
            let text = t.to_string().replace('\u{a0}', " ");
            if !text.is_empty() {
                out.push(Run {
                    text,
                    style: inherited.clone(),
                });
            }
        }
        DomNode::Element(el) => {
            let name = el.name().to_ascii_lowercase();
            if matches!(name.as_str(), "script" | "style" | "head" | "noscript") {
                return;
            }
            if name == "br" {
                out.push(Run {
                    text: "\n".to_string(),
                    style: inherited.clone(),
                });
                return;
            }
            if name == "img" {
                if let Some(Block::Image { asset_id, width, height, .. }) = html_img_block(el, ctx) {
                    // Inline images are rare; make a placeholder alt run so
                    // the block writer can keep them via a paragraph note.
                    out.push(Run {
                        text: format!("[image:{}|{}x{}]", asset_id, fmt_num(width), fmt_num(height)),
                        style: inherited.clone(),
                    });
                }
                return;
            }
            let mut style = inherited.clone();
            match name.as_str() {
                "b" | "strong" => style.bold = Some(true),
                "i" | "em" => style.italic = Some(true),
                "u" | "ins" => style.underline = Some(true),
                "s" | "strike" | "del" => style.strike = Some(true),
                "mark" => style.highlight = Some("#ffff00".to_string()),
                "code" => style.font_family = Some("Consolas".to_string()),
                "a" => {
                    if let Some(href) = el.attr("href") {
                        style.link = Some(href.to_string());
                    }
                }
                "font" => {
                    if let Some(face) = el.attr("face") {
                        if !face.trim().is_empty() {
                            style.font_family = Some(face.trim().to_string());
                        }
                    }
                    if let Some(color) = el.attr("color") {
                        style.color = normalize_hex(color).or(style.color);
                    }
                }
                _ => {}
            }
            if let Some(st) = el.attr("style") {
                let map = style_map(st);
                apply_style_map(&mut style, &map);
            }
            for child in node.children() {
                collect_inline(child, &style, out, ctx);
            }
        }
        _ => {
            for child in node.children() {
                collect_inline(child, inherited, out, ctx);
            }
        }
    }
}

fn inline_runs(
    node: ego_tree::NodeRef<'_, scraper::node::Node>,
    ctx: &mut HtmlCtx,
) -> Vec<Run> {
    let mut runs = Vec::new();
    let base = RunStyle::default();
    for child in node.children() {
        collect_inline(child, &base, &mut runs, ctx);
    }
    compact_runs(runs)
}

fn paragraph_from_elem(
    node: ego_tree::NodeRef<'_, scraper::node::Node>,
    el: &scraper::node::Element,
    ctx: &mut HtmlCtx,
) -> Paragraph {
    let name = el.name().to_ascii_lowercase();
    let classes: Vec<&str> = el.classes().collect();
    let style = match name.as_str() {
        "h1" => {
            if classes.contains(&"doc-title") {
                "title"
            } else {
                "h1"
            }
        }
        "h2" => "h2",
        "h3" | "h4" | "h5" | "h6" => "h3",
        _ => {
            if classes.contains(&"toc-line") {
                "toc"
            } else {
                "normal"
            }
        }
    };
    Paragraph {
        id: String::new(),
        style: style.to_string(),
        align: html_text_align(el),
        list: None,
        indent_left: None,
        runs: inline_runs(node, ctx),
            fmt: None,
}
}

fn html_blocks(
    node: ego_tree::NodeRef<'_, scraper::node::Node>,
    ctx: &mut HtmlCtx,
    list_depth: u8,
) -> Vec<Block> {
    use scraper::node::Node as DomNode;
    let mut out = Vec::new();
    let mut loose_runs: Vec<Run> = Vec::new();
    let flush_loose = |out: &mut Vec<Block>, runs: &mut Vec<Run>| {
        let merged = compact_runs(std::mem::take(runs));
        if !merged.is_empty() && !merged.iter().all(|r| r.text.trim().is_empty()) {
            out.push(Block::Paragraph {
                id: String::new(),
                style: "normal".to_string(),
                align: "left".to_string(),
                list: None,
                indent_left: None,
                runs: merged,
                            fmt: None,
});
        }
    };
    for child in node.children() {
        match child.value() {
            DomNode::Text(t) => {
                let text = t.to_string().replace('\u{a0}', " ");
                if !text.trim().is_empty() {
                    loose_runs.push(Run::plain(text));
                }
            }
            DomNode::Element(el) => {
                let name = el.name().to_ascii_lowercase();
                match name.as_str() {
                    "head" | "script" | "style" | "meta" | "title" | "link" | "noscript" => {}
                    "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        flush_loose(&mut out, &mut loose_runs);
                        let has_img = child
                            .children()
                            .any(|c| matches!(c.value(), DomNode::Element(e) if e.name().eq_ignore_ascii_case("img")));
                        if has_img && name == "p" {
                            // Keep simple: collect inline runs (image placeholders handled as text)
                            let p = paragraph_from_elem(child, el, ctx);
                            if !p.runs.is_empty() {
                                out.push(Block::Paragraph {
                                    id: p.id,
                                    style: p.style,
                                    align: p.align,
                                    list: None,
                                    indent_left: None,
                                    runs: p.runs,
                                                                    fmt: None,
});
                            }
                        } else {
                            let p = paragraph_from_elem(child, el, ctx);
                            out.push(Block::Paragraph {
                                id: p.id,
                                style: p.style,
                                align: p.align,
                                list: None,
                                indent_left: None,
                                runs: p.runs,
                                                            fmt: None,
});
                        }
                    }
                    "div" => {
                        flush_loose(&mut out, &mut loose_runs);
                        let classes: Vec<&str> = el.classes().collect();
                        if classes.contains(&"ndoc-img-block") {
                            let img_child = child.children().find(|c| {
                                matches!(c.value(), DomNode::Element(e) if e.name().eq_ignore_ascii_case("img"))
                            });
                            if let Some(DomNode::Element(e)) = img_child.map(|c| c.value().clone()) {
                                if let Some(mut b) = html_img_block(&e, ctx) {
                                    if let Block::Image { align, .. } = &mut b {
                                        let low = html_text_align(el);
                                        if low != "left" {
                                            *align = low;
                                        }
                                    }
                                    out.push(b);
                                }
                            }
                        } else if classes.contains(&"ndoc-pagebreak") {
                            out.push(Block::Pagebreak { id: String::new() });
                        } else {
                            let inner = html_blocks(child, ctx, list_depth);
                            if inner.len() == 1 && matches!(inner[0], Block::Paragraph { .. }) {
                                out.extend(inner);
                            } else if !inner.is_empty() {
                                out.extend(inner);
                            } else {
                                let p = paragraph_from_elem(child, el, ctx);
                                out.push(Block::Paragraph {
                                    id: p.id,
                                    style: p.style,
                                    align: p.align,
                                    list: None,
                                    indent_left: None,
                                    runs: p.runs,
                                                                    fmt: None,
});
                            }
                        }
                    }
                    "ul" | "ol" => {
                        flush_loose(&mut out, &mut loose_runs);
                        let kind = if name == "ol" { "number" } else { "bullet" };
                        html_list(child, kind, list_depth, ctx, &mut out);
                    }
                    "table" => {
                        flush_loose(&mut out, &mut loose_runs);
                        if let Some(t) = html_table(child, ctx) {
                            out.push(t);
                        }
                    }
                    "img" => {
                        flush_loose(&mut out, &mut loose_runs);
                        if let Some(b) = html_img_block(el, ctx) {
                            out.push(b);
                        }
                    }
                    "br" => {
                        if !loose_runs.is_empty() {
                            loose_runs.push(Run::plain("\n"));
                        }
                    }
                    _ => {
                        // inline or unknown wrapper: recurse
                        let inner = html_blocks(child, ctx, list_depth);
                        if !inner.is_empty() {
                            flush_loose(&mut out, &mut loose_runs);
                            out.extend(inner);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    flush_loose(&mut out, &mut loose_runs);
    out
}

fn html_list(
    node: ego_tree::NodeRef<'_, scraper::node::Node>,
    kind: &str,
    depth: u8,
    ctx: &mut HtmlCtx,
    out: &mut Vec<Block>,
) {
    use scraper::node::Node as DomNode;
    for child in node.children() {
        let DomNode::Element(el) = child.value() else { continue };
        let name = el.name().to_ascii_lowercase();
        if name == "li" {
            let level = el
                .attr("data-level")
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(depth)
                .min(5);
            let mut runs = Vec::new();
            let base = RunStyle::default();
            for inline_child in child.children() {
                match inline_child.value() {
                    DomNode::Element(e) if matches!(e.name().to_ascii_lowercase().as_str(), "ul" | "ol") => {}
                    _ => collect_inline(inline_child, &base, &mut runs, ctx),
                }
            }
            let runs = compact_runs(runs);
            let align = html_text_align(el);
            out.push(Block::Paragraph {
                id: String::new(),
                style: "normal".to_string(),
                align,
                list: Some(ListInfo {
                    kind: kind.to_string(),
                    level,
                    start: None, ..Default::default() }),
                indent_left: None,
                runs,
                            fmt: None,
});
            // Nested lists inside li
            for nested in child.children() {
                if let DomNode::Element(ne) = nested.value() {
                    let nname = ne.name().to_ascii_lowercase();
                    if nname == "ul" || nname == "ol" {
                        let nkind = if nname == "ol" { "number" } else { "bullet" };
                        html_list(nested, nkind, level.saturating_add(1), ctx, out);
                    }
                }
            }
        } else if name == "ul" || name == "ol" {
            let nkind = if name == "ol" { "number" } else { "bullet" };
            html_list(child, nkind, depth.saturating_add(1), ctx, out);
        }
    }
}

fn html_table(node: ego_tree::NodeRef<'_, scraper::node::Node>, ctx: &mut HtmlCtx) -> Option<Block> {
    use scraper::node::Node as DomNode;
    let mut widths: Vec<f64> = Vec::new();
    let mut rows: Vec<Vec<TableCell>> = Vec::new();
    let mut header = false;

    fn collect_rows(
        node: ego_tree::NodeRef<'_, scraper::node::Node>,
        in_thead: bool,
        ctx: &mut HtmlCtx,
        rows: &mut Vec<Vec<TableCell>>,
        header: &mut bool,
    ) {
        for child in node.children() {
            let DomNode::Element(el) = child.value() else { continue };
            let name = el.name().to_ascii_lowercase();
            if name == "tr" {
                let mut cells = Vec::new();
                let mut has_th = false;
                for cell in child.children() {
                    let DomNode::Element(ce) = cell.value() else { continue };
                    let cname = ce.name().to_ascii_lowercase();
                    if cname != "td" && cname != "th" {
                        continue;
                    }
                    if cname == "th" {
                        has_th = true;
                    }
                    let mut blocks = html_blocks(cell, ctx, 0);
                    if blocks.is_empty() {
                        blocks.push(Block::empty_paragraph());
                    }
                    cells.push(TableCell {
                        blocks,
                        align: Some(html_text_align(ce)),
                                            fmt: None,
});
                }
                if in_thead && !*header {
                    *header = true;
                }
                if has_th && rows.is_empty() {
                    *header = true;
                }
                if !cells.is_empty() {
                    rows.push(cells);
                }
            } else if name == "thead" || name == "tbody" || name == "tfoot" {
                collect_rows(child, in_thead || name == "thead", ctx, rows, header);
            } else if name == "colgroup" || name == "col" {
                // handled below
            } else {
                collect_rows(child, in_thead, ctx, rows, header);
            }
        }
    }
    // colgroup widths
    for child in node.children() {
        if let DomNode::Element(el) = child.value() {
            let name = el.name().to_ascii_lowercase();
            if name == "colgroup" || name == "col" {
                let cols: Vec<_> = if name == "col" {
                    vec![child]
                } else {
                    child
                        .children()
                        .filter(|c| matches!(c.value(), DomNode::Element(e) if e.name().eq_ignore_ascii_case("col")))
                        .collect()
                };
                for col in cols {
                    if let DomNode::Element(ce) = col.value() {
                        let mut w = 1.0;
                        if let Some(style) = ce.attr("style") {
                            let map = style_map(style);
                            if let Some(v) = map.get("width").and_then(|x| x.trim().strip_suffix('%')) {
                                if let Ok(n) = v.trim().parse::<f64>() {
                                    if n > 0.0 {
                                        w = n;
                                    }
                                }
                            }
                        }
                        widths.push(w);
                    }
                }
            }
        }
    }
    collect_rows(node, false, ctx, &mut rows, &mut header);
    if rows.is_empty() {
        return None;
    }
    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if widths.len() < cols {
        widths = vec![1.0; cols];
    }
    widths.truncate(cols);
    Some(Block::Table {
        id: String::new(),
        header,
        widths,
        rows,
            fmt: None,
})
}

fn find_html_body<'a>(
    node: ego_tree::NodeRef<'a, scraper::node::Node>,
) -> Option<ego_tree::NodeRef<'a, scraper::node::Node>> {
    use scraper::node::Node as DomNode;
    if let DomNode::Element(el) = node.value() {
        if el.name().eq_ignore_ascii_case("body") {
            return Some(node);
        }
    }
    for child in node.children() {
        if let Some(found) = find_html_body(child) {
            return Some(found);
        }
    }
    None
}

fn parse_html(input: &str, warnings: &mut Vec<String>) -> DocModel {
    use scraper::Html;
    let doc = Html::parse_document(input);
    let root = doc.tree.root();
    let mut ctx = HtmlCtx {
        assets: HashMap::new(),
        next_img: 0,
        warnings: Vec::new(),
    };
    let blocks = if let Some(node) = find_html_body(root) {
        html_blocks(node, &mut ctx, 0)
    } else {
        html_blocks(root, &mut ctx, 0)
    };
    warnings.append(&mut ctx.warnings);
    DocModel {
        version: 1,
        format: "html".to_string(),
        page: Default::default(),
        blocks,
        assets: ctx.assets,
            sections: None,
}
}

// ── Markdown output ──────────────────────────────────────────────────────

fn md_inline(runs: &[Run], warnings: &mut Vec<String>) -> String {
    let mut out = String::new();
    let mut warned_font = false;
    let mut warned_size = false;
    let mut warned_color = false;
    let mut warned_align_style = false;
    for run in runs {
        let st = &run.style;
        if st.font_family.is_some() && !warned_font {
            warnings.push(crate::t!("cmd.serve.ndoc_warn_md_font_family"));
            warned_font = true;
        }
        if st.font_size_pt.is_some() && !warned_size {
            warnings.push(crate::t!("cmd.serve.ndoc_warn_md_font_size"));
            warned_size = true;
        }
        if (st.color.is_some() || st.highlight.is_some()) && !warned_color {
            warnings.push(crate::t!("cmd.serve.ndoc_warn_md_color"));
            warned_color = true;
        }
        if (st.underline == Some(true) || st.strike == Some(true)) && !warned_align_style {
            warnings.push(crate::t!("cmd.serve.ndoc_warn_md_underline"));
            warned_align_style = true;
        }
        let mut text = run.text.replace('|', "\\|").replace('\n', " ");
        if st.strike == Some(true) && !text.trim().is_empty() {
            text = format!("~~{}~~", text);
        }
        if st.italic == Some(true) && !text.trim().is_empty() {
            text = format!("*{}*", text);
        }
        if st.bold == Some(true) && !text.trim().is_empty() {
            text = format!("**{}**", text);
        }
        if let Some(url) = &st.link {
            if !url.is_empty() {
                text = format!("[{}]({})", text, url);
            }
        }
        out.push_str(&text);
    }
    out
}

fn md_cell_text(cell: &TableCell, warnings: &mut Vec<String>) -> String {
    let mut parts = Vec::new();
    for b in &cell.blocks {
        if let Some(p) = b.as_paragraph() {
            parts.push(md_inline(&p.runs, warnings));
        }
    }
    parts.join(" ").replace('\n', " ").replace('|', "\\|")
}

fn write_markdown(doc: &DocModel, warnings: &mut Vec<String>) -> String {
    let mut out = String::new();
    let mut images_dropped = false;
    let mut align_warned = false;
    for block in &doc.blocks {
        match block {
            Block::Paragraph {
                id: _,
                style,
                align,
                list,
                indent_left: _,
                fmt: _,
                runs,
            } => {
                if align != "left" && !align_warned {
                    warnings.push(crate::t!("cmd.serve.ndoc_warn_md_align"));
                    align_warned = true;
                }
                let text = md_inline(runs, warnings);
                if let Some(li) = list {
                    let level = li.level.min(5) as usize;
                    let indent = "  ".repeat(level);
                    let marker = if li.kind == "number" { "1." } else { "-" };
                    out.push_str(&format!("{}{} {}\n", indent, marker, text));
                } else {
                    match style.as_str() {
                        "title" | "h1" => out.push_str(&format!("# {}\n", text)),
                        "h2" => out.push_str(&format!("## {}\n", text)),
                        "h3" => out.push_str(&format!("### {}\n", text)),
                        _ => out.push_str(&format!("{}\n", text)),
                    }
                    out.push('\n');
                }
            }
            Block::Table { rows, .. } => {
                if rows.is_empty() {
                    continue;
                }
                let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
                if cols == 0 {
                    continue;
                }
                let mut all_rows: Vec<Vec<String>> = rows
                    .iter()
                    .map(|row| {
                        (0..cols)
                            .map(|ci| {
                                row.get(ci)
                                    .map(|c| md_cell_text(c, warnings))
                                    .unwrap_or_default()
                            })
                            .collect()
                    })
                    .collect();
                if all_rows.is_empty() {
                    continue;
                }
                let header = all_rows.remove(0);
                out.push_str(&format!("| {} |\n", header.join(" | ")));
                out.push_str(&format!(
                    "| {} |\n",
                    (0..cols).map(|_| "---").collect::<Vec<_>>().join(" | ")
                ));
                for row in all_rows {
                    out.push_str(&format!("| {} |\n", row.join(" | ")));
                }
                out.push('\n');
            }
            Block::Image { alt, .. } => {
                if !images_dropped {
                    warnings.push(crate::t!("cmd.serve.ndoc_warn_md_images"));
                    images_dropped = true;
                }
                if !alt.trim().is_empty() {
                    out.push_str(&format!("_[Image: {}]_\n\n", alt.replace('\n', " ")));
                }
            }
            Block::Pagebreak { .. } => out.push_str("\n---\n\n"),
        }
    }
    out
}

// ── Markdown input ───────────────────────────────────────────────────────

fn md_inline_runs(text: &str) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut style = RunStyle::default();
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let flush = |buf: &mut String, style: &RunStyle, runs: &mut Vec<Run>| {
        if !buf.is_empty() {
            runs.push(Run {
                text: std::mem::take(buf),
                style: style.clone(),
            });
        }
    };
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            buf.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            flush(&mut buf, &style, &mut runs);
            style.bold = if style.bold == Some(true) { None } else { Some(true) };
            i += 2;
            continue;
        }
        if c == '_' && i + 1 < chars.len() && chars[i + 1] == '_' {
            flush(&mut buf, &style, &mut runs);
            style.bold = if style.bold == Some(true) { None } else { Some(true) };
            i += 2;
            continue;
        }
        if c == '~' && i + 1 < chars.len() && chars[i + 1] == '~' {
            flush(&mut buf, &style, &mut runs);
            style.strike = if style.strike == Some(true) { None } else { Some(true) };
            i += 2;
            continue;
        }
        if c == '`' {
            let end = chars.iter().skip(i + 1).position(|&x| x == '`').map(|p| i + 1 + p);
            if let Some(end) = end {
                flush(&mut buf, &style, &mut runs);
                let mut code_style = style.clone();
                code_style.font_family = Some("Consolas".to_string());
                let code: String = chars[i + 1..end].iter().collect();
                runs.push(Run { text: code, style: code_style });
                i = end + 1;
                continue;
            }
        }
        if c == '*' || c == '_' {
            flush(&mut buf, &style, &mut runs);
            style.italic = if style.italic == Some(true) { None } else { Some(true) };
            i += 1;
            continue;
        }
        if c == '[' {
            if let Some(close) = chars.iter().skip(i + 1).position(|&x| x == ']').map(|p| i + 1 + p) {
                if close + 1 < chars.len() && chars[close + 1] == '(' {
                    if let Some(end) = chars.iter().skip(close + 2).position(|&x| x == ')').map(|p| close + 2 + p) {
                        flush(&mut buf, &style, &mut runs);
                        let label: String = chars[i + 1..close].iter().collect();
                        let url: String = chars[close + 2..end].iter().collect();
                        let mut link_style = style.clone();
                        link_style.link = Some(url);
                        runs.push(Run { text: label, style: link_style });
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        buf.push(c);
        i += 1;
    }
    flush(&mut buf, &style, &mut runs);
    compact_runs(runs)
}

fn split_md_row_runs(line: &str) -> Vec<Vec<Run>> {
    let t = line.trim().trim_matches('|');
    t.split('|').map(|c| md_inline_runs(c.trim())).collect()
}

fn md_runs_to_text(runs: &[Run]) -> String {
    runs.iter().map(|r| r.text.as_str()).collect()
}

fn is_md_table_sep(line: &str) -> bool {
    let t = line.trim();
    if !t.contains('-') || !t.contains('|') {
        return false;
    }
    t.chars()
        .all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

fn parse_md_list_line(line: &str) -> Option<(ListInfo, String)> {
    let mut indent = 0usize;
    let mut idx = 0usize;
    let bytes = line.as_bytes();
    while idx < bytes.len() {
        if bytes[idx] == b' ' {
            indent += 1;
            idx += 1;
        } else if bytes[idx] == b'\t' {
            indent += 4;
            idx += 1;
        } else {
            break;
        }
    }
    let rest = &line[idx..];
    let level = (indent / 2).min(5) as u8;
    for marker in ["- ", "* ", "+ "] {
        if let Some(text) = rest.strip_prefix(marker) {
            return Some((
                ListInfo {
                    kind: "bullet".to_string(),
                    level,
                    start: None, ..Default::default() },
                text.to_string(),
            ));
        }
    }
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if !digits.is_empty() {
        let after = &rest[digits.len()..];
        if let Some(text) = after.strip_prefix(". ").or_else(|| after.strip_prefix(") ")) {
            return Some((
                ListInfo {
                    kind: "number".to_string(),
                    level,
                    start: digits.parse::<u32>().ok(), ..Default::default() },
                text.to_string(),
            ));
        }
    }
    None
}

fn is_md_block_start(line: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with('#') || t.starts_with("```") || t.starts_with('!') {
        return t.starts_with("# ") || t.starts_with("## ") || t.starts_with("### ") || t.starts_with("```") || t.starts_with("![");
    }
    if parse_md_list_line(line).is_some() {
        return true;
    }
    false
}

fn create_md_image(alt: &str, src: &str, ctx: &mut MdCtx) -> Option<Block> {
    if let Some((mime, data, ext)) = parse_data_url(src) {
        ctx.next_img += 1;
        let id = format!("img{}", ctx.next_img);
        ctx.assets.insert(
            id.clone(),
            Asset {
                mime,
                filename: format!("image{}.{}", ctx.next_img, ext),
                data_base64: data,
                width: Some(320.0),
                height: Some(200.0),
            },
        );
        Some(Block::Image {
            id: String::new(),
            asset_id: id,
            width: 320.0,
            height: 200.0,
            align: "center".to_string(),
            alt: alt.to_string(),
        })
    } else {
        ctx.warnings
            .push(crate::t!("cmd.serve.ndoc_warn_md_external_image"));
        None
    }
}

struct MdCtx {
    assets: HashMap<String, Asset>,
    next_img: usize,
    warnings: Vec<String>,
}

fn parse_markdown(input: &str, warnings: &mut Vec<String>) -> DocModel {
    let text = input.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut blocks: Vec<Block> = Vec::new();
    let mut ctx = MdCtx {
        assets: HashMap::new(),
        next_img: 0,
        warnings: Vec::new(),
    };
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        let trim = line.trim();
        if trim.is_empty() {
            i += 1;
            continue;
        }
        if trim.starts_with("```") {
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            let mut runs = Vec::new();
            for (ci, c) in code_lines.iter().enumerate() {
                if ci > 0 {
                    runs.push(Run::plain("\n"));
                }
                runs.push(Run {
                    text: c.to_string(),
                    style: RunStyle {
                        font_family: Some("Consolas".to_string()),
                        ..Default::default()
                    },
                });
            }
            blocks.push(Block::Paragraph {
                id: String::new(),
                style: "normal".to_string(),
                align: "left".to_string(),
                list: None,
                indent_left: None,
                runs: compact_runs(runs),
                            fmt: None,
});
            continue;
        }
        if let Some(rest) = trim.strip_prefix("### ") {
            blocks.push(md_heading(3, rest));
            i += 1;
            continue;
        }
        if let Some(rest) = trim.strip_prefix("## ") {
            blocks.push(md_heading(2, rest));
            i += 1;
            continue;
        }
        if let Some(rest) = trim.strip_prefix("# ") {
            blocks.push(md_heading(1, rest));
            i += 1;
            continue;
        }
        // Image line
        if trim.starts_with("![") && trim.ends_with(')') {
            if let Some(mid) = trim.find("](") {
                let alt = &trim[2..mid];
                let src = &trim[mid + 2..trim.len() - 1];
                if let Some(img) = create_md_image(alt, src, &mut ctx) {
                    blocks.push(img);
                } else if !alt.trim().is_empty() {
                    blocks.push(Block::paragraph(vec![Run::plain(alt)]));
                }
                i += 1;
                continue;
            }
        }
        // Table
        if trim.contains('|') && i + 1 < lines.len() && is_md_table_sep(lines[i + 1]) {
            let mut table_lines = vec![line];
            let mut j = i + 2;
            while j < lines.len() && !lines[j].trim().is_empty() && lines[j].contains('|') {
                table_lines.push(lines[j]);
                j += 1;
            }
            let header_runs = split_md_row_runs(table_lines[0]);
            let cols = header_runs.len();
            let mut rows: Vec<Vec<TableCell>> = Vec::new();
            let mut header_cells = Vec::new();
            for runs in header_runs {
                header_cells.push(TableCell {
                    blocks: vec![Block::paragraph(runs)],
                    align: None,
                                    fmt: None,
});
            }
            rows.push(header_cells);
            for tl in table_lines.iter().skip(1) {
                let mut cells = Vec::new();
                let cell_runs = split_md_row_runs(tl);
                for ci in 0..cols {
                    let runs = cell_runs.get(ci).cloned().unwrap_or_default();
                    let blocks = if runs.is_empty() || md_runs_to_text(&runs).trim().is_empty() {
                        vec![Block::empty_paragraph()]
                    } else {
                        vec![Block::paragraph(runs)]
                    };
                    cells.push(TableCell {
                        blocks,
                        align: None,
                                            fmt: None,
});
                }
                rows.push(cells);
            }
            blocks.push(Block::Table {
                id: String::new(),
                header: true,
                widths: vec![1.0; cols],
                rows,
                            fmt: None,
});
            i = j;
            continue;
        }
        if let Some((li, rest)) = parse_md_list_line(line) {
            blocks.push(Block::Paragraph {
                id: String::new(),
                style: "normal".to_string(),
                align: "left".to_string(),
                list: Some(li),
                indent_left: None,
                runs: md_inline_runs(&rest),
                            fmt: None,
});
            i += 1;
            continue;
        }
        // Paragraph: gather until blank or next block start
        let mut para_lines = vec![trim.to_string()];
        let mut j = i + 1;
        while j < lines.len() {
            let next = lines[j];
            if next.trim().is_empty() || is_md_block_start(next) {
                break;
            }
            if next.contains('|') && j + 1 < lines.len() && is_md_table_sep(lines[j + 1]) {
                break;
            }
            para_lines.push(next.trim().to_string());
            j += 1;
        }
        let joined = para_lines.join(" ");
        blocks.push(Block::Paragraph {
            id: String::new(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            runs: md_inline_runs(&joined),
                    fmt: None,
});
        i = j;
    }
    warnings.append(&mut ctx.warnings);
    DocModel {
        version: 1,
        format: "md".to_string(),
        page: Default::default(),
        blocks,
        assets: ctx.assets,
            sections: None,
}
}

fn md_heading(level: u8, text: &str) -> Block {
    Block::Paragraph {
        id: String::new(),
        style: format!("h{}", level.clamp(1, 3)),
        align: "left".to_string(),
        list: None,
        indent_left: None,
        runs: md_inline_runs(text),
            fmt: None,
}
}

// ── TXT ──────────────────────────────────────────────────────────────────

fn parse_txt(input: &str) -> DocModel {
    let text = input.trim_end_matches('\n').trim_end_matches('\r');
    let mut blocks = Vec::new();
    if text.is_empty() {
        blocks.push(Block::empty_paragraph());
    } else {
        for line in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
            blocks.push(Block::paragraph(if line.is_empty() {
                Vec::new()
            } else {
                vec![Run::plain(line)]
            }));
        }
    }
    DocModel {
        version: 1,
        format: "txt".to_string(),
        page: Default::default(),
        blocks,
        assets: HashMap::new(),
            sections: None,
}
}

fn write_txt(doc: &DocModel, warnings: &mut Vec<String>) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut rich = false;
    let mut list = false;
    let mut table = false;
    let mut image = false;
    for block in &doc.blocks {
        match block {
            Block::Paragraph {
                style,
                list: li,
                runs,
                align,
                ..
            } => {
                if *style != "normal" || *align != "left" {
                    rich = true;
                }
                if li.is_some() {
                    list = true;
                }
                for r in runs {
                    if !r.style.is_empty() {
                        rich = true;
                    }
                }
                let text: String = runs.iter().map(|r| r.text.as_str()).collect();
                if let Some(li) = li {
                    let indent = "  ".repeat(li.level.min(5) as usize);
                    let marker = if li.kind == "number" { "1." } else { "-" };
                    lines.push(format!("{}{} {}", indent, marker, text.replace('\n', " ")));
                } else {
                    for sub in text.split('\n') {
                        lines.push(sub.to_string());
                    }
                }
            }
            Block::Table { rows, .. } => {
                table = true;
                for row in rows {
                    let cells: Vec<String> = row
                        .iter()
                        .map(|c| {
                            c.blocks
                                .iter()
                                .filter_map(|b| b.as_paragraph().map(|p| p.text()))
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                        .collect();
                    lines.push(cells.join("\t"));
                }
            }
            Block::Image { alt, .. } => {
                image = true;
                lines.push(format!("[Image: {}]", alt));
            }
            Block::Pagebreak { .. } => lines.push(String::new()),
        }
    }
    if rich || list || table || image {
        warnings.push(crate::t!("cmd.serve.ndoc_warn_txt_plain"));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::model::validate_and_normalize_assets;
    use base64::Engine as _;

    #[test]
    fn html_roundtrips_rich_blocks() {
        let mut doc = new_document("html");
        doc.assets.insert(
            "img1".to_string(),
            Asset {
                mime: "image/png".to_string(),
                filename: "x.png".to_string(),
                data_base64: "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2n1cAAAAASUVORK5CYII=".to_string(),
                width: Some(10.0),
                height: Some(10.0),
            },
        );
        doc.blocks = vec![
            Block::Paragraph {
                id: String::new(),
                style: "h1".to_string(),
                align: "center".to_string(),
                list: None,
                indent_left: None,
                runs: vec![Run {
                    text: "Title".to_string(),
                    style: RunStyle {
                        font_family: Some("Georgia".to_string()),
                        font_size_pt: Some(20.0),
                        bold: Some(true),
                        italic: Some(true),
                        underline: Some(true),
                        color: Some("#ff0000".to_string()),
                        highlight: Some("#ffff00".to_string()),
                        ..Default::default()
                    },
                }],
                            fmt: None,
},
            Block::Paragraph {
                id: String::new(),
                style: "normal".to_string(),
                align: "left".to_string(),
                list: Some(ListInfo { kind: "bullet".to_string(), level: 1, start: None, ..Default::default() }),
                indent_left: None,
                runs: vec![Run::plain("Item")],
                            fmt: None,
},
            Block::Table {
                id: String::new(),
                header: true,
                widths: vec![1.0, 1.0],
                rows: vec![
                    vec![
                        TableCell { blocks: vec![Block::paragraph(vec![Run::plain("A")])], align: None, fmt: None },
                        TableCell { blocks: vec![Block::paragraph(vec![Run::plain("B")])], align: None, fmt: None },
                    ],
                    vec![
                        TableCell { blocks: vec![Block::paragraph(vec![Run::plain("1")])], align: None, fmt: None },
                        TableCell { blocks: vec![Block::paragraph(vec![Run::plain("2")])], align: None, fmt: None },
                    ],
                ],
                            fmt: None,
},
            Block::Image {
                id: String::new(),
                asset_id: "img1".to_string(),
                width: 10.0,
                height: 10.0,
                align: "center".to_string(),
                alt: "pic".to_string(),
            },
        ];
        let mut warnings = Vec::new();
        let html = write_html(&doc, &mut warnings);
        let mut read_warnings = Vec::new();
        let loaded = parse_html(&html, &mut read_warnings);
        let mut loaded = loaded;
        normalize_model(&mut loaded, "html");
        assert!(warnings.is_empty(), "warnings {:?}", warnings);
        assert!(read_warnings.is_empty(), "read warnings {:?}", read_warnings);
        assert_eq!(loaded.blocks.len(), 4);
        let p = loaded.blocks[0].as_paragraph().unwrap();
        assert_eq!(p.style, "h1");
        assert_eq!(p.align, "center");
        assert_eq!(p.runs[0].style.font_size_pt, Some(20.0));
        assert_eq!(p.runs[0].style.color.as_deref(), Some("#ff0000"));
        assert!(loaded.blocks[1].as_paragraph().unwrap().list.is_some());
        assert!(matches!(loaded.blocks[2], Block::Table { .. }));
        assert!(matches!(loaded.blocks[3], Block::Image { .. }));
        assert!(loaded.assets.contains_key("img1"));
    }

    #[test]
    fn markdown_roundtrips_basic_structure() {
        let md = "# Heading\n\nHello **bold** and *italic*.\n\n- one\n  - two\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n";
        let mut warnings = Vec::new();
        let doc = parse_markdown(md, &mut warnings);
        assert!(warnings.is_empty(), "warnings {:?}", warnings);
        assert_eq!(doc.blocks.len(), 5);
        assert_eq!(doc.blocks[0].as_paragraph().unwrap().style, "h1");
        let list1 = doc.blocks[2].as_paragraph().unwrap();
        assert_eq!(list1.list.as_ref().unwrap().level, 0);
        let list2 = doc.blocks[3].as_paragraph().unwrap();
        assert_eq!(list2.list.as_ref().unwrap().level, 1);
        assert!(matches!(doc.blocks[4], Block::Table { .. }));
        let mut out_warnings = Vec::new();
        let out = write_markdown(&doc, &mut out_warnings);
        assert!(out.contains("# Heading"));
        assert!(out.contains("**bold**"));
        assert!(out.contains("| A | B |"));
    }

    #[test]
    fn txt_roundtrip_plain() {
        let mut warnings = Vec::new();
        let doc = parse_txt("one\ntwo\n\nthree\n");
        let out = write_txt(&doc, &mut warnings);
        assert_eq!(out, "one\ntwo\n\nthree\n");
        assert!(warnings.is_empty());
    }

    #[test]
    fn html_images_allow_only_safe_embedded_png_jpeg_gif() {
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2n1cAAAAASUVORK5CYII=";
        let svg = "PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciPjxzY3JpcHQ+YWxlcnQoMSk8L3NjcmlwdD48L3N2Zz4=";
        let html = format!(
            "<html><body><p>Before</p>\
             <img src=\"data:image/png;base64,{png}\" width=\"40\" height=\"20\" alt=\"ok\">\
             <img src=\"data:image/svg+xml;base64,{svg}\" alt=\"evil\">\
             <img src=\"https://example.com/x.png\" alt=\"remote\">\
             <img src=\"data:image/png;base64,{}\" alt=\"fake\">\
             </body></html>",
            base64::engine::general_purpose::STANDARD.encode(b"<svg onload=alert(1)>")
        );
        let mut warnings = Vec::new();
        let mut doc = parse_html(&html, &mut warnings);
        normalize_model(&mut doc, "html");
        assert_eq!(warnings.len(), 3, "warnings: {:?}", warnings);
        assert!(warnings.iter().any(|w| w.contains("External image")));
        assert!(warnings.iter().any(|w| w.contains("PNG/JPEG/GIF")));
        assert_eq!(doc.assets.len(), 1);
        assert_eq!(doc.assets["img1"].mime, "image/png");
        assert!(matches!(doc.blocks[1], Block::Image { .. }));
        assert!(validate_and_normalize_assets(&mut doc).is_ok());
    }

    #[test]
    fn markdown_and_txt_warn_about_dropped_formatting() {
        let mut doc = DocModel { format: "docx".to_string(), ..Default::default() };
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
                        font_family: Some("Georgia".to_string()),
                        font_size_pt: Some(20.0),
                        bold: Some(true),
                        underline: Some(true),
                        color: Some("#ff0000".to_string()),
                        ..Default::default()
                    },
                }],
                            fmt: None,
},
            Block::Image {
                id: "i1".to_string(),
                asset_id: "missing".to_string(),
                width: 10.0,
                height: 10.0,
                align: "center".to_string(),
                alt: "pic".to_string(),
            },
        ];
        let mut md_warnings = Vec::new();
        let md = write_markdown(&doc, &mut md_warnings);
        assert!(md.starts_with("# ") && md.contains("Hello"), "{md:?}");
        assert!(md_warnings.iter().any(|w| w.contains("alignment")), "{:?}", md_warnings);
        assert!(md_warnings.iter().any(|w| w.contains("font")), "{:?}", md_warnings);
        assert!(md_warnings.iter().any(|w| w.contains("images")), "{:?}", md_warnings);

        let mut txt_warnings = Vec::new();
        let txt = write_txt(&doc, &mut txt_warnings);
        assert!(txt.contains("Hello"));
        assert!(txt_warnings.iter().any(|w| w.contains("plain text")), "{:?}", txt_warnings);
    }

    #[test]
    fn html_write_escapes_text_and_links() {
        let mut doc = DocModel { format: "html".to_string(), ..Default::default() };
        doc.blocks = vec![Block::Paragraph {
            id: "p1".to_string(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            runs: vec![Run {
                text: "<script>alert(\"x\")</script> & \"q\"".to_string(),
                style: RunStyle {
                    bold: Some(true),
                    link: Some("https://example.com/?a=1&b=2".to_string()),
                    ..Default::default()
                },
            }],
                    fmt: None,
}];
        let mut warnings = Vec::new();
        let html = write_html(&doc, &mut warnings);
        assert!(!html.contains("<script>alert"));
        assert!(html.contains("&lt;script&gt;alert"));
        assert!(html.contains("href=\"https://example.com/?a=1&amp;b=2\""));
        assert!(warnings.is_empty());
    }

    #[test]
    fn markdown_drops_unsafe_links() {
        let mut doc = DocModel { format: "md".to_string(), ..Default::default() };
        doc.blocks = vec![Block::Paragraph {
            id: "p1".to_string(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            runs: vec![Run {
                text: "click".to_string(),
                style: RunStyle {
                    link: Some("javascript:alert(1)".to_string()),
                    ..Default::default()
                },
            }],
                    fmt: None,
}];
        normalize_model(&mut doc, "md");
        let mut warnings = Vec::new();
        let md = write_markdown(&doc, &mut warnings);
        assert!(!md.contains("javascript:"));
        assert!(md.contains("click"));
    }
}

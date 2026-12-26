//! Shared document model for `serve ndoc`.
//!
//! Used by the DOCX reader/writer, the HTML/Markdown/TXT converters and the
//! browser editor (JSON over HTTP).

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const DEFAULT_PAGE_WIDTH: f64 = 794.0;
pub const DEFAULT_PAGE_HEIGHT: f64 = 1123.0;
pub const DEFAULT_MARGIN: f64 = 72.0;
pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_TOTAL_ASSET_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DocModel {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub page: Page,
    #[serde(default)]
    pub blocks: Vec<Block>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections: Option<Vec<Section>>,
    #[serde(default)]
    pub assets: HashMap<String, Asset>,
}

fn default_version() -> u32 {
    1
}

impl Default for DocModel {
    fn default() -> Self {
        DocModel {
            version: 1,
            format: String::new(),
            page: Page::default(),
            blocks: vec![Block::empty_paragraph()],
            sections: None,
            assets: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    #[serde(default = "default_page_width")]
    pub width: f64,
    #[serde(default = "default_page_height")]
    pub height: f64,
    #[serde(default = "default_margin")]
    pub margin_top: f64,
    #[serde(default = "default_margin")]
    pub margin_right: f64,
    #[serde(default = "default_margin")]
    pub margin_bottom: f64,
    #[serde(default = "default_margin")]
    pub margin_left: f64,
    #[serde(default = "default_header_dist")]
    pub header: f64,
    #[serde(default = "default_footer_dist")]
    pub footer: f64,
    #[serde(default = "default_orientation")]
    pub orientation: String,
}

fn default_page_width() -> f64 {
    DEFAULT_PAGE_WIDTH
}
fn default_page_height() -> f64 {
    DEFAULT_PAGE_HEIGHT
}
fn default_margin() -> f64 {
    DEFAULT_MARGIN
}
fn default_header_dist() -> f64 {
    36.0
}
fn default_footer_dist() -> f64 {
    36.0
}
fn default_orientation() -> String {
    "portrait".to_string()
}

impl Default for Page {
    fn default() -> Self {
        Page {
            width: DEFAULT_PAGE_WIDTH,
            height: DEFAULT_PAGE_HEIGHT,
            margin_top: DEFAULT_MARGIN,
            margin_right: DEFAULT_MARGIN,
            margin_bottom: DEFAULT_MARGIN,
            margin_left: DEFAULT_MARGIN,
            header: default_header_dist(),
            footer: default_footer_dist(),
            orientation: "portrait".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct BorderSpec {
    #[serde(default)]
    pub width_pt: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CellBorders {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<BorderSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<BorderSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom: Option<BorderSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right: Option<BorderSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TabStop {
    #[serde(default)]
    pub pos_px: f64,
    #[serde(default)]
    pub align: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub leader: String,
}

/// Extended paragraph formatting (Word-like layout properties).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ParaFmt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_before: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_after: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_exact_pt: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indent_first: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indent_right: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_break_before: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_next: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border_bottom: Option<BorderSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tabs: Option<Vec<TabStop>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contextual_spacing: Option<bool>,
}

impl ParaFmt {
    pub fn is_empty(&self) -> bool {
        self.space_before.is_none()
            && self.space_after.is_none()
            && self.line_height.is_none()
            && self.line_exact_pt.is_none()
            && self.indent_first.is_none()
            && self.indent_right.is_none()
            && self.page_break_before.is_none()
            && self.keep_next.is_none()
            && self.border_bottom.is_none()
            && self.tabs.is_none()
            && self.shading.is_none()
            && self.contextual_spacing.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TableFmt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_px: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CellFmt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub borders: Option<CellBorders>,
    /// Padding in px: top, right, bottom, left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub padding: Option<[f64; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valign: Option<String>,
}

/// A document section: page setup plus header/footer stories.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// Index into `blocks` where this section starts.
    #[serde(default)]
    pub start_block: usize,
    #[serde(default)]
    pub page: Page,
    #[serde(default)]
    pub header: Vec<Block>,
    #[serde(default)]
    pub footer: Vec<Block>,
    #[serde(default)]
    pub page_number_format: String,
    #[serde(default)]
    pub page_number_start: u32,
    #[serde(default)]
    pub page_number_restart: bool,
}

impl Default for Section {
    fn default() -> Self {
        Section {
            start_block: 0,
            page: Page::default(),
            header: Vec::new(),
            footer: Vec::new(),
            page_number_format: "decimal".to_string(),
            page_number_start: 1,
            page_number_restart: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RunStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_family_ea: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size_pt: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub italic: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub underline: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strike: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Dynamic field, e.g. "PAGE" for page numbers in headers/footers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_field: Option<String>,
}

impl RunStyle {
    pub fn is_empty(&self) -> bool {
        self.font_family.is_none()
            && self.font_family_ea.is_none()
            && self.font_size_pt.is_none()
            && self.bold.is_none()
            && self.italic.is_none()
            && self.underline.is_none()
            && self.strike.is_none()
            && self.color.is_none()
            && self.highlight.is_none()
            && self.link.is_none()
            && self.page_field.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub style: RunStyle,
}

impl Run {
    pub fn plain(text: impl Into<String>) -> Self {
        Run {
            text: text.into(),
            style: RunStyle::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ListInfo {
    #[serde(default = "default_list_kind")]
    pub kind: String,
    #[serde(default)]
    pub level: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<u32>,
    /// Word numbering format ("decimal", "lowerLetter", "bullet", ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Computed marker text for this paragraph (for example "9.1 " or "1.").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Hanging indent in px (distance from left indent back to the marker).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hanging: Option<f64>,
}

fn default_list_kind() -> String {
    "bullet".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Paragraph {
    #[serde(default)]
    pub id: String,
    #[serde(default = "default_para_style")]
    pub style: String,
    #[serde(default = "default_align")]
    pub align: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<ListInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indent_left: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fmt: Option<Box<ParaFmt>>,
    #[serde(default)]
    pub runs: Vec<Run>,
}

fn default_para_style() -> String {
    "normal".to_string()
}
fn default_align() -> String {
    "left".to_string()
}

impl Default for Paragraph {
    fn default() -> Self {
        Paragraph {
            id: String::new(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            fmt: None,
            runs: Vec::new(),
        }
    }
}

impl Paragraph {
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TableCell {
    #[serde(default)]
    pub blocks: Vec<Block>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fmt: Option<Box<CellFmt>>,
}

impl TableCell {
    pub fn empty() -> Self {
        TableCell {
            blocks: vec![Block::empty_paragraph()],
            align: None,
            fmt: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Table {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub header: bool,
    #[serde(default)]
    pub widths: Vec<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fmt: Option<Box<TableFmt>>,
    #[serde(default)]
    pub rows: Vec<Vec<TableCell>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImageBlock {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub asset_id: String,
    #[serde(default = "default_image_width")]
    pub width: f64,
    #[serde(default = "default_image_height")]
    pub height: f64,
    #[serde(default = "default_center")]
    pub align: String,
    #[serde(default)]
    pub alt: String,
}

fn default_image_width() -> f64 {
    320.0
}
fn default_image_height() -> f64 {
    200.0
}
fn default_center() -> String {
    "center".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Block {
    Paragraph {
        #[serde(default)]
        id: String,
        #[serde(default = "default_para_style")]
        style: String,
        #[serde(default = "default_align")]
        align: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        list: Option<ListInfo>,
        #[serde(default, skip_serializing_if = "Option::is_none", rename = "indentLeft")]
        indent_left: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fmt: Option<Box<ParaFmt>>,
        #[serde(default)]
        runs: Vec<Run>,
    },
    Table {
        #[serde(default)]
        id: String,
        #[serde(default)]
        header: bool,
        #[serde(default)]
        widths: Vec<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fmt: Option<Box<TableFmt>>,
        #[serde(default)]
        rows: Vec<Vec<TableCell>>,
    },
    Image {
        #[serde(default)]
        id: String,
        #[serde(default, rename = "assetId")]
        asset_id: String,
        #[serde(default = "default_image_width")]
        width: f64,
        #[serde(default = "default_image_height")]
        height: f64,
        #[serde(default = "default_center")]
        align: String,
        #[serde(default)]
        alt: String,
    },
    Pagebreak {
        #[serde(default)]
        id: String,
    },
}

impl Block {
    pub fn empty_paragraph() -> Self {
        Block::Paragraph {
            id: String::new(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            fmt: None,
            runs: Vec::new(),
        }
    }

    pub fn paragraph(runs: Vec<Run>) -> Self {
        Block::Paragraph {
            id: String::new(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            fmt: None,
            runs,
        }
    }

    pub fn as_paragraph(&self) -> Option<Paragraph> {
        match self {
            Block::Paragraph {
                id,
                style,
                align,
                list,
                indent_left,
                fmt,
                runs,
            } => Some(Paragraph {
                id: id.clone(),
                style: style.clone(),
                align: align.clone(),
                list: list.clone(),
                indent_left: *indent_left,
                fmt: fmt.clone(),
                runs: runs.clone(),
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub data_base64: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
}

/// Normalize colors, enum values, page sizes and block IDs in place.
pub fn normalize_model(doc: &mut DocModel, format: &str) {
    doc.version = 1;
    doc.format = format.to_string();
    if doc.page.width <= 0.0 {
        doc.page.width = DEFAULT_PAGE_WIDTH;
    }
    if doc.page.height <= 0.0 {
        doc.page.height = DEFAULT_PAGE_HEIGHT;
    }
    if doc.page.margin_top < 0.0 {
        doc.page.margin_top = 0.0;
    }
    if doc.page.margin_right < 0.0 {
        doc.page.margin_right = 0.0;
    }
    if doc.page.margin_bottom < 0.0 {
        doc.page.margin_bottom = 0.0;
    }
    if doc.page.margin_left < 0.0 {
        doc.page.margin_left = 0.0;
    }
    normalize_page(&mut doc.page);
    if doc.blocks.is_empty() {
        doc.blocks.push(Block::empty_paragraph());
    }
    let mut counter = 0usize;
    normalize_blocks(&mut doc.blocks, &mut counter);
    if let Some(sections) = doc.sections.as_mut() {
        let total = doc.blocks.len();
        for (i, sec) in sections.iter_mut().enumerate() {
            if i == 0 {
                sec.start_block = 0;
            } else if sec.start_block >= total {
                sec.start_block = total.saturating_sub(1);
            }
            normalize_page(&mut sec.page);
            let fmt = sec.page_number_format.to_ascii_lowercase();
            sec.page_number_format = if fmt == "lowerroman" || fmt == "roman" {
                "lowerRoman".to_string()
            } else {
                "decimal".to_string()
            };
            if sec.page_number_start == 0 {
                sec.page_number_start = 1;
            }
            let mut hc = 0usize;
            normalize_blocks(&mut sec.header, &mut hc);
            let mut fc = 0usize;
            normalize_blocks(&mut sec.footer, &mut fc);
        }
        if sections.len() > 1 {
            sections.sort_by_key(|s| s.start_block);
        }
    }
    for asset in doc.assets.values_mut() {
        asset.mime = normalize_image_mime(&asset.mime);
        asset.filename = sanitize_filename(&asset.filename);
    }
}

fn normalize_page(page: &mut Page) {
    if page.width <= 0.0 {
        page.width = DEFAULT_PAGE_WIDTH;
    }
    if page.height <= 0.0 {
        page.height = DEFAULT_PAGE_HEIGHT;
    }
    if page.margin_top < 0.0 {
        page.margin_top = 0.0;
    }
    if page.margin_right < 0.0 {
        page.margin_right = 0.0;
    }
    if page.margin_bottom < 0.0 {
        page.margin_bottom = 0.0;
    }
    if page.margin_left < 0.0 {
        page.margin_left = 0.0;
    }
    if page.header < 0.0 {
        page.header = default_header_dist();
    }
    if page.footer < 0.0 {
        page.footer = default_footer_dist();
    }
    let ori = page.orientation.to_ascii_lowercase();
    page.orientation = if ori == "landscape" {
        "landscape".to_string()
    } else {
        "portrait".to_string()
    };
}

fn normalize_image_mime(mime: &str) -> String {
    match mime.trim().to_ascii_lowercase().as_str() {
        "image/png" | "png" => "image/png".to_string(),
        "image/jpeg" | "image/jpg" | "image/pjpeg" | "jpg" | "jpeg" => "image/jpeg".to_string(),
        "image/gif" | "gif" => "image/gif".to_string(),
        other => other.to_string(),
    }
}

/// Check that the decoded bytes actually match the declared image type.
/// This blocks SVG/HTML payloads smuggled behind an `image/png` data URL.
pub fn image_bytes_match_mime(mime: &str, bytes: &[u8]) -> bool {
    match mime {
        "image/png" => bytes.starts_with(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
        "image/jpeg" => bytes.starts_with(&[0xff, 0xd8, 0xff]),
        "image/gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        _ => false,
    }
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .take(200)
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "image".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Decode, normalize and validate every embedded image asset.
///
/// Only PNG, JPEG and GIF are accepted so an uploaded asset can never turn
/// into an executable SVG/HTML data URL in browser or Word output.
pub fn validate_and_normalize_assets(doc: &mut DocModel) -> Result<(), String> {
    let mut total = 0usize;
    for (id, asset) in doc.assets.iter_mut() {
        asset.mime = normalize_image_mime(&asset.mime);
        asset.filename = sanitize_filename(&asset.filename);
        if !matches!(asset.mime.as_str(), "image/png" | "image/jpeg" | "image/gif") {
            return Err(crate::t!(
                "cmd.serve.ndoc_msg_asset_unsupported",
                id,
                asset.mime
            ));
        }
        let mut raw = asset.data_base64.trim().to_string();
        if let Some(rest) = raw.strip_prefix("data:") {
            raw = rest.split_once(',').map(|(_, d)| d).unwrap_or("").trim().to_string();
        }
        raw.retain(|c| !c.is_ascii_whitespace());
        if raw.is_empty() {
            return Err(crate::t!("cmd.serve.ndoc_msg_asset_no_data", id));
        }
        // Reject oversized payloads before allocating a decode buffer.
        let approx = raw.len().saturating_mul(3) / 4;
        if approx > MAX_IMAGE_BYTES + 4 {
            return Err(crate::t!("cmd.serve.ndoc_msg_asset_too_large", id));
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(&raw)
            .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(&raw))
            .map_err(|_| crate::t!("cmd.serve.ndoc_msg_asset_bad_base64", id))?;
        if bytes.is_empty() {
            return Err(crate::t!("cmd.serve.ndoc_msg_asset_no_data", id));
        }
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(crate::t!("cmd.serve.ndoc_msg_asset_too_large", id));
        }
        if !image_bytes_match_mime(&asset.mime, &bytes) {
            return Err(crate::t!("cmd.serve.ndoc_msg_asset_bad_data", id));
        }
        total = total.saturating_add(bytes.len());
        if total > MAX_TOTAL_ASSET_BYTES {
            return Err(crate::t!("cmd.serve.ndoc_msg_assets_total"));
        }
        asset.data_base64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        asset.width = asset
            .width
            .filter(|w| w.is_finite() && *w > 0.0);
        asset.height = asset
            .height
            .filter(|h| h.is_finite() && *h > 0.0);
    }
    Ok(())
}

fn next_id(prefix: &str, counter: &mut usize) -> String {
    *counter += 1;
    format!("{}{}", prefix, counter)
}

fn normalize_blocks(blocks: &mut [Block], counter: &mut usize) {
    for block in blocks.iter_mut() {
        match block {
            Block::Paragraph {
                id,
                style,
                align,
                list,
                fmt,
                runs,
                ..
            } => {
                if id.is_empty() {
                    *id = next_id("p", counter);
                }
                let st = style.to_ascii_lowercase();
                *style = match st.as_str() {
                    "title" => "title".to_string(),
                    "h1" | "heading1" => "h1".to_string(),
                    "h2" | "heading2" => "h2".to_string(),
                    "h3" | "heading3" => "h3".to_string(),
                    "toc" => "toc".to_string(),
                    _ => "normal".to_string(),
                };
                *align = normalize_align(align);
                if let Some(li) = list {
                    li.kind = if li.kind.eq_ignore_ascii_case("number")
                        || li.kind.eq_ignore_ascii_case("numbered")
                        || li.kind.eq_ignore_ascii_case("ordered")
                    {
                        "number".to_string()
                    } else {
                        "bullet".to_string()
                    };
                    li.level = li.level.min(8);
                    if let Some(f) = &li.format {
                        let t = f.trim().to_ascii_lowercase();
                        li.format = if t.is_empty() { None } else { Some(t) };
                    }
                    if let Some(h) = li.hanging {
                        if !h.is_finite() || h <= 0.0 {
                            li.hanging = None;
                        } else {
                            li.hanging = Some(h.min(2000.0));
                        }
                    }
                }
                if let Some(f) = fmt.as_deref_mut() {
                    normalize_para_fmt(f);
                    if f.is_empty() {
                        *fmt = None;
                    }
                }
                for run in runs.iter_mut() {
                    normalize_run_style(&mut run.style);
                }
            }
            Block::Table {
                id, widths, rows, fmt, ..
            } => {
                if id.is_empty() {
                    *id = next_id("t", counter);
                }
                let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
                while widths.len() < cols {
                    widths.push(1.0);
                }
                widths.truncate(cols);
                for w in widths.iter_mut() {
                    if *w <= 0.0 || !w.is_finite() {
                        *w = 1.0;
                    }
                }
                if let Some(tf) = fmt.as_deref_mut() {
                    tf.width_px = tf.width_px.filter(|w| w.is_finite() && *w > 0.0);
                    if let Some(a) = &tf.align {
                        tf.align = Some(normalize_align(a));
                    }
                }
                for row in rows.iter_mut() {
                    while row.len() < cols {
                        row.push(TableCell::empty());
                    }
                    row.truncate(cols);
                    for cell in row.iter_mut() {
                        if cell.blocks.is_empty() {
                            cell.blocks.push(Block::empty_paragraph());
                        }
                        if let Some(a) = &mut cell.align {
                            *a = normalize_align(a);
                        }
                        if let Some(cf) = cell.fmt.as_deref_mut() {
                            normalize_cell_fmt(cf);
                        }
                        normalize_blocks(&mut cell.blocks, counter);
                    }
                }
            }
            Block::Image {
                id,
                align,
                width,
                height,
                ..
            } => {
                if id.is_empty() {
                    *id = next_id("img", counter);
                }
                *align = normalize_align(align);
                if *width <= 0.0 || !width.is_finite() {
                    *width = 320.0;
                }
                if *height <= 0.0 || !height.is_finite() {
                    *height = 200.0;
                }
            }
            Block::Pagebreak { id } => {
                if id.is_empty() {
                    *id = next_id("pb", counter);
                }
            }
        }
    }
}

fn normalize_align(v: &str) -> String {
    match v.to_ascii_lowercase().as_str() {
        "center" => "center".to_string(),
        "right" => "right".to_string(),
        "justify" | "both" => "justify".to_string(),
        _ => "left".to_string(),
    }
}

fn sanitize_font_name(f: &str) -> Option<String> {
    let cleaned: String = f
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.' | '+'))
        .take(80)
        .collect();
    let t = cleaned.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

fn normalize_border(b: &mut Option<BorderSpec>) {
    let Some(spec) = b.as_mut() else { return };
    if !spec.width_pt.is_finite() || spec.width_pt <= 0.0 {
        *b = None;
        return;
    }
    spec.width_pt = spec.width_pt.min(24.0);
    spec.color = normalize_hex(&spec.color).unwrap_or_else(|| "#000000".to_string());
}

fn normalize_para_fmt(f: &mut ParaFmt) {
    for v in [&mut f.space_before, &mut f.space_after] {
        if let Some(x) = *v {
            if !x.is_finite() || x < 0.0 {
                *v = None;
            } else {
                *v = Some(x.min(400.0));
            }
        }
    }
    if let Some(lh) = f.line_height {
        if !lh.is_finite() || lh <= 0.0 {
            f.line_height = None;
        } else {
            f.line_height = Some(lh.clamp(0.5, 10.0));
        }
    }
    if let Some(le) = f.line_exact_pt {
        if !le.is_finite() || le <= 0.0 {
            f.line_exact_pt = None;
        } else {
            f.line_exact_pt = Some(le.clamp(1.0, 400.0));
        }
    }
    for v in [&mut f.indent_first, &mut f.indent_right] {
        if let Some(x) = *v {
            if !x.is_finite() {
                *v = None;
            } else {
                *v = Some(x.clamp(-2000.0, 2000.0));
            }
        }
    }
    normalize_border(&mut f.border_bottom);
    f.shading = f.shading.as_deref().and_then(normalize_hex);
    if let Some(tabs) = f.tabs.as_mut() {
        tabs.retain(|t| t.pos_px.is_finite() && t.pos_px > 0.0);
        for t in tabs.iter_mut() {
            t.align = match t.align.to_ascii_lowercase().as_str() {
                "center" => "center".to_string(),
                "right" => "right".to_string(),
                _ => "left".to_string(),
            };
            t.leader = match t.leader.to_ascii_lowercase().as_str() {
                "dot" => "dot".to_string(),
                "dash" => "dash".to_string(),
                _ => String::new(),
            };
        }
        if tabs.is_empty() {
            f.tabs = None;
        }
    }
}

fn normalize_cell_fmt(cf: &mut CellFmt) {
    cf.shading = cf.shading.as_deref().and_then(normalize_hex);
    if let Some(b) = cf.borders.as_mut() {
        normalize_border(&mut b.top);
        normalize_border(&mut b.left);
        normalize_border(&mut b.bottom);
        normalize_border(&mut b.right);
    }
    if let Some(p) = cf.padding {
        cf.padding = Some([p[0].clamp(0.0, 100.0), p[1].clamp(0.0, 100.0), p[2].clamp(0.0, 100.0), p[3].clamp(0.0, 100.0)]);
    }
    if let Some(v) = &cf.valign {
        cf.valign = Some(match v.to_ascii_lowercase().as_str() {
            "center" => "center".to_string(),
            "bottom" => "bottom".to_string(),
            _ => "top".to_string(),
        });
    }
}

fn normalize_run_style(style: &mut RunStyle) {
    style.color = style.color.as_deref().and_then(normalize_hex);
    style.highlight = style.highlight.as_deref().and_then(normalize_hex);
    if let Some(sz) = style.font_size_pt {
        if !sz.is_finite() || sz <= 0.0 {
            style.font_size_pt = None;
        } else {
            style.font_size_pt = Some(sz.clamp(4.0, 200.0));
        }
    }
    if let Some(f) = &style.font_family {
        style.font_family = sanitize_font_name(f);
    }
    if let Some(f) = &style.font_family_ea {
        style.font_family_ea = sanitize_font_name(f);
    }
    if let Some(pf) = &style.page_field {
        let up = pf.trim().to_ascii_uppercase();
        style.page_field = if up == "PAGE" { Some("PAGE".to_string()) } else { None };
    }
    if let Some(link) = &style.link {
        let trimmed = link.trim();
        let lower = trimmed.to_ascii_lowercase();
        let safe = lower.starts_with("https://")
            || lower.starts_with("http://")
            || lower.starts_with("mailto:");
        style.link = if safe { Some(trimmed.to_string()) } else { None };
    }
}

pub fn normalize_hex(v: &str) -> Option<String> {
    let t = v.trim().trim_start_matches('#').to_ascii_lowercase();
    match t.len() {
        3 if t.chars().all(|c| c.is_ascii_hexdigit()) => {
            let mut out = String::from("#");
            for c in t.chars() {
                out.push(c);
                out.push(c);
            }
            Some(out)
        }
        6 if t.chars().all(|c| c.is_ascii_hexdigit()) => Some(format!("#{}", t)),
        8 if t.chars().all(|c| c.is_ascii_hexdigit()) => Some(format!("#{}", &t[..6])),
        _ => None,
    }
}

/// Merge adjacent runs with identical styles and drop empty ones.
pub fn compact_runs(runs: Vec<Run>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for mut run in runs {
        if run.text.is_empty() {
            continue;
        }
        if let Some(last) = out.last_mut() {
            if last.style == run.style {
                last.text.push_str(&run.text);
                continue;
            }
        }
        run.style.normalize_empty();
        out.push(run);
    }
    out
}

impl RunStyle {
    pub fn normalize_empty(&mut self) {
        if self.bold == Some(false) {
            self.bold = None;
        }
        if self.italic == Some(false) {
            self.italic = None;
        }
        if self.underline == Some(false) {
            self.underline = None;
        }
        if self.strike == Some(false) {
            self.strike = None;
        }
    }
}

/// Convert a simple points/px helper (96 DPI) used by DOCX image extents.
pub fn emu_to_px(emu: f64) -> f64 {
    (emu / 9525.0).max(1.0)
}

pub fn px_to_emu(px: f64) -> f64 {
    (px.max(1.0) * 9525.0).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_json_uses_camel_case_fields() {
        let img = Block::Image {
            id: "img1".to_string(),
            asset_id: "asset1".to_string(),
            width: 80.0,
            height: 60.0,
            align: "right".to_string(),
            alt: "red".to_string(),
        };
        let v = serde_json::to_value(&img).unwrap();
        assert_eq!(v["type"], "image");
        assert_eq!(v["assetId"], "asset1");

        let p = Block::Paragraph {
            id: "p1".to_string(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: Some(24.0),
            runs: vec![Run::plain("hi")],
                    fmt: None,
};
        let v = serde_json::to_value(&p).unwrap();
        assert_eq!(v["indentLeft"], 24.0);
        let parsed: Block = serde_json::from_value(v).unwrap();
        assert_eq!(parsed, p);
    }

    #[test]
    fn model_json_roundtrip_preserves_page_blocks_and_assets() {
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2n1cAAAAASUVORK5CYII=";
        let mut doc = DocModel { format: "docx".to_string(), ..Default::default() };
        doc.page.width = 816.0;
        doc.page.orientation = "landscape".to_string();
        doc.blocks.push(Block::Paragraph {
            id: "p1".to_string(),
            style: "h1".to_string(),
            align: "center".to_string(),
            list: None,
            indent_left: Some(18.0),
            runs: vec![Run {
                text: "Title".to_string(),
                style: RunStyle {
                    font_family: Some("Georgia".to_string()),
                    font_size_pt: Some(18.0),
                    bold: Some(true),
                    color: Some("#112233".to_string()),
                    link: Some("https://example.com".to_string()),
                    ..Default::default()
                },
            }],
                    fmt: None,
});
        doc.assets.insert(
            "img1".to_string(),
            Asset {
                mime: "image/png".to_string(),
                filename: "x.png".to_string(),
                data_base64: png.to_string(),
                width: Some(10.0),
                height: Some(10.0),
            },
        );
        let json = serde_json::to_string(&doc).unwrap();
        let mut back: DocModel = serde_json::from_str(&json).unwrap();
        assert_eq!(back, doc);
        validate_and_normalize_assets(&mut back).unwrap();
        assert_eq!(back.assets["img1"].data_base64, png);
    }

    #[test]
    fn asset_validation_rejects_unsafe_and_invalid_images() {
        let mut doc = DocModel { format: "html".to_string(), ..Default::default() };
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2n1cAAAAASUVORK5CYII=";
        doc.assets.insert(
            "ok".to_string(),
            Asset {
                mime: "PNG".to_string(),
                filename: "../a\\b.png".to_string(),
                data_base64: png.to_string(),
                width: None,
                height: None,
            },
        );
        validate_and_normalize_assets(&mut doc).unwrap();
        assert_eq!(doc.assets["ok"].mime, "image/png");
        assert_eq!(doc.assets["ok"].filename, "ab.png");

        for (id, mime, data) in [
            ("svg", "image/svg+xml", png),
            ("webp", "image/webp", png),
            ("bad64", "image/png", "not base64!!!"),
            (
                "fake",
                "image/png",
                "PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciPjwvc3ZnPg==",
            ),
            ("empty", "image/png", ""),
        ] {
            let mut bad = DocModel { format: "html".to_string(), ..Default::default() };
            bad.assets.insert(
                id.to_string(),
                Asset {
                    mime: mime.to_string(),
                    filename: "bad.bin".to_string(),
                    data_base64: data.to_string(),
                    width: None,
                    height: None,
                },
            );
            assert!(
                validate_and_normalize_assets(&mut bad).is_err(),
                "case {id} should be rejected"
            );
        }
    }

    #[test]
    fn normalize_model_drops_unsafe_links_and_font_names() {
        let mut doc = DocModel { format: "docx".to_string(), ..Default::default() };
        doc.blocks = vec![Block::Paragraph {
            id: String::new(),
            style: "normal".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            runs: vec![Run {
                text: "x".to_string(),
                style: RunStyle {
                    font_family: Some("Calibri; color:red".to_string()),
                    link: Some("javascript:alert(1)".to_string()),
                    ..Default::default()
                },
            }],
                    fmt: None,
}];
        normalize_model(&mut doc, "docx");
        let p = doc.blocks[0].as_paragraph().unwrap();
        assert_eq!(p.runs[0].style.link, None);
        assert_eq!(p.runs[0].style.font_family.as_deref(), Some("Calibri colorred"));
    }

    #[test]
    fn normalize_model_keeps_toc_paragraph_style() {
        let mut doc = DocModel { format: "doc".to_string(), ..Default::default() };
        doc.blocks = vec![Block::Paragraph {
            id: String::new(),
            style: "toc".to_string(),
            align: "left".to_string(),
            list: None,
            indent_left: None,
            runs: vec![Run::plain("一、项目背景\t1")],
                    fmt: None,
}];
        normalize_model(&mut doc, "doc");
        let p = doc.blocks[0].as_paragraph().unwrap();
        assert_eq!(p.style, "toc");
        assert_eq!(p.runs[0].text, "一、项目背景\t1");
    }
}

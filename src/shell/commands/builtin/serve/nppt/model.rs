//! Shared presentation model for `serve nppt`.
//!
//! Coordinates are CSS pixels on a 96 DPI canvas (1280 x 720 for a 16:9
//! PowerPoint slide). Shapes are stored in z-order (first = bottom).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Presentation {
    pub format: String,
    pub width: f64,
    pub height: f64,
    pub slides: Vec<Slide>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assets: BTreeMap<String, AssetInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetInfo {
    pub mime: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Slide {
    pub index: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    pub shapes: Vec<Shape>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
    /// Source shape id (or client key for new shapes).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// `"shape"` or `"image"`.
    pub kind: String,
    /// OOXML preset geometry name (`rect`, `roundRect`, `ellipse`, ...).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub geom: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<TextBox>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImageRef {
    /// ZIP path inside the PPTX, e.g. `ppt/media/image1.png`.
    pub asset: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Crop {
    /// Fractions (0.0 - 1.0) cropped from each side of the source image.
    pub l: f64,
    pub r: f64,
    pub t: f64,
    pub b: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TextBox {
    pub inset_left: f64,
    pub inset_top: f64,
    pub inset_right: f64,
    pub inset_bottom: f64,
    /// `false` for `wrap="none"` (single line, no line break).
    pub wrap: bool,
    /// `"top"`, `"middle"` or `"bottom"`.
    pub anchor: String,
    pub paragraphs: Vec<Paragraph>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Paragraph {
    /// `"left"`, `"center"`, `"right"` or `"justify"`.
    pub align: String,
    /// Final line box height in CSS px (font size * spacing * 1.2).
    pub line_height: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub space_before: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub space_after: f64,
    /// PowerPoint `latinLnBrk="1"`: breaks Latin words at any character.
    #[serde(default, skip_serializing_if = "is_false")]
    pub latin_ln_brk: bool,
    pub runs: Vec<TextRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TextRun {
    pub text: String,
    /// CSS font-family list, already resolved from theme fonts.
    pub font: String,
    /// Font size in CSS px.
    pub size: f64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub underline: bool,
    pub color: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub spacing: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

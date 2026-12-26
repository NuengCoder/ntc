//! Workbook loaders for `serve nsheet`.
//!
//! Supported inputs: `.csv`, `.tsv`, `.json` (array of objects, single object
//! or JSONL) and binary workbooks `.xlsx` / `.xls`.
//! - XLSX: zip + SpreadsheetML XML (`sharedStrings`, `workbook`,
//!   `worksheets`), multi-sheet.
//! - XLS: best-effort OLE2/CFB + BIFF8 reader (BOUNDSHEET, SST, LABELSST,
//!   LABEL, NUMBER, RK, MULRK, FORMULA, BOOLERR, STRING), multi-sheet.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use regex::Regex;
use serde_json::{json, Value as JsonValue};

use crate::shell::commands::builtin::nsheet::nsheet::load_file as load_text_sheet;

#[derive(Debug, Clone)]
pub struct SheetData {
    pub name: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Optional per-cell formatting keyed by "row,col" (row -1 = header row).
    pub styles: HashMap<String, JsonValue>,
}

#[derive(Debug, Clone)]
pub struct Workbook {
    pub format: String,
    pub editable: bool,
    pub sheets: Vec<SheetData>,
}

/// `serve nsheet` only lists and opens these five formats (case-insensitive,
/// the caller lowercases the extension first).
pub fn supported_ext(ext: &str) -> bool {
    matches!(ext, "csv" | "tsv" | "json" | "xlsx" | "xls")
}

/// Formats that can be saved back in place when `--allow-write` is on.
pub fn is_editable_ext(ext: &str) -> bool {
    matches!(ext, "csv" | "tsv" | "json" | "xlsx" | "xls")
}

pub fn load_workbook(path: &Path) -> Result<Workbook, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "csv" | "tsv" | "json" => {
            let sheet = load_text_sheet(path, None, None)?;
            Ok(Workbook {
                format: ext.clone(),
                editable: is_editable_ext(&ext),
                sheets: vec![SheetData {
                    name: path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Sheet1".to_string()),
                    headers: sheet.headers,
                    rows: sheet.rows,
                    styles: HashMap::new(),
                }],
            })
        }
        "xlsx" => {
            let sheets = parse_xlsx(path)?;
            Ok(Workbook {
                format: ext,
                editable: true,
                sheets,
            })
        }
        "xls" => {
            let sheets = load_xls_any(path)?;
            Ok(Workbook {
                format: ext,
                editable: true,
                sheets,
            })
        }
        _ => Err(format!("Unsupported file type: .{}", ext)),
    }
}

// ── Shared helpers ────────────────────────────────────────────────────────

fn normalize_grid(grid: Vec<Vec<String>>, name: String) -> SheetData {
    let mut rows: Vec<Vec<String>> = grid;
    // Trim trailing empty rows.
    while rows
        .last()
        .map(|r| r.iter().all(|c| c.trim().is_empty()))
        .unwrap_or(false)
    {
        rows.pop();
    }
    // Trim trailing empty columns.
    let max_cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut width = max_cols;
    while width > 0
        && rows
            .iter()
            .all(|r| r.get(width - 1).map(|c| c.trim().is_empty()).unwrap_or(true))
    {
        width -= 1;
    }
    for r in rows.iter_mut() {
        r.truncate(width);
        while r.len() < width {
            r.push(String::new());
        }
    }
    if rows.is_empty() {
        return SheetData {
            name,
            headers: Vec::new(),
            rows: Vec::new(),
            styles: HashMap::new(),
        };
    }
    let headers: Vec<String> = rows.remove(0).into_iter().map(|h| h.trim().to_string()).collect();
    // Make header names unique and non-empty for the UI.
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut fixed = Vec::with_capacity(headers.len());
    for (i, h) in headers.into_iter().enumerate() {
        let base = if h.is_empty() {
            format!("Column {}", i + 1)
        } else {
            h
        };
        let count = seen.entry(base.clone()).or_insert(0);
        *count += 1;
        fixed.push(if *count == 1 {
            base
        } else {
            format!("{} ({})", base, count)
        });
    }
    SheetData {
        name,
        headers: fixed,
        rows,
        styles: HashMap::new(),
    }
}

fn unescape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        rest = &rest[pos..];
        let Some(end) = rest.find(';') else {
            out.push_str(rest);
            return out;
        };
        let ent = &rest[1..end];
        let replacement = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            other if other.starts_with("#x") || other.starts_with("#X") => {
                u32::from_str_radix(&other[2..], 16).ok().and_then(char::from_u32)
            }
            other if other.starts_with('#') => {
                other[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(c) = replacement {
            out.push(c);
        } else {
            out.push('&');
            out.push_str(ent);
            out.push(';');
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{}=\"", name);
    let mut search_from = 0usize;
    while let Some(rel) = tag[search_from..].find(&needle) {
        let idx = search_from + rel;
        // Require a boundary before the attribute name (space, tab, newline or start).
        let boundary_ok = idx == 0
            || tag[..idx]
                .chars()
                .last()
                .map(|c| c.is_whitespace())
                .unwrap_or(false);
        if boundary_ok {
            let start = idx + needle.len();
            if let Some(end_rel) = tag[start..].find('"') {
                return Some(unescape_xml(&tag[start..start + end_rel]));
            }
            return None;
        }
        search_from = idx + 1;
    }
    None
}

fn format_num(v: f64) -> String {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else if v.is_finite() {
        let s = format!("{}", v);
        s
    } else {
        String::new()
    }
}

fn col_from_letters(s: &str) -> usize {
    let mut col = 0usize;
    for ch in s.chars() {
        if ch.is_ascii_alphabetic() {
            col = col * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
        }
    }
    col.saturating_sub(1)
}

// ── XLSX / XLSM ───────────────────────────────────────────────────────────

fn zip_text<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Option<String> {
    let mut f = zip.by_name(name).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    Some(s)
}

#[derive(Default)]
struct XlsxStyleIn {
    fonts: Vec<JsonValue>,
    fills: Vec<JsonValue>,
    xfs: Vec<(usize, usize, Option<String>)>,
}

impl XlsxStyleIn {
    fn style_for(&self, idx: usize) -> Option<JsonValue> {
        let (fi, gi, align) = self.xfs.get(idx)?.clone();
        let mut obj = serde_json::Map::new();
        if let Some(JsonValue::Object(font)) = self.fonts.get(fi) {
            for (k, v) in font {
                obj.insert(k.clone(), v.clone());
            }
        }
        if let Some(JsonValue::Object(fill)) = self.fills.get(gi) {
            for (k, v) in fill {
                obj.insert(k.clone(), v.clone());
            }
        }
        if let Some(a) = align {
            obj.insert("align".into(), JsonValue::String(a));
        }
        if obj.is_empty() {
            None
        } else {
            Some(JsonValue::Object(obj))
        }
    }
}

fn xlsx_rgb_to_hex(rgb: &str) -> Option<String> {
    let h = rgb.trim().trim_start_matches('#');
    if h.len() != 8 && h.len() != 6 {
        return None;
    }
    if !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let six = if h.len() == 8 { &h[2..] } else { h };
    if six.chars().all(|c| c == '0') {
        return None;
    }
    Some(format!("#{}", six.to_ascii_uppercase()))
}

fn parse_xlsx_styles<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>) -> XlsxStyleIn {
    let mut out = XlsxStyleIn::default();
    let Some(xml) = zip_text(zip, "xl/styles.xml") else {
        return out;
    };
    if let Some(cap) = Regex::new(r"(?s)<fonts\b[^>]*>(.*?)</fonts>")
        .unwrap()
        .captures(&xml)
    {
        let font_re = Regex::new(r"(?s)<font\b[^>]*>(.*?)</font>").unwrap();
        let b_re = Regex::new(r"<b\b").unwrap();
        let i_re = Regex::new(r"<i\b").unwrap();
        let u_re = Regex::new(r"<u\b").unwrap();
        let sz_re = Regex::new(r#"<sz\b[^>]*?val="([^"]+)""#).unwrap();
        let col_re = Regex::new(r#"<color\b[^>]*rgb="([0-9A-Fa-f]{6,8})""#).unwrap();
        for fc in font_re.captures_iter(&cap[1]) {
            let inner = &fc[1];
            let mut obj = serde_json::Map::new();
            if b_re.is_match(inner) {
                obj.insert("b".into(), json!(true));
            }
            if i_re.is_match(inner) {
                obj.insert("i".into(), json!(true));
            }
            if u_re.is_match(inner) {
                obj.insert("u".into(), json!(true));
            }
            if let Some(m) = sz_re.captures(inner) {
                if let Ok(sz) = m[1].parse::<f64>() {
                    if (sz - 11.0).abs() > 0.001 {
                        obj.insert("sz".into(), json!(sz));
                    }
                }
            }
            if let Some(m) = col_re.captures(inner) {
                if let Some(hex) = xlsx_rgb_to_hex(&m[1]) {
                    if hex != "#000000" {
                        obj.insert("fg".into(), json!(hex));
                    }
                }
            }
            out.fonts.push(JsonValue::Object(obj));
        }
    }
    if let Some(cap) = Regex::new(r"(?s)<fills\b[^>]*>(.*?)</fills>")
        .unwrap()
        .captures(&xml)
    {
        let fill_re = Regex::new(r"(?s)<fill\b[^>]*>(.*?)</fill>").unwrap();
        let pat_re = Regex::new(r#"<patternFill\b[^>]*patternType="([^"]+)""#).unwrap();
        let fg_re = Regex::new(r#"<fgColor\b[^>]*rgb="([0-9A-Fa-f]{6,8})""#).unwrap();
        for fc in fill_re.captures_iter(&cap[1]) {
            let inner = &fc[1];
            let mut obj = serde_json::Map::new();
            if let Some(p) = pat_re.captures(inner) {
                if &p[1] == "solid" {
                    if let Some(fg) = fg_re.captures(inner) {
                        if let Some(hex) = xlsx_rgb_to_hex(&fg[1]) {
                            obj.insert("bg".into(), json!(hex));
                        }
                    }
                }
            }
            out.fills.push(JsonValue::Object(obj));
        }
    }
    if let Some(cap) = Regex::new(r"(?s)<cellXfs\b[^>]*>(.*?)</cellXfs>")
        .unwrap()
        .captures(&xml)
    {
        let xf_re = Regex::new(r"(?s)<xf\b([^>]*?)(?:/>|>(.*?)</xf>)").unwrap();
        let al_re = Regex::new(r#"<alignment\b[^>]*horizontal="([^"]+)""#).unwrap();
        for xc in xf_re.captures_iter(&cap[1]) {
            let attrs = &xc[1];
            let inner = xc.get(2).map(|m| m.as_str()).unwrap_or("");
            let fi = attr(attrs, "fontId")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let gi = attr(attrs, "fillId")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let align = al_re
                .captures(inner)
                .map(|m| m[1].to_string())
                .filter(|a| matches!(a.as_str(), "left" | "center" | "right"));
            out.xfs.push((fi, gi, align));
        }
    }
    out
}

fn parse_xlsx(path: &Path) -> Result<Vec<SheetData>, String> {
    let file = File::open(path).map_err(|e| format!("cannot open workbook: {}", e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("invalid xlsx: {}", e))?;

    // Shared strings table.
    let mut shared: Vec<String> = Vec::new();
    if let Some(xml) = zip_text(&mut zip, "xl/sharedStrings.xml") {
        let si_re = Regex::new(r"(?s)<si\b[^>]*>(.*?)</si>").unwrap();
        let t_re = Regex::new(r"(?s)<t\b[^>]*>(.*?)</t>").unwrap();
        for cap in si_re.captures_iter(&xml) {
            let inner = &cap[1];
            let mut text = String::new();
            for tc in t_re.captures_iter(inner) {
                text.push_str(&unescape_xml(&tc[1]));
            }
            shared.push(text);
        }
    }

    // Relationship id -> worksheet target.
    let mut rels: HashMap<String, String> = HashMap::new();
    if let Some(xml) = zip_text(&mut zip, "xl/_rels/workbook.xml.rels") {
        let rel_re = Regex::new(r"(?s)<Relationship\b[^>]*>").unwrap();
        for m in rel_re.find_iter(&xml) {
            let tag = m.as_str();
            let Some(id) = attr(tag, "Id") else { continue };
            let Some(target) = attr(tag, "Target") else { continue };
            let normalized = if let Some(stripped) = target.strip_prefix('/') {
                stripped.to_string()
            } else {
                format!("xl/{}", target.trim_start_matches("./"))
            };
            rels.insert(id, normalized);
        }
    }

    let workbook_xml =
        zip_text(&mut zip, "xl/workbook.xml").ok_or_else(|| "missing xl/workbook.xml".to_string())?;
    let sheet_re = Regex::new(r"(?s)<sheet\b[^>]*/?>").unwrap();
    let mut sheets_meta: Vec<(String, String)> = Vec::new();
    for m in sheet_re.find_iter(&workbook_xml) {
        let tag = m.as_str();
        let name = attr(tag, "name").unwrap_or_else(|| format!("Sheet {}", sheets_meta.len() + 1));
        let rid = attr(tag, "r:id").or_else(|| attr(tag, "id")).unwrap_or_default();
        sheets_meta.push((name, rid));
    }
    if sheets_meta.is_empty() {
        return Err("workbook has no sheets".to_string());
    }

    let sheet_styles = parse_xlsx_styles(&mut zip);
    let row_re = Regex::new(r"(?s)<row\b[^>]*(?:/>|>(.*?)</row>)").unwrap();
    let cell_re = Regex::new(r#"(?s)<c\b([^>]*?)(?:/>|>(.*?)</c>)"#).unwrap();
    let v_re = Regex::new(r"(?s)<v\b[^>]*>(.*?)</v>").unwrap();
    let f_re = Regex::new(r"(?s)<f\b[^>]*>(.*?)</f>").unwrap();
    let is_re = Regex::new(r"(?s)<is\b[^>]*>(.*?)</is>").unwrap();
    let t_re = Regex::new(r"(?s)<t\b[^>]*>(.*?)</t>").unwrap();

    let mut out = Vec::new();
    for (idx, (name, rid)) in sheets_meta.into_iter().enumerate() {
        let target = rels
            .get(&rid)
            .cloned()
            .unwrap_or_else(|| format!("xl/worksheets/sheet{}.xml", idx + 1));
        let Some(xml) = zip_text(&mut zip, &target) else {
            out.push(SheetData {
                name,
                headers: Vec::new(),
                rows: Vec::new(),
                styles: HashMap::new(),
            });
            continue;
        };
        let mut grid: Vec<Vec<String>> = Vec::new();
        let mut style_cells: Vec<(usize, usize, JsonValue)> = Vec::new();
        let mut next_row = 0usize;
        for rcap in row_re.captures_iter(&xml) {
            let full = rcap.get(0).map(|m| m.as_str()).unwrap_or("");
            let row_open = full.split('>').next().unwrap_or("");
            let row_idx = attr(row_open, "r")
                .and_then(|v| v.parse::<usize>().ok())
                .map(|r| r.saturating_sub(1))
                .unwrap_or(next_row);
            let inner = rcap.get(1).map(|m| m.as_str()).unwrap_or("");
            let mut row: Vec<String> = Vec::new();
            let mut next_col = 0usize;
            for ccap in cell_re.captures_iter(inner) {
                let attrs = ccap.get(1).map(|m| m.as_str()).unwrap_or("");
                let body = ccap.get(2).map(|m| m.as_str()).unwrap_or("");
                let cell_ref = attr(attrs, "r").unwrap_or_default();
                let letters: String = cell_ref.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
                let col = if letters.is_empty() {
                    next_col
                } else {
                    col_from_letters(&letters)
                };
                if let Some(sidx) = attr(attrs, "s").and_then(|v| v.parse::<usize>().ok()) {
                    if let Some(st) = sheet_styles.style_for(sidx) {
                        style_cells.push((row_idx, col, st));
                    }
                }
                let ctype = attr(attrs, "t").unwrap_or_default();
                let formula = f_re
                    .captures(body)
                    .map(|c| unescape_xml(&c[1]))
                    .filter(|s| !s.trim().is_empty());
                let value = if let Some(f) = formula {
                    format!("={}", f)
                } else if ctype == "s" {
                    v_re
                        .captures(body)
                        .and_then(|c| c[1].trim().parse::<usize>().ok())
                        .and_then(|i| shared.get(i).cloned())
                        .unwrap_or_default()
                } else if ctype == "inlineStr" {
                    let mut text = String::new();
                    if let Some(is) = is_re.captures(body) {
                        for tc in t_re.captures_iter(&is[1]) {
                            text.push_str(&unescape_xml(&tc[1]));
                        }
                    }
                    text
                } else if ctype == "str" {
                    v_re
                        .captures(body)
                        .map(|c| unescape_xml(&c[1]))
                        .unwrap_or_default()
                } else if ctype == "b" {
                    let raw = v_re.captures(body).map(|c| c[1].trim().to_string()).unwrap_or_default();
                    if raw == "1" { "TRUE".into() } else { "FALSE".into() }
                } else {
                    v_re
                        .captures(body)
                        .map(|c| unescape_xml(&c[1]))
                        .unwrap_or_default()
                };
                while row.len() < col {
                    row.push(String::new());
                }
                if row.len() == col {
                    row.push(value);
                } else {
                    row[col] = value;
                }
                next_col = col + 1;
            }
            while grid.len() <= row_idx {
                grid.push(Vec::new());
            }
            grid[row_idx] = row;
            next_row = row_idx + 1;
        }
        let mut sh = normalize_grid(grid, name);
        for (rr, cc, st) in style_cells {
            let r: i32 = if rr == 0 { -1 } else { (rr - 1) as i32 };
            let in_rows = r < 0 || (r as usize) < sh.rows.len();
            if cc < sh.headers.len() && in_rows {
                sh.styles.insert(format!("{},{}", r, cc), st);
            }
        }
        out.push(sh);
    }
    Ok(out)
}

// ── ODS ───────────────────────────────────────────────────────────────────

#[allow(dead_code)]
fn parse_ods(path: &Path) -> Result<Vec<SheetData>, String> {
    let file = File::open(path).map_err(|e| format!("cannot open workbook: {}", e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("invalid ods: {}", e))?;
    let xml = zip_text(&mut zip, "content.xml").ok_or_else(|| "missing content.xml".to_string())?;

    let table_re = Regex::new(r"(?s)<table:table\b([^>]*)>(.*?)</table:table>").unwrap();
    let row_re = Regex::new(r"(?s)<table:table-row\b([^>]*?)(?:/>|>(.*?)</table:table-row>)").unwrap();
    let cell_re =
        Regex::new(r"(?s)<table:table-cell\b([^>]*?)(?:/>|>(.*?)</table:table-cell>)").unwrap();
    let p_re = Regex::new(r"(?s)<text:p\b[^>]*>(.*?)</text:p>").unwrap();
    let s_re = Regex::new(r"(?s)<text:s\b[^>]*/>").unwrap();

    let mut out = Vec::new();
    for tcap in table_re.captures_iter(&xml) {
        let tattrs = tcap.get(1).map(|m| m.as_str()).unwrap_or("");
        let name = attr(tattrs, "table:name").unwrap_or_else(|| format!("Sheet {}", out.len() + 1));
        let tbody = tcap.get(2).map(|m| m.as_str()).unwrap_or("");
        let mut grid: Vec<Vec<String>> = Vec::new();
        for rcap in row_re.captures_iter(tbody) {
            let rattrs = rcap.get(1).map(|m| m.as_str()).unwrap_or("");
            let rbody = rcap.get(2).map(|m| m.as_str()).unwrap_or("");
            let repeat_rows = attr(rattrs, "table:number-rows-repeated")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 1000);
            let mut row: Vec<String> = Vec::new();
            for ccap in cell_re.captures_iter(rbody) {
                let cattrs = ccap.get(1).map(|m| m.as_str()).unwrap_or("");
                let cbody = ccap.get(2).map(|m| m.as_str()).unwrap_or("");
                let repeat = attr(cattrs, "table:number-columns-repeated")
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(1)
                    .clamp(1, 256);
                let mut text = String::new();
                let mut parts: Vec<String> = Vec::new();
                for p in p_re.captures_iter(cbody) {
                    let mut s = p[1].to_string();
                    s = s_re.replace_all(&s, " ").to_string();
                    parts.push(unescape_xml(&s));
                }
                if !parts.is_empty() {
                    text = parts.join("\n");
                }
                if text.is_empty() {
                    if let Some(v) = attr(cattrs, "office:value") {
                        text = v;
                    } else if let Some(v) = attr(cattrs, "office:boolean-value") {
                        text = if v == "true" { "TRUE".into() } else { "FALSE".into() };
                    } else if let Some(v) = attr(cattrs, "office:string-value") {
                        text = v;
                    }
                }
                for _ in 0..repeat {
                    row.push(text.clone());
                }
            }
            // Skip the huge trailing empty columns ODS pads rows with.
            while row.last().map(|s| s.is_empty()).unwrap_or(false) {
                row.pop();
            }
            for _ in 0..repeat_rows {
                grid.push(row.clone());
            }
        }
        out.push(normalize_grid(grid, name));
    }
    if out.is_empty() {
        return Err("spreadsheet has no tables".to_string());
    }
    Ok(out)
}

// ── XLS (OLE2 / BIFF8, best effort) ───────────────────────────────────────

fn read_u16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn read_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

struct Cfb {
    sector_size: usize,
    fat: Vec<u32>,
    mini_fat: Vec<u32>,
    mini_stream: Vec<u8>,
    mini_cutoff: usize,
}

fn read_chain(data: &[u8], sector_size: usize, start: u32, fat: &[u32], max: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cur = start;
    let mut guard = 0;
    while cur != 0xFFFF_FFFE && cur != 0xFFFF_FFFF && guard < max {
        guard += 1;
        let off = (cur as usize + 1) * sector_size;
        if off + sector_size > data.len() {
            break;
        }
        out.extend_from_slice(&data[off..off + sector_size]);
        cur = fat.get(cur as usize).copied().unwrap_or(0xFFFF_FFFE);
    }
    out
}

fn parse_cfb(data: &[u8]) -> Result<Cfb, String> {
    if data.len() < 512 || &data[0..8] != b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1" {
        return Err("not an OLE2 workbook".to_string());
    }
    let sector_size = 1usize << read_u16(data, 30);
    let mini_size = 1usize << read_u16(data, 32);
    let num_fat = read_u32(data, 44) as usize;
    let first_dir = read_u32(data, 48);
    let mini_cutoff = read_u32(data, 56) as usize;
    let first_mini_fat = read_u32(data, 60);
    let num_mini_fat = read_u32(data, 64) as usize;
    let first_difat = read_u32(data, 68);
    let num_difat = read_u32(data, 72) as usize;

    // DIFAT: header holds 109 FAT sector indexes, extra sectors chain more.
    let mut difat: Vec<u32> = (0..109)
        .map(|i| read_u32(data, 76 + i * 4))
        .filter(|&v| v != 0xFFFF_FFFF)
        .collect();
    let mut difat_sec = first_difat;
    let mut guard = 0;
    while difat_sec != 0xFFFF_FFFE && difat_sec != 0xFFFF_FFFF && guard < num_difat.min(1000) {
        guard += 1;
        let off = (difat_sec as usize + 1) * sector_size;
        if off + sector_size > data.len() {
            break;
        }
        let entries = sector_size / 4 - 1;
        for i in 0..entries {
            let v = read_u32(data, off + i * 4);
            if v != 0xFFFF_FFFF {
                difat.push(v);
            }
        }
        difat_sec = read_u32(data, off + entries * 4);
    }
    difat.truncate(num_fat);

    let mut fat: Vec<u32> = Vec::new();
    for sec in difat {
        let off = (sec as usize + 1) * sector_size;
        if off + sector_size > data.len() {
            break;
        }
        for i in 0..(sector_size / 4) {
            fat.push(read_u32(data, off + i * 4));
        }
    }

    let dir_data = read_chain(data, sector_size, first_dir, &fat, 4096);
    let mut entries: Vec<(String, u8, u32, u64)> = Vec::new();
    for chunk in dir_data.chunks(128) {
        if chunk.len() < 128 {
            break;
        }
        let name_len = read_u16(chunk, 64) as usize;
        let etype = chunk[66];
        let start = read_u32(chunk, 116);
        let size = read_u32(chunk, 120) as u64;
        let mut name = String::new();
        if name_len >= 2 && name_len <= 64 {
            let units: Vec<u16> = (0..(name_len / 2 - 1).min(31))
                .map(|i| read_u16(chunk, i * 2))
                .collect();
            name = String::from_utf16_lossy(&units);
        }
        entries.push((name, etype, start, size));
    }

    // Mini FAT.
    let mini_fat_data = read_chain(data, sector_size, first_mini_fat, &fat, num_mini_fat.max(1) + 8);
    let mut mini_fat: Vec<u32> = Vec::new();
    for i in 0..(mini_fat_data.len() / 4) {
        mini_fat.push(read_u32(&mini_fat_data, i * 4));
    }

    // Root entry's stream holds the mini stream.
    let root = entries
        .iter()
        .find(|(_, t, _, _)| *t == 5)
        .ok_or_else(|| "missing root directory entry".to_string())?;
    let root_start = root.2;
    let root_size = root.3 as usize;
    let mut mini_stream = read_chain(data, sector_size, root_start, &fat, 65536);
    mini_stream.truncate(root_size.min(mini_stream.len()));

    let _ = mini_size;
    Ok(Cfb {
        sector_size,
        fat,
        mini_fat,
        mini_stream,
        mini_cutoff,
    })
}

fn cfb_read_stream(data: &[u8], cfb: &Cfb, start: u32, size: usize) -> Vec<u8> {
    if size < cfb.mini_cutoff {
        // Mini stream: 64-byte chains indexed by the mini FAT.
        let mini_size = 64usize;
        let mut out = Vec::with_capacity(size);
        let mut cur = start;
        let mut guard = 0;
        while cur != 0xFFFF_FFFE && cur != 0xFFFF_FFFF && guard < 65536 {
            guard += 1;
            let off = cur as usize * mini_size;
            if off + mini_size > cfb.mini_stream.len() {
                break;
            }
            out.extend_from_slice(&cfb.mini_stream[off..off + mini_size]);
            cur = cfb.mini_fat.get(cur as usize).copied().unwrap_or(0xFFFF_FFFE);
        }
        out.truncate(size);
        out
    } else {
        let mut out = read_chain(data, cfb.sector_size, start, &cfb.fat, 1 << 20);
        out.truncate(size);
        out
    }
}

fn decode_rk(rk: u32) -> f64 {
    let v = if rk & 0x02 != 0 {
        (rk as i32 >> 2) as f64
    } else {
        f64::from_bits(((rk & 0xFFFF_FFFC) as u64) << 32)
    };
    if rk & 0x01 != 0 {
        v / 100.0
    } else {
        v
    }
}

fn read_biff_string(b: &[u8], o: &mut usize) -> String {
    // Unicode string: u16 char count, u8 flags, optional rich/ext counts.
    if *o + 3 > b.len() {
        return String::new();
    }
    let cch = read_u16(b, *o) as usize;
    let flags = b[*o + 2];
    *o += 3;
    let high = flags & 0x01 != 0;
    let rich = flags & 0x08 != 0;
    let ext = flags & 0x04 != 0;
    let mut runs = 0usize;
    if rich && *o + 2 <= b.len() {
        runs = read_u16(b, *o) as usize;
        *o += 2;
    }
    let mut ext_size = 0usize;
    if ext && *o + 4 <= b.len() {
        ext_size = read_u32(b, *o) as usize;
        *o += 4;
    }
    let byte_len = if high { cch * 2 } else { cch };
    if *o + byte_len > b.len() {
        let take = b.len().saturating_sub(*o);
        let s = if high {
            let units: Vec<u16> = (0..take / 2).map(|i| read_u16(b, *o + i * 2)).collect();
            String::from_utf16_lossy(&units)
        } else {
            String::from_utf8_lossy(&b[*o..*o + take]).to_string()
        };
        *o = b.len();
        return s;
    }
    let s = if high {
        let units: Vec<u16> = (0..cch).map(|i| read_u16(b, *o + i * 2)).collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(&b[*o..*o + cch]).to_string()
    };
    *o += byte_len + runs * 4 + ext_size;
    s
}

struct SegReader<'a> {
    segs: &'a [Vec<u8>],
    si: usize,
    pos: usize,
}

impl<'a> SegReader<'a> {
    fn normalize(&mut self) {
        while self.si < self.segs.len() && self.pos >= self.segs[self.si].len() {
            self.si += 1;
            self.pos = 0;
        }
    }
    fn read_u8(&mut self) -> Option<u8> {
        self.normalize();
        let seg = self.segs.get(self.si)?;
        let v = *seg.get(self.pos)?;
        self.pos += 1;
        Some(v)
    }
    fn read_u16(&mut self) -> Option<u16> {
        let a = self.read_u8()? as u16;
        let b = self.read_u8()? as u16;
        Some(a | (b << 8))
    }
    fn read_u32(&mut self) -> Option<u32> {
        let a = self.read_u16()? as u32;
        let b = self.read_u16()? as u32;
        Some(a | (b << 16))
    }
    fn skip(&mut self, mut n: usize) {
        while n > 0 {
            self.normalize();
            if self.si >= self.segs.len() {
                break;
            }
            let avail = self.segs[self.si].len() - self.pos;
            let take = avail.min(n);
            self.pos += take;
            n -= take;
        }
    }
}

/// Parse the BIFF8 shared string table across its CONTINUE segments.
fn parse_sst_segments(segments: &[Vec<u8>]) -> Vec<String> {
    let mut out = Vec::new();
    if segments.is_empty() {
        return out;
    }
    let mut r = SegReader {
        segs: segments,
        si: 0,
        pos: 0,
    };
    let _total = r.read_u32().unwrap_or(0);
    let unique = r.read_u32().unwrap_or(0) as usize;
    for _ in 0..unique.min(1_000_000) {
        let Some(cch) = r.read_u16() else { break };
        let Some(flags) = r.read_u8() else { break };
        let mut unicode = flags & 0x01 != 0;
        let rich = flags & 0x08 != 0;
        let ext = flags & 0x04 != 0;
        let runs = if rich {
            r.read_u16().unwrap_or(0) as usize
        } else {
            0
        };
        let ext_size = if ext {
            r.read_u32().unwrap_or(0) as usize
        } else {
            0
        };
        let mut units: Vec<u16> = Vec::with_capacity(cch as usize);
        let mut remaining = cch as usize;
        while remaining > 0 {
            if r.si >= r.segs.len() {
                break;
            }
            if r.pos >= r.segs[r.si].len() {
                r.si += 1;
                r.pos = 0;
                if r.si >= r.segs.len() {
                    break;
                }
                // Continued character data starts with a fresh option byte.
                let Some(f) = r.read_u8() else { break };
                unicode = f & 0x01 != 0;
                continue;
            }
            let seg_len = r.segs[r.si].len();
            let avail = seg_len - r.pos;
            let char_bytes = if unicode { 2 } else { 1 };
            let can = (avail / char_bytes).min(remaining);
            if can == 0 {
                // Odd trailing byte; continue in the next segment.
                r.si += 1;
                r.pos = 0;
                if r.si < r.segs.len() {
                    if let Some(f) = r.read_u8() {
                        unicode = f & 0x01 != 0;
                    }
                }
                continue;
            }
            let seg = &r.segs[r.si];
            for i in 0..can {
                if unicode {
                    units.push(read_u16(seg, r.pos + i * 2));
                } else {
                    units.push(seg[r.pos + i] as u16);
                }
            }
            r.pos += can * char_bytes;
            remaining -= can;
        }
        out.push(String::from_utf16_lossy(&units));
        r.skip(runs * 4 + ext_size);
    }
    out
}

/// Load an `.xls`: real OLE2/BIFF workbooks use `parse_xls`, while the many
/// "xls" files exported as XLSX, HTML tables or plain text are handled too.
fn load_xls_any(path: &Path) -> Result<Vec<SheetData>, String> {
    let data = std::fs::read(path).map_err(|e| format!("cannot read workbook: {}", e))?;
    if data.len() >= 8 && &data[0..8] == b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1" {
        return parse_xls(path);
    }
    if data.starts_with(b"PK\x03\x04") {
        return parse_xlsx(path);
    }
    let text = String::from_utf8_lossy(&data);
    let lower = text.to_ascii_lowercase();
    if lower.contains("<table") && (lower.contains("<tr") || lower.contains("<td")) {
        return parse_html_tables(&text);
    }
    let sheet = load_text_sheet(path, None, None)?;
    Ok(vec![SheetData {
        name: path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Sheet1".to_string()),
        headers: sheet.headers,
        rows: sheet.rows,
        styles: HashMap::new(),
    }])
}

fn parse_html_tables(text: &str) -> Result<Vec<SheetData>, String> {
    let row_re = Regex::new(r"(?is)<tr\b[^>]*>(.*?)</tr>").unwrap();
    let cell_re = Regex::new(r"(?is)<t[dh]\b[^>]*>(.*?)</t[dh]>").unwrap();
    let tag_re = Regex::new(r"(?is)<[^>]+>").unwrap();
    let mut grid: Vec<Vec<String>> = Vec::new();
    for rcap in row_re.captures_iter(text) {
        let inner = rcap.get(1).map(|m| m.as_str()).unwrap_or("");
        let mut row = Vec::new();
        for ccap in cell_re.captures_iter(inner) {
            let raw = ccap.get(1).map(|m| m.as_str()).unwrap_or("");
            let clean = tag_re.replace_all(raw, " ");
            let clean = unescape_xml(&clean);
            row.push(clean.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        if !row.is_empty() {
            grid.push(row);
        }
    }
    if grid.is_empty() {
        return Err("no table rows found in .xls".to_string());
    }
    Ok(vec![normalize_grid(grid, "Sheet1".to_string())])
}

fn parse_xls(path: &Path) -> Result<Vec<SheetData>, String> {
    let data = std::fs::read(path).map_err(|e| format!("cannot read workbook: {}", e))?;
    let cfb = parse_cfb(&data)?;

    // Locate the Workbook/Book stream in the directory.
    let sector_size = cfb.sector_size;
    let first_dir = read_u32(&data, 48);
    let dir_data = read_chain(&data, sector_size, first_dir, &cfb.fat, 4096);
    let mut wb_start = None;
    let mut wb_size = 0usize;
    for chunk in dir_data.chunks(128) {
        if chunk.len() < 128 {
            break;
        }
        let name_len = read_u16(chunk, 64) as usize;
        if name_len < 2 || name_len > 64 {
            continue;
        }
        let units: Vec<u16> = (0..(name_len / 2 - 1).min(31))
            .map(|i| read_u16(chunk, i * 2))
            .collect();
        let name = String::from_utf16_lossy(&units);
        if name.eq_ignore_ascii_case("Workbook") || name.eq_ignore_ascii_case("Book") {
            wb_start = Some(read_u32(chunk, 116));
            wb_size = read_u32(chunk, 120) as usize;
            break;
        }
    }
    let Some(wb_start) = wb_start else {
        return Err("Workbook stream not found in .xls".to_string());
    };
    let stream = cfb_read_stream(&data, &cfb, wb_start, wb_size);
    // BIFF5/BIFF7 (Excel 5/95) uses 8-bit strings and a slightly different
    // BOUNDSHEET layout than BIFF8.
    let biff5 = stream.len() >= 6 && read_u16(&stream, 0) == 0x0809 && read_u16(&stream, 4) < 0x0600;

    // Collect BIFF records.
    let mut pos = 0usize;
    let mut sst: Vec<String> = Vec::new();
    let mut boundsheets: Vec<(String, usize)> = Vec::new();
    while pos + 4 <= stream.len() {
        let id = read_u16(&stream, pos);
        let len = read_u16(&stream, pos + 2) as usize;
        pos += 4;
        if pos + len > stream.len() {
            break;
        }
        let rec = &stream[pos..pos + len];
        match id {
            0x0085 => {
                // BOUNDSHEET
                if rec.len() >= 8 {
                    let offset = read_u32(rec, 0) as usize;
                    let cch = rec[6] as usize;
                    let name = if biff5 {
                        String::from_utf8_lossy(&rec[7..(7 + cch).min(rec.len())]).to_string()
                    } else {
                        let flags = rec[7];
                        if flags & 0x01 != 0 {
                            let units: Vec<u16> = (0..cch.min((rec.len() - 8) / 2))
                                .map(|i| read_u16(rec, 8 + i * 2))
                                .collect();
                            String::from_utf16_lossy(&units)
                        } else {
                            String::from_utf8_lossy(&rec[8..(8 + cch).min(rec.len())]).to_string()
                        }
                    };
                    boundsheets.push((name, offset));
                }
            }
            0x00FC => {
                // SST + CONTINUE records (each segment kept separately so
                // continued strings keep their compression flag byte).
                let mut segments: Vec<Vec<u8>> = vec![rec.to_vec()];
                let mut p2 = pos + len;
                while p2 + 4 <= stream.len() {
                    let id2 = read_u16(&stream, p2);
                    let len2 = read_u16(&stream, p2 + 2) as usize;
                    if id2 != 0x003C || p2 + 4 + len2 > stream.len() {
                        break;
                    }
                    segments.push(stream[p2 + 4..p2 + 4 + len2].to_vec());
                    p2 += 4 + len2;
                }
                pos = p2;
                sst = parse_sst_segments(&segments);
                continue;
            }
            0x002F => {
                return Err("encrypted .xls workbooks are not supported".to_string());
            }
            _ => {}
        }
        pos += len;
    }
    if boundsheets.is_empty() {
        boundsheets.push(("Sheet1".to_string(), 0));
    }

    let mut out = Vec::new();
    for (name, offset) in boundsheets {
        let mut grid: Vec<Vec<String>> = Vec::new();
        let mut p = offset;
        let mut pending_formula: Option<(usize, usize)> = None;
        while p + 4 <= stream.len() {
            let id = read_u16(&stream, p);
            let len = read_u16(&stream, p + 2) as usize;
            p += 4;
            if p + len > stream.len() {
                break;
            }
            let rec = &stream[p..p + len];
            p += len;
            if id == 0x000A {
                break; // EOF
            }
            let put = |row: usize, col: usize, val: String, grid: &mut Vec<Vec<String>>| {
                while grid.len() <= row {
                    grid.push(Vec::new());
                }
                let r = &mut grid[row];
                while r.len() <= col {
                    r.push(String::new());
                }
                r[col] = val;
            };
            match id {
                0x00FD if rec.len() >= 10 => {
                    // LABELSST
                    let row = read_u16(rec, 0) as usize;
                    let col = read_u16(rec, 2) as usize;
                    let idx = read_u32(rec, 6) as usize;
                    let val = sst.get(idx).cloned().unwrap_or_default();
                    put(row, col, val, &mut grid);
                }
                0x0204 if rec.len() >= 8 => {
                    // LABEL
                    let row = read_u16(rec, 0) as usize;
                    let col = read_u16(rec, 2) as usize;
                    let val = if biff5 {
                        let cch = read_u16(rec, 6) as usize;
                        String::from_utf8_lossy(&rec[8..(8 + cch).min(rec.len())]).to_string()
                    } else {
                        let mut o = 6usize;
                        read_biff_string(rec, &mut o)
                    };
                    put(row, col, val, &mut grid);
                }
                0x00D6 if rec.len() >= 8 => {
                    // RSTRING (BIFF5 rich label; take the plain text)
                    let row = read_u16(rec, 0) as usize;
                    let col = read_u16(rec, 2) as usize;
                    let val = if biff5 {
                        let cch = read_u16(rec, 6) as usize;
                        String::from_utf8_lossy(&rec[8..(8 + cch).min(rec.len())]).to_string()
                    } else {
                        let mut o = 6usize;
                        read_biff_string(rec, &mut o)
                    };
                    put(row, col, val, &mut grid);
                }
                0x0203 if rec.len() >= 14 => {
                    // NUMBER
                    let row = read_u16(rec, 0) as usize;
                    let col = read_u16(rec, 2) as usize;
                    let v = f64::from_le_bytes(rec[6..14].try_into().unwrap_or([0; 8]));
                    put(row, col, format_num(v), &mut grid);
                }
                0x027E if rec.len() >= 10 => {
                    // RK
                    let row = read_u16(rec, 0) as usize;
                    let col = read_u16(rec, 2) as usize;
                    let rk = read_u32(rec, 6);
                    put(row, col, format_num(decode_rk(rk)), &mut grid);
                }
                0x00BD if rec.len() >= 6 => {
                    // MULRK
                    let row = read_u16(rec, 0) as usize;
                    let first_col = read_u16(rec, 2) as usize;
                    let count = (rec.len() - 6) / 6;
                    for i in 0..count {
                        let rk = read_u32(rec, 4 + i * 6 + 2);
                        put(row, first_col + i, format_num(decode_rk(rk)), &mut grid);
                    }
                }
                0x0006 if rec.len() >= 14 => {
                    // FORMULA (cached result only)
                    let row = read_u16(rec, 0) as usize;
                    let col = read_u16(rec, 2) as usize;
                    if rec[12] == 0xFF && rec[13] == 0xFF {
                        match rec[6] {
                            0 => pending_formula = Some((row, col)),
                            1 => put(row, col, if rec[8] != 0 { "TRUE".into() } else { "FALSE".into() }, &mut grid),
                            2 => put(row, col, "#ERR".into(), &mut grid),
                            _ => {}
                        }
                    } else {
                        let v = f64::from_le_bytes(rec[6..14].try_into().unwrap_or([0; 8]));
                        put(row, col, format_num(v), &mut grid);
                    }
                }
                0x0207 => {
                    // STRING: cached string result of the previous FORMULA
                    if let Some((row, col)) = pending_formula.take() {
                        let mut o = 0usize;
                        let val = read_biff_string(rec, &mut o);
                        put(row, col, val, &mut grid);
                    }
                }
                0x0205 if rec.len() >= 8 => {
                    // BOOLERR
                    let row = read_u16(rec, 0) as usize;
                    let col = read_u16(rec, 2) as usize;
                    let val = if rec[6] == 0 {
                        if rec[7] != 0 { "TRUE".into() } else { "FALSE".into() }
                    } else {
                        "#ERR".into()
                    };
                    put(row, col, val, &mut grid);
                }
                _ => {}
            }
        }
        out.push(normalize_grid(grid, name));
    }
    Ok(out)
}

/// Serialize a sheet to the given editable text format.
pub fn serialize_sheet(format: &str, headers: &[String], rows: &[Vec<String>]) -> Result<String, String> {
    match format {
        "csv" => Ok(to_delimited(headers, rows, ',')),
        "tsv" => Ok(to_delimited(headers, rows, '\t')),
        "json" => {
            let mut out = String::from("[");
            for (ri, row) in rows.iter().enumerate() {
                if ri > 0 {
                    out.push(',');
                }
                out.push('{');
                for (ci, h) in headers.iter().enumerate() {
                    if ci > 0 {
                        out.push(',');
                    }
                    out.push_str(&json_str(h));
                    out.push(':');
                    out.push_str(&json_str(row.get(ci).map(|s| s.as_str()).unwrap_or("")));
                }
                out.push('}');
            }
            out.push(']');
            Ok(out)
        }
        "jsonl" | "ndjson" => {
            let mut lines = Vec::new();
            for row in rows {
                let mut obj = String::from("{");
                for (ci, h) in headers.iter().enumerate() {
                    if ci > 0 {
                        obj.push(',');
                    }
                    obj.push_str(&json_str(h));
                    obj.push(':');
                    obj.push_str(&json_str(row.get(ci).map(|s| s.as_str()).unwrap_or("")));
                }
                obj.push('}');
                lines.push(obj);
            }
            Ok(lines.join("\n"))
        }
        _ => Err(format!("{} is not editable", format)),
    }
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {
                out.push_str(&format!("&#x{:X};", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn col_letters(mut i: usize) -> String {
    let mut s = String::new();
    i += 1;
    while i > 0 {
        let m = (i - 1) % 26;
        s.insert(0, (b'A' + m as u8) as char);
        i = (i - 1) / 26;
    }
    s
}

fn numeric_cell(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    // Keep leading-zero identifiers (e.g. "001") as text.
    let digits = t.strip_prefix('-').unwrap_or(t);
    if digits.len() > 1 && digits.starts_with('0') && !digits.starts_with("0.") {
        return None;
    }
    let v = t.parse::<f64>().ok()?;
    if v.is_finite() {
        Some(v)
    } else {
        None
    }
}

/// Serialize a whole workbook (one or more sheets) for `format`.
/// Text formats use the first sheet; `.xlsx` and `.xls` write real binary
/// workbooks so they can be opened in Excel again.
pub fn serialize_workbook(format: &str, sheets: &[SheetData]) -> Result<Vec<u8>, String> {
    let empty = SheetData {
        name: "Sheet1".to_string(),
        headers: Vec::new(),
        rows: Vec::new(),
        styles: HashMap::new(),
    };
    let first = sheets.first().unwrap_or(&empty);
    match format {
        "csv" | "tsv" | "json" => {
            serialize_sheet(format, &first.headers, &first.rows).map(|s| s.into_bytes())
        }
        "xlsx" => write_xlsx(sheets),
        "xls" => write_xls(sheets),
        _ => Err(format!("{} is not editable", format)),
    }
}

fn hex_to_argb(hex: &str) -> Option<String> {
    let h = hex.trim().trim_start_matches('#');
    let six = if h.len() == 6 {
        h
    } else if h.len() == 8 {
        &h[2..]
    } else {
        return None;
    };
    if !six.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("FF{}", six.to_ascii_uppercase()))
}

fn fmt_xml_num(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

struct XlsxStylesOut {
    fonts: Vec<String>,
    fills: Vec<String>,
    xfs: Vec<String>,
    index: HashMap<String, usize>,
    font_index: HashMap<String, usize>,
    fill_index: HashMap<String, usize>,
}

impl XlsxStylesOut {
    fn new() -> Self {
        let base_font = "<font><sz val=\"11\"/><name val=\"Calibri\"/></font>".to_string();
        let fills = vec![
            "<fill><patternFill patternType=\"none\"/></fill>".to_string(),
            "<fill><patternFill patternType=\"gray125\"/></fill>".to_string(),
        ];
        let mut font_index = HashMap::new();
        font_index.insert(base_font.clone(), 0);
        let mut fill_index = HashMap::new();
        fill_index.insert(fills[0].clone(), 0);
        fill_index.insert(fills[1].clone(), 1);
        Self {
            fonts: vec![base_font],
            fills,
            xfs: vec!["<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>".to_string()],
            index: HashMap::new(),
            font_index,
            fill_index,
        }
    }

    fn xf_for(&mut self, st: &JsonValue) -> usize {
        let canon = st.to_string();
        if let Some(i) = self.index.get(&canon) {
            return *i;
        }
        let b = st.get("b").and_then(|v| v.as_bool()).unwrap_or(false);
        let italic = st.get("i").and_then(|v| v.as_bool()).unwrap_or(false);
        let under = st.get("u").and_then(|v| v.as_bool()).unwrap_or(false);
        let sz = st.get("sz").and_then(|v| v.as_f64()).unwrap_or(11.0);
        let fg = st
            .get("fg")
            .and_then(|v| v.as_str())
            .and_then(hex_to_argb);
        let bg = st
            .get("bg")
            .and_then(|v| v.as_str())
            .and_then(hex_to_argb);
        let align = st
            .get("align")
            .and_then(|v| v.as_str())
            .filter(|a| matches!(*a, "left" | "center" | "right"));
        let mut font_xml = String::from("<font>");
        if b {
            font_xml.push_str("<b/>");
        }
        if italic {
            font_xml.push_str("<i/>");
        }
        if under {
            font_xml.push_str("<u/>");
        }
        font_xml.push_str(&format!("<sz val=\"{}\"/>", fmt_xml_num(sz)));
        if let Some(ref c) = fg {
            font_xml.push_str(&format!("<color rgb=\"{}\"/>", c));
        }
        font_xml.push_str("<name val=\"Calibri\"/></font>");
        let fid = if let Some(i) = self.font_index.get(&font_xml) {
            *i
        } else {
            let idx = self.fonts.len();
            self.fonts.push(font_xml.clone());
            self.font_index.insert(font_xml, idx);
            idx
        };
        let fill_xml = bg.as_ref().map(|c| {
            format!(
                "<fill><patternFill patternType=\"solid\"><fgColor rgb=\"{}\"/><bgColor indexed=\"64\"/></patternFill></fill>",
                c
            )
        });
        let gid = if let Some(f) = fill_xml {
            if let Some(i) = self.fill_index.get(&f) {
                *i
            } else {
                let idx = self.fills.len();
                self.fills.push(f.clone());
                self.fill_index.insert(f, idx);
                idx
            }
        } else {
            0
        };
        let mut xf = format!(
            "<xf numFmtId=\"0\" fontId=\"{}\" fillId=\"{}\" borderId=\"0\" xfId=\"0\"",
            fid, gid
        );
        if fid != 0 {
            xf.push_str(" applyFont=\"1\"");
        }
        if gid != 0 {
            xf.push_str(" applyFill=\"1\"");
        }
        if let Some(a) = align {
            xf.push_str(&format!(
                " applyAlignment=\"1\"><alignment horizontal=\"{}\"/></xf>",
                a
            ));
        } else {
            xf.push_str("/>");
        }
        let idx = self.xfs.len();
        self.xfs.push(xf);
        self.index.insert(canon, idx);
        idx
    }

    fn to_xml(&self) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
<fonts count=\"{}\">{}</fonts>\
<fills count=\"{}\">{}</fills>\
<borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\
<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
<cellXfs count=\"{}\">{}</cellXfs>\
<cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles>\
<dxfs count=\"0\"/></styleSheet>",
            self.fonts.len(),
            self.fonts.join(""),
            self.fills.len(),
            self.fills.join(""),
            self.xfs.len(),
            self.xfs.join("")
        )
    }
}

fn write_xlsx(sheets: &[SheetData]) -> Result<Vec<u8>, String> {
    let sheets: Vec<SheetData> = if sheets.is_empty() {
        vec![SheetData {
            name: "Sheet1".to_string(),
            headers: Vec::new(),
            rows: Vec::new(),
            styles: HashMap::new(),
        }]
    } else {
        sheets.to_vec()
    };
    let mut cursor = std::io::Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut cursor);
        let opt = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        let mut ct = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>",
        );
        for i in 1..=sheets.len() {
            ct.push_str(&format!(
                "<Override PartName=\"/xl/worksheets/sheet{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>",
                i
            ));
        }
        ct.push_str("</Types>");
        zw.start_file("[Content_Types].xml", opt).map_err(|e| e.to_string())?;
        zw.write_all(ct.as_bytes()).map_err(|e| e.to_string())?;

        let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
</Relationships>";
        zw.start_file("_rels/.rels", opt).map_err(|e| e.to_string())?;
        zw.write_all(rels.as_bytes()).map_err(|e| e.to_string())?;

        let mut wb = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets>",
        );
        let mut wb_rels = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
        );
        for (i, s) in sheets.iter().enumerate() {
            let name = if s.name.trim().is_empty() {
                format!("Sheet{}", i + 1)
            } else {
                s.name.clone()
            };
            wb.push_str(&format!(
                "<sheet name=\"{}\" sheetId=\"{}\" r:id=\"rId{}\"/>",
                xml_escape(&name),
                i + 1,
                i + 1
            ));
            wb_rels.push_str(&format!(
                "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{}.xml\"/>",
                i + 1,
                i + 1
            ));
        }
        wb.push_str("</sheets></workbook>");
        wb_rels.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\
</Relationships>",
            sheets.len() + 1
        ));
        zw.start_file("xl/workbook.xml", opt).map_err(|e| e.to_string())?;
        zw.write_all(wb.as_bytes()).map_err(|e| e.to_string())?;
        zw.start_file("xl/_rels/workbook.xml.rels", opt)
            .map_err(|e| e.to_string())?;
        zw.write_all(wb_rels.as_bytes()).map_err(|e| e.to_string())?;

        let mut out_styles = XlsxStylesOut::new();
        let mut sheet_xfs: Vec<HashMap<String, usize>> = Vec::with_capacity(sheets.len());
        for s in &sheets {
            let mut m = HashMap::new();
            for (k, v) in &s.styles {
                if v.as_object().map(|o| !o.is_empty()).unwrap_or(false) {
                    m.insert(k.clone(), out_styles.xf_for(v));
                }
            }
            sheet_xfs.push(m);
        }
        let styles = out_styles.to_xml();
        zw.start_file("xl/styles.xml", opt).map_err(|e| e.to_string())?;
        zw.write_all(styles.as_bytes()).map_err(|e| e.to_string())?;

        for (i, s) in sheets.iter().enumerate() {
            let mut xml = String::from(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>",
            );
            let xfs = &sheet_xfs[i];
            let mut styled_max_col: HashMap<i32, usize> = HashMap::new();
            let mut max_style_row_raw: usize = 0;
            for k in xfs.keys() {
                let parts: Vec<&str> = k.split(',').collect();
                if parts.len() != 2 {
                    continue;
                }
                let (Ok(r), Ok(c)) = (parts[0].parse::<i32>(), parts[1].parse::<usize>()) else {
                    continue;
                };
                if c >= *styled_max_col.get(&r).unwrap_or(&0) {
                    styled_max_col.insert(r, c + 1);
                }
                let raw = if r < 0 { 0usize } else { (r + 1) as usize };
                if raw > max_style_row_raw {
                    max_style_row_raw = raw;
                }
            }
            let mut all_rows: Vec<&Vec<String>> = Vec::new();
            all_rows.push(&s.headers);
            all_rows.extend(s.rows.iter());
            let total_rows = all_rows.len().max(max_style_row_raw + 1);
            let empty_row: Vec<String> = Vec::new();
            for ri in 0..total_rows {
                let r_int: i32 = if ri == 0 { -1 } else { (ri - 1) as i32 };
                let rnum = ri + 1;
                let row: &Vec<String> = if ri < all_rows.len() { all_rows[ri] } else { &empty_row };
                let width = row
                    .len()
                    .max(s.headers.len())
                    .max(styled_max_col.get(&r_int).copied().unwrap_or(0));
                let mut cells_xml = String::new();
                for ci in 0..width {
                    let val = row.get(ci).map(|s| s.as_str()).unwrap_or("");
                    let sidx = xfs.get(&format!("{},{}", r_int, ci)).copied();
                    if val.is_empty() && sidx.is_none() {
                        continue;
                    }
                    let cell_ref = format!("{}{}", col_letters(ci), rnum);
                    let sattr = sidx.map(|n| format!(" s=\"{}\"", n)).unwrap_or_default();
                    if val.is_empty() {
                        cells_xml.push_str(&format!("<c r=\"{}\"{} />", cell_ref, sattr));
                    } else if let Some(rest) = val.trim().strip_prefix('=') {
                        cells_xml.push_str(&format!(
                            "<c r=\"{}\"{}><f>{}</f></c>",
                            cell_ref,
                            sattr,
                            xml_escape(rest)
                        ));
                    } else if let Some(n) = numeric_cell(val) {
                        cells_xml.push_str(&format!(
                            "<c r=\"{}\"{}><v>{}</v></c>",
                            cell_ref,
                            sattr,
                            format_num(n)
                        ));
                    } else {
                        cells_xml.push_str(&format!(
                            "<c r=\"{}\"{} t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                            cell_ref,
                            sattr,
                            xml_escape(val)
                        ));
                    }
                }
                if !cells_xml.is_empty() {
                    xml.push_str(&format!("<row r=\"{}\">{}</row>", rnum, cells_xml));
                }
            }
            xml.push_str("</sheetData></worksheet>");
            zw.start_file(format!("xl/worksheets/sheet{}.xml", i + 1), opt)
                .map_err(|e| e.to_string())?;
            zw.write_all(xml.as_bytes()).map_err(|e| e.to_string())?;
        }
        zw.finish().map_err(|e| e.to_string())?;
    }
    Ok(cursor.into_inner())
}

fn biff_rec(id: u16, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 4);
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    out.extend_from_slice(payload);
    out
}

fn biff8_bof(dt: u16) -> Vec<u8> {
    let mut p = Vec::with_capacity(16);
    p.extend_from_slice(&0x0600u16.to_le_bytes()); // version BIFF8
    p.extend_from_slice(&dt.to_le_bytes());
    p.extend_from_slice(&0x0DBBu16.to_le_bytes());
    p.extend_from_slice(&0x07CCu16.to_le_bytes());
    p.extend_from_slice(&0u32.to_le_bytes());
    p.extend_from_slice(&0u32.to_le_bytes());
    biff_rec(0x0809, &p)
}

fn biff8_string(s: &str) -> Vec<u8> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let unicode = units.iter().any(|&u| u > 0xFF);
    let mut out = Vec::new();
    out.extend_from_slice(&(units.len() as u16).to_le_bytes());
    if unicode {
        out.push(0x01);
        for u in units {
            out.extend_from_slice(&u.to_le_bytes());
        }
    } else {
        out.push(0x00);
        for u in units {
            out.push(u as u8);
        }
    }
    out
}

fn write_xls(sheets: &[SheetData]) -> Result<Vec<u8>, String> {
    let sheets: Vec<SheetData> = if sheets.is_empty() {
        vec![SheetData {
            name: "Sheet1".to_string(),
            headers: Vec::new(),
            rows: Vec::new(),
            styles: HashMap::new(),
        }]
    } else {
        sheets.to_vec()
    };
    let mut sheet_streams: Vec<Vec<u8>> = Vec::new();
    for s in &sheets {
        let mut b = Vec::new();
        b.extend_from_slice(&biff8_bof(0x0010));
        let mut all_rows: Vec<&Vec<String>> = Vec::new();
        all_rows.push(&s.headers);
        all_rows.extend(s.rows.iter());
        let nrows = all_rows.len();
        let ncols = all_rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut dim = Vec::new();
        dim.extend_from_slice(&0u32.to_le_bytes());
        dim.extend_from_slice(&(nrows as u32).to_le_bytes());
        dim.extend_from_slice(&0u16.to_le_bytes());
        dim.extend_from_slice(&(ncols as u16).to_le_bytes());
        dim.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&biff_rec(0x0200, &dim));
        for (ri, row) in all_rows.iter().enumerate() {
            for (ci, val) in row.iter().enumerate() {
                if val.is_empty() {
                    continue;
                }
                let row_u16 = ri as u16;
                let col_u16 = ci as u16;
                if let Some(n) = numeric_cell(val) {
                    let mut p = Vec::with_capacity(14);
                    p.extend_from_slice(&row_u16.to_le_bytes());
                    p.extend_from_slice(&col_u16.to_le_bytes());
                    p.extend_from_slice(&0u16.to_le_bytes());
                    p.extend_from_slice(&n.to_le_bytes());
                    b.extend_from_slice(&biff_rec(0x0203, &p));
                } else {
                    let mut p = Vec::new();
                    p.extend_from_slice(&row_u16.to_le_bytes());
                    p.extend_from_slice(&col_u16.to_le_bytes());
                    p.extend_from_slice(&0u16.to_le_bytes());
                    p.extend_from_slice(&biff8_string(val));
                    b.extend_from_slice(&biff_rec(0x0204, &p));
                }
            }
        }
        b.extend_from_slice(&biff_rec(0x000A, &[]));
        sheet_streams.push(b);
    }

    // Build globals with BOUNDSHEET offsets pointing at each sheet BOF.
    let names: Vec<String> = sheets
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let mut n = if s.name.trim().is_empty() {
                format!("Sheet{}", i + 1)
            } else {
                s.name.clone()
            };
            if n.chars().count() > 31 {
                n = n.chars().take(31).collect();
            }
            n
        })
        .collect();
    let bs_len: Vec<usize> = names
        .iter()
        .map(|n| {
            let cch = n.encode_utf16().count();
            // record header + offset(4) + grbit(2) + cch(1) + flags(1) + UTF-16 name
            4 + 8 + cch * 2
        })
        .collect();
    let globals_head = 20 + 6; // BOF + CODEPAGE
    let globals_tail = 4; // EOF
    let mut offset = globals_head + bs_len.iter().sum::<usize>() + globals_tail;
    let mut offsets = Vec::new();
    for len in &bs_len {
        offsets.push(offset as u32);
        offset += *len;
    }
    let mut stream = Vec::new();
    stream.extend_from_slice(&biff8_bof(0x0005));
    stream.extend_from_slice(&biff_rec(0x0042, &0x04B0u16.to_le_bytes()));
    for (i, name) in names.iter().enumerate() {
        let mut p = Vec::new();
        p.extend_from_slice(&offsets[i].to_le_bytes());
        p.extend_from_slice(&0u16.to_le_bytes());
        let units: Vec<u16> = name.encode_utf16().collect();
        p.push(units.len() as u8);
        p.push(0x01); // UTF-16LE name
        for u in units {
            p.extend_from_slice(&u.to_le_bytes());
        }
        stream.extend_from_slice(&biff_rec(0x0085, &p));
    }
    stream.extend_from_slice(&biff_rec(0x000A, &[]));
    for s in &sheet_streams {
        stream.extend_from_slice(s);
    }
    Ok(build_cfb(&stream))
}

/// Minimal OLE2 / CFB container with a single "Workbook" stream stored in
/// regular FAT sectors (padded to 4096 bytes so no mini stream is needed).
fn build_cfb(stream: &[u8]) -> Vec<u8> {
    let sec = 512usize;
    let mut data = stream.to_vec();
    if data.len() < 4096 {
        data.resize(4096, 0);
    }
    let data_sectors = (data.len() + sec - 1) / sec;
    let mut n_fat = 1usize;
    loop {
        let total = n_fat + 1 + data_sectors;
        let need = (total + 127) / 128;
        if need <= n_fat {
            break;
        }
        n_fat = need;
    }
    let dir_sec = n_fat as u32;
    let data_start = n_fat + 1;
    let mut fat = vec![0xFFFF_FFFFu32; n_fat * 128];
    for i in 0..n_fat {
        fat[i] = 0xFFFF_FFFD;
    }
    fat[dir_sec as usize] = 0xFFFF_FFFE;
    for k in 0..data_sectors {
        let idx = data_start + k;
        fat[idx] = if k + 1 < data_sectors {
            (idx + 1) as u32
        } else {
            0xFFFF_FFFE
        };
    }
    let mut out = Vec::new();
    // Header (512 bytes)
    let mut hdr = vec![0u8; 512];
    hdr[0..8].copy_from_slice(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1");
    hdr[24..26].copy_from_slice(&0x003Eu16.to_le_bytes());
    hdr[26..28].copy_from_slice(&0x0003u16.to_le_bytes());
    hdr[28..30].copy_from_slice(&0xFFFEu16.to_le_bytes());
    hdr[30..32].copy_from_slice(&9u16.to_le_bytes());
    hdr[32..34].copy_from_slice(&6u16.to_le_bytes());
    hdr[44..48].copy_from_slice(&(n_fat as u32).to_le_bytes());
    hdr[48..52].copy_from_slice(&dir_sec.to_le_bytes());
    hdr[56..60].copy_from_slice(&4096u32.to_le_bytes());
    hdr[60..64].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
    hdr[64..68].copy_from_slice(&0u32.to_le_bytes());
    hdr[68..72].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
    hdr[72..76].copy_from_slice(&0u32.to_le_bytes());
    for i in 0..109 {
        let v = if i < n_fat {
            i as u32
        } else {
            0xFFFF_FFFFu32
        };
        hdr[76 + i * 4..80 + i * 4].copy_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&hdr);
    // FAT sectors
    for chunk in fat.chunks(128) {
        let mut s = Vec::with_capacity(sec);
        for v in chunk {
            s.extend_from_slice(&v.to_le_bytes());
        }
        s.resize(sec, 0xFF);
        out.extend_from_slice(&s);
    }
    // Directory sector: Root Entry + Workbook + 2 empty entries.
    let mut dir = vec![0u8; sec];
    let write_entry = |dir: &mut [u8], off: usize, name: &str, etype: u8, child: u32, start: u32, size: u64| {
        let units: Vec<u16> = name.encode_utf16().collect();
        for (i, u) in units.iter().enumerate().take(31) {
            dir[off + i * 2..off + i * 2 + 2].copy_from_slice(&u.to_le_bytes());
        }
        let name_len = ((units.len().min(31) + 1) * 2) as u16;
        dir[off + 64..off + 66].copy_from_slice(&name_len.to_le_bytes());
        dir[off + 66] = etype;
        dir[off + 67] = 1; // black
        dir[off + 68..off + 72].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        dir[off + 72..off + 76].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        dir[off + 76..off + 80].copy_from_slice(&child.to_le_bytes());
        dir[off + 116..off + 120].copy_from_slice(&start.to_le_bytes());
        dir[off + 120..off + 128].copy_from_slice(&size.to_le_bytes());
    };
    write_entry(&mut dir, 0, "Root Entry", 5, 1, 0xFFFF_FFFE, 0);
    write_entry(
        &mut dir,
        128,
        "Workbook",
        2,
        0xFFFF_FFFF,
        data_start as u32,
        data.len() as u64,
    );
    out.extend_from_slice(&dir);
    // Data sectors
    for k in 0..data_sectors {
        let start = k * sec;
        let end = (start + sec).min(data.len());
        out.extend_from_slice(&data[start..end]);
        if end - start < sec {
            out.resize(out.len() + sec - (end - start), 0);
        }
    }
    out
}

fn to_delimited(headers: &[String], rows: &[Vec<String>], delim: char) -> String {
    fn esc(s: &str, delim: char) -> String {
        if s.contains(delim) || s.contains('"') || s.contains('\n') || s.contains('\r') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    }
    let mut out = String::new();
    let width = headers.len();
    let write_row = |cells: &[String], out: &mut String| {
        for i in 0..width {
            if i > 0 {
                out.push(delim);
            }
            out.push_str(&esc(cells.get(i).map(|s| s.as_str()).unwrap_or(""), delim));
        }
        out.push('\n');
    };
    write_row(headers, &mut out);
    for r in rows {
        write_row(r, &mut out);
    }
    out
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn xml_unescape_handles_entities() {
        assert_eq!(unescape_xml("a &amp; b &lt;c&gt; &#65;"), "a & b <c> A");
    }

    #[test]
    fn serialize_csv_and_json_roundtrip() {
        let headers = vec!["name".to_string(), "note".to_string()];
        let rows = vec![vec!["Ann".to_string(), "a,b".to_string()]];
        let csv = serialize_sheet("csv", &headers, &rows).unwrap();
        assert_eq!(csv, "name,note\nAnn,\"a,b\"\n");
        let json = serialize_sheet("json", &headers, &rows).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed[0]["note"], "a,b");
    }

    #[test]
    fn xlsx_parser_reads_shared_and_inline_strings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("book.xlsx");
        let file = File::create(&path).unwrap();
        let mut zw = zip::ZipWriter::new(file);
        let opt = zip::write::SimpleFileOptions::default();
        zw.start_file("xl/workbook.xml", opt).unwrap();
        zw.write_all(br#"<workbook><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#).unwrap();
        zw.start_file("xl/_rels/workbook.xml.rels", opt).unwrap();
        zw.write_all(br#"<Relationships><Relationship Id="rId1" Type="worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#).unwrap();
        zw.start_file("xl/sharedStrings.xml", opt).unwrap();
        zw.write_all(br#"<sst><si><t>name</t></si><si><t>score</t></si><si><t>Ann</t></si></sst>"#).unwrap();
        zw.start_file("xl/worksheets/sheet1.xml", opt).unwrap();
        zw.write_all(br#"<worksheet><sheetData>
<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c></row>
<row r="2"><c r="A2" t="s"><v>2</v></c><c r="B2"><v>42</v></c></row>
<row r="3"><c r="A3" t="inlineStr"><is><t>Bob</t></is></c><c r="B3"><v>7.5</v></c></row>
</sheetData></worksheet>"#).unwrap();
        zw.finish().unwrap();
        let wb = load_workbook(&path).unwrap();
        assert_eq!(wb.sheets.len(), 1);
        let s = &wb.sheets[0];
        assert_eq!(s.name, "Data");
        assert_eq!(s.headers, vec!["name", "score"]);
        assert_eq!(s.rows[0], vec!["Ann", "42"]);
        assert_eq!(s.rows[1], vec!["Bob", "7.5"]);
        assert!(wb.editable);
    }

    #[test]
    fn ods_parser_reads_rows_and_repeats() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("book.ods");
        let file = File::create(&path).unwrap();
        let mut zw = zip::ZipWriter::new(file);
        let opt = zip::write::SimpleFileOptions::default();
        zw.start_file("content.xml", opt).unwrap();
        zw.write_all(br#"<office:document-content><office:body><office:spreadsheet>
<table:table table:name="Sheet1">
<table:table-row><table:table-cell><text:p>id</text:p></table:table-cell><table:table-cell><text:p>val</text:p></table:table-cell></table:table-row>
<table:table-row><table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="3.5"><text:p>3.5</text:p></table:table-cell></table:table-row>
</table:table>
</office:spreadsheet></office:body></office:document-content>"#).unwrap();
        zw.finish().unwrap();
        let sheets = parse_ods(&path).unwrap();
        assert_eq!(sheets[0].name, "Sheet1");
        assert_eq!(sheets[0].headers, vec!["id", "val"]);
        assert_eq!(sheets[0].rows[0], vec!["1", "3.5"]);
        // ODS is no longer opened by `serve nsheet`.
        assert!(load_workbook(&path).is_err());
    }

    #[test]
    fn xlsx_roundtrips_formulas_and_styles() {
        let mut styles = HashMap::new();
        styles.insert(
            "-1,0".to_string(),
            json!({"b": true, "fg": "#ffffff", "bg": "#107c41", "align": "center"}),
        );
        styles.insert("0,0".to_string(), json!({"i": true, "sz": 14, "bg": "#ffff00"}));
        let sheet = SheetData {
            name: "Data".to_string(),
            headers: vec!["n".to_string(), "total".to_string()],
            rows: vec![
                vec!["2".to_string(), "3".to_string()],
                vec!["=SUM(A1:B1)".to_string(), String::new()],
            ],
            styles,
        };
        let bytes = serialize_workbook("xlsx", &[sheet]).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("styled.xlsx");
        std::fs::write(&path, bytes).unwrap();
        let wb = load_workbook(&path).unwrap();
        let s = &wb.sheets[0];
        assert_eq!(s.headers, vec!["n", "total"]);
        assert_eq!(s.rows[0], vec!["2", "3"]);
        assert_eq!(s.rows[1][0], "=SUM(A1:B1)");
        let h = s.styles.get("-1,0").expect("header style");
        assert_eq!(h["b"], true);
        assert_eq!(h["align"], "center");
        assert_eq!(h["fg"].as_str().unwrap().to_lowercase(), "#ffffff");
        assert_eq!(h["bg"].as_str().unwrap().to_lowercase(), "#107c41");
        let c = s.styles.get("0,0").expect("cell style");
        assert_eq!(c["i"], true);
        assert_eq!(c["sz"], 14.0);
        assert_eq!(c["bg"].as_str().unwrap().to_lowercase(), "#ffff00");
    }
}

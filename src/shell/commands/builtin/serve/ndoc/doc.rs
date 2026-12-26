//! Legacy `.doc` support for `serve ndoc`.
//!
//! Reads Word 97-2003 OLE2/WordDocument binaries (best-effort text via the
//! piece table), RTF files (including `.doc` files that are really RTF) and
//! writes `.doc` as RTF so Word and LibreOffice open the result cleanly.

use super::docx;
use base64::Engine as _;
use super::model::{
    compact_runs, Asset, Block, BorderSpec, CellBorders, CellFmt, DocModel, Page, ParaFmt,
    Paragraph, Run, RunStyle, Section, TabStop, Table, TableCell, TableFmt,
};
use std::collections::HashMap;
use std::path::Path;

fn block_para(p: Paragraph) -> Block {
    Block::Paragraph {
        id: p.id,
        style: p.style,
        align: p.align,
        list: p.list,
        indent_left: p.indent_left,
        runs: p.runs,
            fmt: None,
}
}

#[cfg(test)]
fn block_table(t: Table) -> Block {
    Block::Table {
        id: t.id,
        header: t.header,
        widths: t.widths,
        rows: t.rows,
            fmt: None,
}
}

pub fn read_doc(path: &Path) -> Result<(DocModel, Vec<String>), String> {
    let data = std::fs::read(path).map_err(|e| crate::t!("cmd.serve.ndoc_msg_docx_open_failed", e))?;
    if data.len() >= 8 && &data[0..8] == b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1" {
        return read_binary_doc(&data);
    }
    if data.starts_with(b"PK\x03\x04") {
        return docx::read_docx(path);
    }
    let text = String::from_utf8_lossy(&data);
    let trimmed = text.trim_start_matches('\u{feff}').trim_start();
    if trimmed.starts_with("{\\rtf") {
        return Ok((parse_rtf(trimmed), Vec::new()));
    }
    // Plain-text or HTML renamed to .doc.
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("<table") && (lower.contains("<tr") || lower.contains("<td")) {
        let blocks = plain_text_blocks(&html_to_text(trimmed));
        let mut doc = DocModel::default();
        doc.format = "doc".to_string();
        doc.blocks = blocks;
        return Ok((doc, Vec::new()));
    }
    let mut doc = DocModel::default();
    doc.format = "doc".to_string();
    doc.blocks = plain_text_blocks(trimmed);
    Ok((doc, Vec::new()))
}

fn plain_text_blocks(text: &str) -> Vec<Block> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut blocks: Vec<Block> = normalized
        .split('\n')
        .map(|line| {
            let clean: String = line
                .chars()
                .filter(|c| !c.is_control() || *c == '\t')
                .collect();
            block_para(Paragraph {
                id: String::new(),
                style: "normal".to_string(),
                align: "left".to_string(),
                list: None,
                indent_left: None,
                runs: vec![Run::plain(clean)],
                            fmt: None,
})
        })
        .collect();
    if blocks.is_empty() {
        blocks.push(Block::empty_paragraph());
    }
    blocks
}

// ── OLE2 / CFB container ─────────────────────────────────────────────────

fn read_u16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn read_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

struct DirEntry {
    name: String,
    etype: u8,
    start: u32,
    size: usize,
}

struct Cfb {
    sector_size: usize,
    fat: Vec<u32>,
    mini_fat: Vec<u32>,
    mini_stream: Vec<u8>,
    mini_cutoff: usize,
    entries: Vec<DirEntry>,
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
        return Err("not an OLE2 document".to_string());
    }
    let sector_size = 1usize << read_u16(data, 30);
    let num_fat = read_u32(data, 44) as usize;
    let first_dir = read_u32(data, 48);
    let mini_cutoff = read_u32(data, 56) as usize;
    let first_mini_fat = read_u32(data, 60);
    let num_mini_fat = read_u32(data, 64) as usize;
    let first_difat = read_u32(data, 68);
    let num_difat = read_u32(data, 72) as usize;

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
    let mut entries = Vec::new();
    for chunk in dir_data.chunks(128) {
        if chunk.len() < 128 {
            break;
        }
        let name_len = read_u16(chunk, 64) as usize;
        let etype = chunk[66];
        let start = read_u32(chunk, 116);
        let size = read_u32(chunk, 120) as usize;
        let mut name = String::new();
        if name_len >= 2 && name_len <= 64 {
            let units: Vec<u16> = (0..(name_len / 2 - 1).min(31))
                .map(|i| read_u16(chunk, i * 2))
                .collect();
            name = String::from_utf16_lossy(&units);
        }
        entries.push(DirEntry {
            name,
            etype,
            start,
            size,
        });
    }

    let mini_fat_data = read_chain(data, sector_size, first_mini_fat, &fat, num_mini_fat.max(1) + 8);
    let mut mini_fat: Vec<u32> = Vec::new();
    for i in 0..(mini_fat_data.len() / 4) {
        mini_fat.push(read_u32(&mini_fat_data, i * 4));
    }
    let root = entries
        .iter()
        .find(|e| e.etype == 5)
        .ok_or_else(|| "missing root directory entry".to_string())?;
    let mut mini_stream = read_chain(data, sector_size, root.start, &fat, 65536);
    mini_stream.truncate(root.size.min(mini_stream.len()));
    Ok(Cfb {
        sector_size,
        fat,
        mini_fat,
        mini_stream,
        mini_cutoff,
        entries,
    })
}

fn cfb_stream(data: &[u8], cfb: &Cfb, name: &str) -> Option<Vec<u8>> {
    let e = cfb
        .entries
        .iter()
        .find(|e| e.etype == 2 && e.name.eq_ignore_ascii_case(name))?;
    let size = e.size;
    if size < cfb.mini_cutoff {
        let mut out = Vec::with_capacity(size);
        let mut cur = e.start;
        let mut guard = 0;
        while cur != 0xFFFF_FFFE && cur != 0xFFFF_FFFF && guard < 65536 {
            guard += 1;
            let off = cur as usize * 64;
            if off + 64 > cfb.mini_stream.len() {
                break;
            }
            out.extend_from_slice(&cfb.mini_stream[off..off + 64]);
            cur = cfb.mini_fat.get(cur as usize).copied().unwrap_or(0xFFFF_FFFE);
        }
        out.truncate(size);
        Some(out)
    } else {
        let mut out = read_chain(data, cfb.sector_size, e.start, &cfb.fat, 1 << 20);
        out.truncate(size);
        Some(out)
    }
}

fn cp1252_char(b: u8) -> char {
    match b {
        0x80 => '\u{20AC}',
        0x82 => '\u{201A}',
        0x83 => '\u{0192}',
        0x84 => '\u{201E}',
        0x85 => '\u{2026}',
        0x86 => '\u{2020}',
        0x87 => '\u{2021}',
        0x88 => '\u{02C6}',
        0x89 => '\u{2030}',
        0x8A => '\u{0160}',
        0x8B => '\u{2039}',
        0x8C => '\u{0152}',
        0x8E => '\u{017D}',
        0x91 => '\u{2018}',
        0x92 => '\u{2019}',
        0x93 => '\u{201C}',
        0x94 => '\u{201D}',
        0x95 => '\u{2022}',
        0x96 => '\u{2013}',
        0x97 => '\u{2014}',
        0x98 => '\u{02DC}',
        0x99 => '\u{2122}',
        0x9A => '\u{0161}',
        0x9B => '\u{203A}',
        0x9C => '\u{0153}',
        0x9E => '\u{017E}',
        0x9F => '\u{0178}',
        _ => b as char,
    }
}

#[derive(Clone, Default)]
struct DocBorder {
    width_eighths: u8,
    kind: u8,
    ico: u8,
    color: Option<[u8; 3]>,
}

impl DocBorder {
    fn from_brc80(b: &[u8]) -> Option<Self> {
        if b.len() < 4 {
            return None;
        }
        let w = b[0];
        let kind = b[1];
        if w == 0 || w == 0xFF || kind == 0 || kind == 0xFF {
            return None;
        }
        Some(DocBorder {
            width_eighths: w,
            kind,
            ico: b[2],
            color: None,
        })
    }

    /// 8-byte extended border: COLORREF (BGR0) followed by a 4-byte BRC.
    fn from_brc_ext(b: &[u8]) -> Option<Self> {
        if b.len() < 8 {
            return None;
        }
        let w = b[4];
        let kind = b[5];
        if w == 0 || w == 0xFF || kind == 0 || kind == 0xFF {
            return None;
        }
        let auto = b[0] == 0xFF && b[1] == 0xFF && b[2] == 0xFF;
        let color = if auto { None } else { Some([b[0], b[1], b[2]]) };
        Some(DocBorder {
            width_eighths: w,
            kind,
            ico: b[6],
            color,
        })
    }

    fn to_spec(&self) -> Option<BorderSpec> {
        if self.kind == 0 || self.width_eighths == 0 {
            return None;
        }
        let color = match self.color {
            Some(c) => format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]),
            None => match self.ico {
                8 => "#ffffff".to_string(),
                15 => "#404040".to_string(),
                16 => "#808080".to_string(),
                _ => "#000000".to_string(),
            },
        };
        Some(BorderSpec {
            width_pt: (self.width_eighths as f64 / 8.0).max(0.25),
            color,
        })
    }
}

#[derive(Clone, Default)]
struct DocCellProps {
    width: i32,
    /// TC80 borders: top, left, bottom, right.
    borders: [Option<DocBorder>; 4],
    shading: Option<String>,
    pad_top: i32,
    pad_left: i32,
    pad_bottom: i32,
    pad_right: i32,
    /// Bitmask of padding sides explicitly set (1 top, 2 left, 4 bottom, 8 right).
    pad_set: u8,
    valign: Option<String>,
}

#[derive(Clone, Default)]
struct DocTableRow {
    cols: usize,
    widths: Vec<i32>,
    width: Option<i32>,
    jc: u8,
    is_header: bool,
    cant_split: bool,
    cells: Vec<DocCellProps>,
    /// top, left, bottom, right, insideH, insideV
    table_borders: [Option<DocBorder>; 6],
    /// Per-cell border colour overrides: top, left, bottom, right.
    side_colors: [Vec<Option<[u8; 3]>>; 4],
}

#[derive(Clone)]
struct DocParaProps {
    jc: u8,
    /// Outline level: 0..8 = heading 1..9, 9 = body text.
    outlvl: u8,
    in_table: bool,
    ttp: bool,
    space_before: Option<i32>,
    space_after: Option<i32>,
    line_dya: Option<i16>,
    line_mult: Option<u16>,
    ind_left: Option<i32>,
    ind_right: Option<i32>,
    ind_first: Option<i32>,
    page_break_before: bool,
    keep_next: bool,
    border_bottom: Option<DocBorder>,
    tabs: Vec<(i32, u8, u8)>,
    table: Option<Box<DocTableRow>>,
}

impl Default for DocParaProps {
    fn default() -> Self {
        DocParaProps {
            jc: 0,
            outlvl: 9,
            in_table: false,
            ttp: false,
            space_before: None,
            space_after: None,
            line_dya: None,
            line_mult: None,
            ind_left: None,
            ind_right: None,
            ind_first: None,
            page_break_before: false,
            keep_next: false,
            border_bottom: None,
            tabs: Vec::new(),
            table: None,
        }
    }
}

#[derive(Clone, Default)]
struct DocCharProps {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    hps: Option<u16>,
    ico: Option<u8>,
    color: Option<String>,
    ftc: [Option<u16>; 3],
    /// Character style index from sprmCIstd (not inherited).
    istd_char: Option<u16>,
    /// Picture location in the Data stream from sprmCPicLocation.
    pic_fc: Option<u32>,
}

#[derive(Clone)]
struct RawChar {
    cp: usize,
    ch: char,
    style: RunStyle,
    pprops: DocParaProps,
    pic_fc: Option<u32>,
}

#[derive(Clone)]
struct Tok {
    cp: usize,
    ch: char,
    style: RunStyle,
    pprops: DocParaProps,
    pic_fc: Option<u32>,
    field: Option<&'static str>,
}

fn word_color_hex(idx: u8) -> Option<String> {
    let hex = match idx {
        1 => "#000000",
        2 => "#0000ff",
        3 => "#00ffff",
        4 => "#00ff00",
        5 => "#ff00ff",
        6 => "#ff0000",
        7 => "#ffff00",
        8 => "#ffffff",
        9 => "#000080",
        10 => "#008080",
        11 => "#008000",
        12 => "#800080",
        13 => "#800000",
        14 => "#808000",
        15 => "#404040",
        16 => "#808080",
        _ => return None,
    };
    Some(hex.to_string())
}

fn colorref_hex(b: &[u8]) -> Option<String> {
    if b.len() < 3 {
        return None;
    }
    if b[0] == 0xFF && b[1] == 0xFF && b[2] == 0xFF {
        return None;
    }
    // COLORREF is stored little-endian (R, G, B, 0) in memory.
    Some(format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2]))
}

fn colorref_rgb(b: &[u8]) -> Option<[u8; 3]> {
    if b.len() < 4 {
        return None;
    }
    // A trailing 0xFF marks "auto" (use the table border colour).
    if b[3] == 0xFF {
        return None;
    }
    Some([b[0], b[1], b[2]])
}

fn apply_toggle(target: &mut bool, v: u8) {
    match v {
        0x80 => {}
        0x81 => *target = !*target,
        0 => *target = false,
        _ => *target = true,
    }
}

fn parse_tab_sprm(val: &[u8], tabs: &mut Vec<(i32, u8, u8)>) {
    // Variable-length sprm: val[0] is the length prefix.
    // PChgTabsPapxOperand: cb, PChgTabsDel { cTabs, rgdxaTab[cTabs] },
    // PChgTabsAdd { cTabs, rgdxaTab[cTabs], rgdxaTabDesc[cTabs] }.
    if val.len() < 3 {
        return;
    }
    let d = &val[1..];
    let mut p = 0usize;
    let c_del = d[p] as usize;
    p += 1;
    p += c_del * 2;
    if p >= d.len() {
        return;
    }
    let c_add = d[p] as usize;
    p += 1;
    if p + c_add * 3 > d.len() {
        return;
    }
    for i in 0..c_add {
        let pos = read_u16(d, p + i * 2) as i16 as i32;
        let desc = d[p + c_add * 2 + i];
        let align = desc & 0x07;
        let leader = (desc >> 3) & 0x07;
        tabs.push((pos, align, leader));
    }
}

fn table_row_mut(p: &mut DocParaProps) -> &mut DocTableRow {
    if p.table.is_none() {
        let mut row = DocTableRow::default();
        row.cells = Vec::new();
        for s in row.side_colors.iter_mut() {
            s.clear();
        }
        p.table = Some(Box::new(row));
    }
    p.table.as_mut().unwrap()
}

fn parse_tdef_table(val: &[u8], p: &mut DocParaProps) {
    if val.len() < 3 {
        return;
    }
    let ncol = val[2] as usize;
    if ncol == 0 || ncol > 63 {
        return;
    }
    let centers_off = 3usize;
    if centers_off + (ncol + 1) * 2 > val.len() {
        return;
    }
    let centers: Vec<i32> = (0..=ncol)
        .map(|i| read_u16(val, centers_off + i * 2) as i16 as i32)
        .collect();
    let mut widths = Vec::with_capacity(ncol);
    for i in 0..ncol {
        widths.push((centers[i + 1] - centers[i]).max(0));
    }
    let mut cells = vec![DocCellProps::default(); ncol];
    for cell in cells.iter_mut() {
        cell.pad_left = 108;
        cell.pad_right = 108;
    }
    let tc_off = centers_off + (ncol + 1) * 2;
    for i in 0..ncol {
        let off = tc_off + i * 20;
        if off + 20 > val.len() {
            break;
        }
        let tc = &val[off..off + 20];
        let tcgrf = read_u16(tc, 0);
        let wwidth = read_u16(tc, 2) as i32;
        let valign = (tcgrf >> 7) & 3;
        cells[i].width = if widths[i] > 0 { widths[i] } else { wwidth };
        cells[i].valign = Some(
            match valign {
                1 => "center",
                2 => "bottom",
                _ => "top",
            }
            .to_string(),
        );
        cells[i].borders = [
            DocBorder::from_brc80(&tc[4..8]),
            DocBorder::from_brc80(&tc[8..12]),
            DocBorder::from_brc80(&tc[12..16]),
            DocBorder::from_brc80(&tc[16..20]),
        ];
    }
    let row = table_row_mut(p);
    row.cols = ncol;
    row.widths = widths;
    row.cells = cells;
}

fn parse_cssa_padding(val: &[u8], p: &mut DocParaProps, default_all: bool) {
    // val[0] = length prefix, then CSSA: itcFirst, itcLim, grfbrc, ftsWidth, wWidth(2)
    if val.len() < 7 {
        return;
    }
    let d = &val[1..];
    let itc_first = d[0] as usize;
    let itc_lim = d[1] as usize;
    let sides = d[2];
    let w = read_u16(d, 4) as i32;
    let row = table_row_mut(p);
    let cols = row.cols.max(row.cells.len());
    let (lo, hi) = if default_all {
        (0, cols)
    } else {
        (itc_first.min(cols), itc_lim.min(cols))
    };
    for i in lo..hi {
        if let Some(cell) = row.cells.get_mut(i) {
            let mask = sides & 0x0F;
            if default_all {
                // Defaults only fill sides not already set explicitly.
                if mask & 0x01 != 0 && cell.pad_set & 0x01 == 0 {
                    cell.pad_top = w;
                }
                if mask & 0x02 != 0 && cell.pad_set & 0x02 == 0 {
                    cell.pad_left = w;
                }
                if mask & 0x04 != 0 && cell.pad_set & 0x04 == 0 {
                    cell.pad_bottom = w;
                }
                if mask & 0x08 != 0 && cell.pad_set & 0x08 == 0 {
                    cell.pad_right = w;
                }
            } else {
                if mask & 0x01 != 0 {
                    cell.pad_top = w;
                }
                if mask & 0x02 != 0 {
                    cell.pad_left = w;
                }
                if mask & 0x04 != 0 {
                    cell.pad_bottom = w;
                }
                if mask & 0x08 != 0 {
                    cell.pad_right = w;
                }
                cell.pad_set |= mask;
            }
        }
    }
}

fn parse_sprm(papx: bool, sprm: u16, val: &[u8], p: &mut DocParaProps, c: &mut DocCharProps) {
    if papx {
        match sprm {
            0x2403 | 0x2461 => {
                if !val.is_empty() {
                    p.jc = val[0];
                }
            }
            0x2640 => {
                if !val.is_empty() {
                    p.outlvl = val[0].min(9);
                }
            }
            0x2416 => p.in_table = !val.is_empty() && val[0] != 0,
            0x2417 => p.ttp = !val.is_empty() && val[0] != 0,
            0x2406 => p.keep_next = !val.is_empty() && val[0] != 0,
            0x2407 => p.page_break_before = !val.is_empty() && val[0] != 0,
            0x6412 => {
                if val.len() >= 4 {
                    p.line_dya = Some(read_u16(val, 0) as i16);
                    p.line_mult = Some(read_u16(val, 2));
                }
            }
            0xA413 => {
                if val.len() >= 2 {
                    p.space_before = Some(read_u16(val, 0) as i16 as i32);
                }
            }
            0xA414 => {
                if val.len() >= 2 {
                    p.space_after = Some(read_u16(val, 0) as i16 as i32);
                }
            }
            0x840F | 0x845E => {
                if val.len() >= 2 {
                    p.ind_left = Some(read_u16(val, 0) as i16 as i32);
                }
            }
            0x8411 | 0x8460 => {
                if val.len() >= 2 {
                    p.ind_first = Some(read_u16(val, 0) as i16 as i32);
                }
            }
            0x840E | 0x845D => {
                if val.len() >= 2 {
                    p.ind_right = Some(read_u16(val, 0) as i16 as i32);
                }
            }
            0x6426 => {
                if val.len() >= 4 {
                    p.border_bottom = DocBorder::from_brc80(val);
                }
            }
            0xC650 => {
                if val.len() >= 9 {
                    if let Some(b) = DocBorder::from_brc_ext(&val[1..]) {
                        p.border_bottom = Some(b);
                    }
                }
            }
            0xC60D => parse_tab_sprm(val, &mut p.tabs),
            0xD608 => parse_tdef_table(val, p),
            0xD605 => {
                if val.len() >= 25 {
                    let d = &val[1..];
                    let row = table_row_mut(p);
                    for i in 0..6 {
                        row.table_borders[i] = DocBorder::from_brc80(&d[i * 4..i * 4 + 4]);
                    }
                }
            }
            0xD613 => {
                if val.len() >= 49 {
                    let d = &val[1..];
                    let row = table_row_mut(p);
                    for i in 0..6 {
                        row.table_borders[i] = DocBorder::from_brc_ext(&d[i * 8..i * 8 + 8]);
                    }
                }
            }
            0xD612 | 0xD670 => {
                if val.len() >= 2 {
                    let d = &val[1..];
                    let row = table_row_mut(p);
                    let n = row.cells.len().min(d.len() / 10);
                    for i in 0..n {
                        let chunk = &d[i * 10..i * 10 + 10];
                        let fill = &chunk[4..7];
                        if fill != [0, 0, 0] && !(fill[0] == 0xFF && fill[1] == 0xFF && fill[2] == 0xFF) {
                            row.cells[i].shading = Some(format!("#{:02x}{:02x}{:02x}", fill[2], fill[1], fill[0]));
                        }
                    }
                }
            }
            0xD61A | 0xD61B | 0xD61C | 0xD61D => {
                if val.len() >= 2 {
                    let d = &val[1..];
                    let side = (sprm - 0xD61A) as usize;
                    let row = table_row_mut(p);
                    let n = row.cols.max(row.cells.len());
                    let mut colors = vec![None; n];
                    for i in 0..n {
                        if i * 4 + 4 <= d.len() {
                            colors[i] = colorref_rgb(&d[i * 4..i * 4 + 4]);
                        }
                    }
                    row.side_colors[side] = colors;
                }
            }
            0xD632 => parse_cssa_padding(val, p, false),
            0xD634 => parse_cssa_padding(val, p, true),
            0xF614 => {
                if val.len() >= 3 {
                    let row = table_row_mut(p);
                    row.width = Some(read_u16(val, 1) as i32);
                }
            }
            0x548A | 0x5400 => {
                if val.len() >= 2 {
                    let row = table_row_mut(p);
                    row.jc = read_u16(val, 0).min(2) as u8;
                }
            }
            0x3404 => {
                if !val.is_empty() {
                    let row = table_row_mut(p);
                    row.is_header = val[0] != 0;
                }
            }
            0x3403 | 0x3466 => {
                if !val.is_empty() {
                    let row = table_row_mut(p);
                    row.cant_split = val[0] != 0;
                }
            }
            _ => {}
        }
    } else {
        match sprm {
            0x4A43 => {
                if val.len() >= 2 {
                    c.hps = Some(read_u16(val, 0));
                }
            }
            0x4A30 => {
                if val.len() >= 2 {
                    c.istd_char = Some(read_u16(val, 0));
                }
            }
            0x4A4F => {
                if val.len() >= 2 {
                    c.ftc[0] = Some(read_u16(val, 0));
                }
            }
            0x4A50 => {
                if val.len() >= 2 {
                    c.ftc[1] = Some(read_u16(val, 0));
                }
            }
            0x4A51 => {
                if val.len() >= 2 {
                    c.ftc[2] = Some(read_u16(val, 0));
                }
            }
            0x0835 => {
                if !val.is_empty() {
                    apply_toggle(&mut c.bold, val[0]);
                }
            }
            0x0836 => {
                if !val.is_empty() {
                    apply_toggle(&mut c.italic, val[0]);
                }
            }
            0x0837 => {
                if !val.is_empty() {
                    apply_toggle(&mut c.strike, val[0]);
                }
            }
            0x2A3E => {
                if !val.is_empty() {
                    c.underline = val[0] != 0;
                }
            }
            0x2A42 => {
                if !val.is_empty() {
                    c.ico = Some(val[0]);
                }
            }
            0x6870 => {
                if val.len() >= 3 {
                    c.color = colorref_hex(val);
                }
            }
            0x6A03 => {
                if val.len() >= 4 {
                    c.pic_fc = Some(read_u32(val, 0));
                }
            }
            _ => {}
        }
    }
}

fn parse_sprms(data: &[u8], papx: bool, p: &mut DocParaProps, c: &mut DocCharProps) {
    let mut j = 0usize;
    while j + 2 <= data.len() {
        let sprm = read_u16(data, j);
        j += 2;
        let spra = (sprm >> 13) & 7;
        let len = match spra {
            0 | 1 => 1usize,
            2 | 4 | 5 => 2,
            3 => 4,
            7 => 3,
            _ => {
                if j >= data.len() {
                    break;
                }
                let cb = data[j] as usize;
                if j + 1 + cb > data.len() {
                    break;
                }
                // For variable-length sprms the length byte is part of the operand.
                let val = &data[j..j + 1 + cb];
                j += 1 + cb;
                parse_sprm(papx, sprm, val, p, c);
                continue;
            }
        };
        if j + len > data.len() {
            break;
        }
        let val = &data[j..j + len];
        j += len;
        parse_sprm(papx, sprm, val, p, c);
    }
}

/// Read every CHPX/PAPX grpprl from the FKP pages referenced by the FIB.
/// Returns `(fc_start, fc_end, grpprl)` sorted by `fc_start`.
/// For PAPX the grpprl starts with the 2-byte paragraph style index (istd).
fn read_fkp_grpprls(word: &[u8], table: &[u8], fib_off: usize, papx: bool) -> Vec<(u32, u32, Vec<u8>)> {
    if fib_off + 8 > word.len() {
        return Vec::new();
    }
    let fc = read_u32(word, fib_off) as usize;
    let lcb = read_u32(word, fib_off + 4) as usize;
    if lcb < 8 || fc + lcb > table.len() {
        return Vec::new();
    }
    let plc = &table[fc..fc + lcb];
    let n = (lcb - 4) / 8;
    let mut out = Vec::new();
    for pi in 0..n {
        let pn_off = (n + 1) * 4 + pi * 4;
        if pn_off + 4 > plc.len() {
            break;
        }
        let pn = read_u32(plc, pn_off) as usize;
        let page_off = pn.saturating_mul(512);
        if page_off + 512 > word.len() {
            continue;
        }
        let page = &word[page_off..page_off + 512];
        let crun = page[511] as usize;
        if 4 * (crun + 1) > 511 {
            continue;
        }
        let fcs: Vec<u32> = (0..=crun).map(|r| read_u32(page, r * 4)).collect();
        for r in 0..crun {
            let bx = if papx {
                4 * (crun + 1) + r * 13
            } else {
                4 * (crun + 1) + r
            };
            if bx >= 511 {
                break;
            }
            let boff = page[bx] as usize;
            if boff == 0 {
                continue;
            }
            let off = boff * 2;
            if off + 2 > 512 {
                continue;
            }
            let b0 = page[off] as usize;
            // PAPX: cb != 0 => grpprl is 2*cb-1 bytes; cb == 0 => next byte cb'
            // gives 2*cb' bytes. CHPX: cb is a count of bytes.
            let (size, start) = if papx {
                if b0 == 0 {
                    if off + 2 > 512 {
                        continue;
                    }
                    (page[off + 1] as usize * 2, off + 2)
                } else {
                    (b0 * 2 - 1, off + 1)
                }
            } else {
                (b0, off + 1)
            };
            if size == 0 || start + size > 512 {
                continue;
            }
            out.push((fcs[r], fcs[r + 1], page[start..start + size].to_vec()));
        }
    }
    out.sort_by_key(|r| r.0);
    out
}

fn lookup_props<'a, T>(runs: &'a [(u32, u32, T)], fc: u32) -> Option<&'a T> {
    let mut lo = 0usize;
    let mut hi = runs.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        let (s, e, ref props) = runs[mid];
        if fc < s {
            hi = mid;
        } else if fc >= e {
            lo = mid + 1;
        } else {
            return Some(props);
        }
    }
    None
}

/// Parse the font table (Sttbfffn) from the table stream.
fn parse_font_table(word: &[u8], table: &[u8]) -> Vec<String> {
    if word.len() < 0x11A || table.len() < 8 {
        return Vec::new();
    }
    let fc = read_u32(word, 0x112) as usize;
    let lcb = read_u32(word, 0x116) as usize;
    if lcb < 4 || fc.checked_add(lcb).map_or(true, |e| e > table.len()) {
        return Vec::new();
    }
    let st = &table[fc..fc + lcb];
    let cdata = read_u16(st, 0) as usize;
    if cdata == 0 || cdata > 512 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(cdata);
    let mut pos = 4usize;
    for _ in 0..cdata {
        if pos >= st.len() {
            break;
        }
        let cb_m1 = st[pos] as usize;
        let end = (pos + 1 + cb_m1).min(st.len());
        let rec = &st[pos..end];
        let name = if rec.len() > 40 {
            let units: Vec<u16> = rec[40..]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .take_while(|u| *u != 0)
                .collect();
            String::from_utf16_lossy(&units)
        } else {
            String::new()
        };
        out.push(name);
        pos = end;
    }
    out
}

/// A style definition from the Word 97-2003 stylesheet (STSH).
#[derive(Clone, Default)]
struct DocStyle {
    sti: u16,
    base: Option<usize>,
    name: String,
    papx: Vec<u8>,
    chpx: Vec<u8>,
}

#[derive(Default)]
struct DocStyles {
    styles: Vec<Option<DocStyle>>,
}

/// Parse the STSH (stylesheet) from the table stream. Handles both 10-byte
/// (Word 97) and 18-byte (Word 2000+) STD bases.
fn parse_doc_styles(word: &[u8], table: &[u8]) -> DocStyles {
    let mut out = DocStyles::default();
    if word.len() < 0xAA || table.len() < 22 {
        return out;
    }
    let fc = read_u32(word, 0xA2) as usize;
    let lcb = read_u32(word, 0xA6) as usize;
    if lcb < 22 || fc.checked_add(lcb).map_or(true, |e| e > table.len()) {
        return out;
    }
    let stsh = &table[fc..fc + lcb];
    // LPStshi: cbStshi (2 bytes) followed by STSHI.
    let cb_stshi = read_u16(stsh, 0) as usize;
    let cstd = read_u16(stsh, 2) as usize;
    let cb_base = read_u16(stsh, 4) as usize;
    if cstd == 0 || cstd > 0x0FFE {
        return out;
    }
    let cb_base = if cb_base == 10 || cb_base == 18 { cb_base } else { 10 };
    let mut pos = 2 + cb_stshi;
    for _ in 0..cstd {
        if pos + 2 > stsh.len() {
            break;
        }
        let cb_std = read_u16(stsh, pos) as usize;
        pos += 2;
        if cb_std == 0 {
            out.styles.push(None);
            continue;
        }
        if pos + cb_std > stsh.len() {
            break;
        }
        let std = &stsh[pos..pos + cb_std];
        pos += cb_std + (cb_std & 1);
        if std.len() < cb_base + 2 {
            out.styles.push(None);
            continue;
        }
        let info1 = read_u16(std, 0);
        let info2 = read_u16(std, 2);
        let info3 = read_u16(std, 4);
        let sti = info1 & 0x0FFF;
        let stk = (info2 & 0x000F) as u8;
        let base_raw = (info2 >> 4) & 0x0FFF;
        let cupx = (info3 & 0x000F) as usize;
        let base = if base_raw == 0x0FFF {
            None
        } else {
            Some(base_raw as usize)
        };
        let cch = read_u16(std, cb_base) as usize;
        let name_start = cb_base + 2;
        let name_end = name_start + cch * 2;
        if name_end + 2 > std.len() {
            out.styles.push(None);
            continue;
        }
        let units: Vec<u16> = (0..cch).map(|k| read_u16(std, name_start + k * 2)).collect();
        let name = String::from_utf16_lossy(&units);
        let mut upos = name_end + 2; // skip null terminator
        let mut papx = Vec::new();
        let mut chpx = Vec::new();
        for u in 0..cupx {
            if upos + 2 > std.len() {
                break;
            }
            let cb_u = read_u16(std, upos) as usize;
            upos += 2;
            if upos + cb_u > std.len() {
                break;
            }
            let blob = &std[upos..upos + cb_u];
            upos += cb_u;
            if cb_u & 1 == 1 {
                upos += 1; // UPXPadding
            }
            if stk == 1 {
                if u == 0 {
                    if blob.len() > 2 {
                        papx = blob[2..].to_vec(); // skip istd
                    }
                } else if u == 1 {
                    chpx = blob.to_vec();
                }
            } else if stk == 2 && u == 0 {
                chpx = blob.to_vec();
            }
        }
        out.styles.push(Some(DocStyle {
            sti,
            base,
            name,
            papx,
            chpx,
        }));
    }
    out
}

impl DocStyles {
    /// Collect the inheritance chain for `istd`, root first.
    fn chain(&self, istd: usize) -> Vec<usize> {
        let mut chain = Vec::new();
        let mut cur = Some(istd);
        while let Some(idx) = cur {
            if chain.contains(&idx) || chain.len() > 16 {
                break;
            }
            chain.push(idx);
            cur = self.styles.get(idx).and_then(|s| s.as_ref()).and_then(|s| s.base);
        }
        chain.reverse();
        chain
    }

    fn heading_from_name(&self, istd: usize) -> Option<u8> {
        let st = self.styles.get(istd)?.as_ref()?;
        let n = st.name.trim().to_ascii_lowercase();
        if let Some(rest) = n.strip_prefix("heading ") {
            if let Ok(level) = rest.trim().parse::<u8>() {
                if (1..=9).contains(&level) {
                    return Some(level - 1);
                }
            }
        }
        let cn = st.name.trim();
        if let Some(rest) = cn.strip_prefix("标题") {
            if let Ok(level) = rest.trim().parse::<u8>() {
                if (1..=9).contains(&level) {
                    return Some(level - 1);
                }
            }
        }
        if (1..=9).contains(&st.sti) {
            return Some((st.sti - 1) as u8);
        }
        None
    }

    /// Resolve the paragraph style chain (excluding direct formatting) for
    /// `istd`, returning paragraph and character properties.
    fn resolve(&self, istd: usize) -> (DocParaProps, DocCharProps) {
        let mut p = DocParaProps::default();
        let mut c = DocCharProps::default();
        for idx in self.chain(istd) {
            let Some(st) = self.styles.get(idx).and_then(|s| s.as_ref()) else {
                continue;
            };
            if !st.papx.is_empty() {
                let mut dummy = DocCharProps::default();
                parse_sprms(&st.papx, true, &mut p, &mut dummy);
            }
            if !st.chpx.is_empty() {
                let mut dummy = DocParaProps::default();
                parse_sprms(&st.chpx, false, &mut dummy, &mut c);
            }
        }
        if p.outlvl == 9 {
            if let Some(lvl) = self.heading_from_name(istd) {
                p.outlvl = lvl;
            }
        }
        (p, c)
    }

    /// Apply a character style chain's character sprms on top of `c`.
    fn apply_char_style(&self, istd: usize, c: &mut DocCharProps) {
        for idx in self.chain(istd) {
            let Some(st) = self.styles.get(idx).and_then(|s| s.as_ref()) else {
                continue;
            };
            if !st.chpx.is_empty() {
                let mut dummy = DocParaProps::default();
                parse_sprms(&st.chpx, false, &mut dummy, c);
            }
        }
    }
}

fn char_props_to_style(c: &DocCharProps, fonts: &[String]) -> RunStyle {
    let mut st = RunStyle::default();
    if c.bold {
        st.bold = Some(true);
    }
    if c.italic {
        st.italic = Some(true);
    }
    if c.underline {
        st.underline = Some(true);
    }
    if c.strike {
        st.strike = Some(true);
    }
    if let Some(hps) = c.hps {
        if hps > 0 {
            st.font_size_pt = Some(hps as f64 / 2.0);
        }
    }
    if let Some(color) = &c.color {
        st.color = Some(color.clone());
    } else if let Some(ico) = c.ico {
        st.color = word_color_hex(ico);
    }
    let f0 = c.ftc[0].and_then(|i| fonts.get(i as usize)).filter(|s| !s.is_empty()).cloned();
    let f1 = c.ftc[1].and_then(|i| fonts.get(i as usize)).filter(|s| !s.is_empty()).cloned();
    if f0.is_some() || f1.is_some() {
        match (&f0, &f1) {
            (Some(a), Some(b)) if a != b => {
                st.font_family = Some(a.clone());
                st.font_family_ea = Some(b.clone());
            }
            (Some(a), _) => st.font_family = Some(a.clone()),
            (None, Some(b)) => st.font_family_ea = Some(b.clone()),
            _ => {}
        }
    }
    st.normalize_empty();
    st
}

/// Extract the document text with per-character formatting and paragraph
/// properties from the Word 97-2003 piece table + FKPs. Returns every CP in
/// the text stream (main document, then header/footer stories).
fn extract_rich_chars(
    word: &[u8],
    table: &[u8],
    data: &[u8],
) -> Option<Vec<RawChar>> {
    if word.len() < 0x1AA || table.is_empty() {
        return None;
    }
    let fc_clx = read_u32(word, 0x01A2) as usize;
    let lcb_clx = read_u32(word, 0x01A6) as usize;
    if lcb_clx == 0 || fc_clx.checked_add(lcb_clx)? > table.len() {
        return None;
    }
    let clx = &table[fc_clx..fc_clx + lcb_clx];
    let mut p = 0usize;
    let mut piece_start = None;
    while p < clx.len() {
        match clx[p] {
            0x01 => {
                p += 1;
                if p + 2 > clx.len() {
                    return None;
                }
                let cb = read_u16(clx, p) as usize;
                p += 2 + cb;
            }
            0x02 => {
                p += 1;
                if p + 4 > clx.len() {
                    return None;
                }
                let lcb = read_u32(clx, p) as usize;
                p += 4;
                if p + lcb > clx.len() || lcb < 4 {
                    return None;
                }
                piece_start = Some((p, lcb));
                break;
            }
            _ => return None,
        }
    }
    let (pt_off, pt_len) = piece_start?;
    let n = (pt_len - 4) / 12;
    if n == 0 {
        return None;
    }
    let cps_off = pt_off;
    let pcds_off = cps_off + (n + 1) * 4;
    if pcds_off + n * 8 > clx.len() {
        return None;
    }
    let _ = data;
    let styles = parse_doc_styles(word, table);
    let fonts = parse_font_table(word, table);
    let papx = read_fkp_grpprls(word, table, 0x102, true);
    let chpx = read_fkp_grpprls(word, table, 0xFA, false);
    let mut style_cache: HashMap<usize, (DocParaProps, DocCharProps)> = HashMap::new();
    let mut out = Vec::new();
    for i in 0..n {
        let cp_start = read_u32(clx, cps_off + i * 4) as usize;
        let cp_end = read_u32(clx, cps_off + (i + 1) * 4) as usize;
        if cp_end <= cp_start {
            continue;
        }
        let count = cp_end - cp_start;
        let pcd = pcds_off + i * 8;
        let fc_raw = read_u32(clx, pcd + 2);
        let compressed = fc_raw & 0x4000_0000 != 0;
        let fc_base = (fc_raw & !0x4000_0000) as usize;
        for k in 0..count {
            let (ch, fc) = if compressed {
                let off = fc_base / 2 + k;
                if off >= word.len() {
                    continue;
                }
                (cp1252_char(word[off]), off as u32)
            } else {
                let off = fc_base + k * 2;
                if off + 2 > word.len() {
                    continue;
                }
                let u = read_u16(word, off);
                (char::from_u32(u as u32).unwrap_or(' '), off as u32)
            };
            let papx_raw: &[u8] = lookup_props(&papx, fc).map(|v| v.as_slice()).unwrap_or(&[]);
            let chpx_raw: &[u8] = lookup_props(&chpx, fc).map(|v| v.as_slice()).unwrap_or(&[]);
            let istd = if papx_raw.len() >= 2 {
                read_u16(papx_raw, 0) as usize
            } else {
                0
            };
            let (mut pprops, mut cprops) = style_cache
                .entry(istd)
                .or_insert_with(|| styles.resolve(istd))
                .clone();
            // Character style referenced by the direct CHPX (sprmCIstd).
            let mut probe = DocCharProps::default();
            if !chpx_raw.is_empty() {
                let mut dummy = DocParaProps::default();
                parse_sprms(chpx_raw, false, &mut dummy, &mut probe);
            }
            if let Some(cs) = probe.istd_char {
                styles.apply_char_style(cs as usize, &mut cprops);
            }
            // Direct paragraph/character sprms override the style chain.
            if papx_raw.len() > 2 {
                let mut dummy = DocCharProps::default();
                parse_sprms(&papx_raw[2..], true, &mut pprops, &mut dummy);
            }
            if !chpx_raw.is_empty() {
                let mut dummy = DocParaProps::default();
                parse_sprms(chpx_raw, false, &mut dummy, &mut cprops);
            }
            out.push(RawChar {
                cp: cp_start + k,
                ch,
                style: char_props_to_style(&cprops, &fonts),
                pprops,
                pic_fc: cprops.pic_fc,
            });
        }
    }
    Some(out)
}

/// Split a Word field instruction into whitespace-separated tokens, keeping
/// double-quoted strings (and escaped quotes) together without the quotes.
fn split_field_tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has = false;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '\\' {
                if let Some(&n) = chars.peek() {
                    if n == '"' || n == '\\' {
                        cur.push(n);
                        chars.next();
                        continue;
                    }
                }
                cur.push(c);
            } else if c == '"' {
                in_quotes = false;
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_quotes = true;
            has = true;
        } else if c.is_whitespace() {
            if has || !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
                has = false;
            }
        } else {
            cur.push(c);
            has = true;
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn extract_hyperlink_url(instr: &str) -> Option<String> {
    let upper = instr.to_ascii_uppercase();
    let pos = upper.find("HYPERLINK")?;
    let rest = &instr[pos + "HYPERLINK".len()..];
    let tokens = split_field_tokens(rest);
    let mut i = 0usize;
    let mut bookmark = false;
    while i < tokens.len() {
        let t = &tokens[i];
        let is_switch = t.len() <= 3
            && t.starts_with('\\')
            && t[1..]
                .chars()
                .next()
                .map_or(false, |c| c.is_ascii_alphabetic() || c == '*');
        if is_switch {
            match t[1..].to_ascii_lowercase().as_str() {
                "l" => {
                    bookmark = true;
                    i += 1;
                    if i < tokens.len() {
                        let target = tokens[i].trim();
                        if !target.is_empty() {
                            return Some(format!("#{}", target.trim_start_matches('#')));
                        }
                    }
                }
                "o" | "t" => {
                    i += 1; // skip the switch argument
                }
                _ => {}
            }
            i += 1;
            continue;
        }
        let url = t.trim();
        if !url.is_empty() {
            return Some(if bookmark && !url.starts_with('#') {
                format!("#{}", url)
            } else {
                url.to_string()
            });
        }
        i += 1;
    }
    None
}

/// Turn raw Word characters into tokens: resolve fields (HYPERLINK, TOC,
/// PAGEREF, PAGE, ...) into styled runs and drop field instructions / object
/// anchors inside field results.
fn process_doc_fields(raw: &[RawChar]) -> Vec<Tok> {
    let mut out = Vec::new();
    process_field_region(raw, 0, raw.len(), None, &mut out);
    out
}

fn process_field_region(
    raw: &[RawChar],
    start: usize,
    end: usize,
    link: Option<&str>,
    out: &mut Vec<Tok>,
) {
    let end = end.min(raw.len());
    let mut i = start;
    while i < end {
        let rc = &raw[i];
        if rc.ch == '\x13' {
            // Scan the field instruction up to its \x14 separator and find the
            // matching \x15 that closes the field (nested fields tracked).
            let mut j = i + 1;
            let mut instr = String::new();
            let mut depth = 1usize;
            let mut sep: Option<usize> = None;
            let mut field_end = end;
            while j < end {
                let ch = raw[j].ch;
                if ch == '\x13' {
                    depth += 1;
                } else if ch == '\x14' {
                    if depth == 1 && sep.is_none() {
                        sep = Some(j);
                    }
                } else if ch == '\x15' {
                    depth -= 1;
                    if depth == 0 {
                        field_end = j;
                        break;
                    }
                } else if depth == 1 && sep.is_none() {
                    instr.push(ch);
                }
                j += 1;
            }
            let res_start = match sep {
                Some(s) => s + 1,
                None => field_end,
            };
            let up = instr.trim().to_ascii_uppercase();
            let is_page = up == "PAGE"
                || up.starts_with("PAGE ")
                || up.starts_with("PAGE\\")
                || up.starts_with("PAGE \\");
            if is_page {
                let style = raw
                    .get(res_start)
                    .map(|r| r.style.clone())
                    .unwrap_or_default();
                let pprops = raw
                    .get(res_start)
                    .map(|r| r.pprops.clone())
                    .unwrap_or_default();
                let cp = raw.get(res_start).map(|r| r.cp).unwrap_or(rc.cp);
                out.push(Tok {
                    cp,
                    ch: '\0',
                    style,
                    pprops,
                    pic_fc: None,
                    field: Some("PAGE"),
                });
            } else {
                let child_link = match extract_hyperlink_url(&instr) {
                    Some(u) => Some(u),
                    None => link.map(|s| s.to_string()),
                };
                if res_start <= field_end {
                    process_field_region(raw, res_start, field_end, child_link.as_deref(), out);
                }
            }
            i = field_end + 1;
            continue;
        }
        if rc.ch == '\x14' || rc.ch == '\x15' || rc.ch == '\x08' {
            i += 1;
            continue;
        }
        let mut style = rc.style.clone();
        if let Some(url) = link {
            style.link = Some(url.to_string());
            style.normalize_empty();
        }
        out.push(Tok {
            cp: rc.cp,
            ch: rc.ch,
            style,
            pprops: rc.pprops.clone(),
            pic_fc: rc.pic_fc,
            field: None,
        });
        i += 1;
    }
}

fn png_dims(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() >= 24 && &b[0..8] == b"\x89PNG\r\n\x1a\n" && &b[12..16] == b"IHDR" {
        let w = u32::from_be_bytes([b[16], b[17], b[18], b[19]]);
        let h = u32::from_be_bytes([b[20], b[21], b[22], b[23]]);
        if w > 0 && h > 0 {
            return Some((w, h));
        }
    }
    None
}

fn png_end(b: &[u8], start: usize) -> Option<usize> {
    let mut pos = start + 8;
    while pos + 8 <= b.len() {
        let len = u32::from_be_bytes([b[pos], b[pos + 1], b[pos + 2], b[pos + 3]]) as usize;
        let typ = &b[pos + 4..pos + 8];
        let next = pos.checked_add(12)?.checked_add(len)?;
        if next > b.len() {
            return None;
        }
        if typ == b"IEND" {
            return Some(next);
        }
        pos = next;
    }
    None
}

fn jpeg_end(b: &[u8], start: usize) -> Option<usize> {
    let mut pos = start + 2;
    while pos + 2 <= b.len() {
        if b[pos] != 0xFF {
            pos += 1;
            continue;
        }
        let m = b[pos + 1];
        if m == 0xD9 {
            return Some(pos + 2);
        }
        if m == 0xD8 || m == 0x01 || (0xD0..=0xD7).contains(&m) {
            pos += 2;
            continue;
        }
        if pos + 4 > b.len() {
            return None;
        }
        let ln = u16::from_be_bytes([b[pos + 2], b[pos + 3]]) as usize;
        if ln < 2 {
            return None;
        }
        pos += 2 + ln;
    }
    None
}

fn scan_images_in(data: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    let png = b"\x89PNG\r\n\x1a\n";
    let mut i = 0usize;
    while i + 8 <= data.len() {
        if &data[i..i + 8] == png {
            if let Some(end) = png_end(data, i) {
                let bytes = data[i..end].to_vec();
                if !out.iter().any(|(_, b)| b == &bytes) {
                    out.push(("image/png".to_string(), bytes));
                }
                i = end;
                continue;
            }
        } else if data[i] == 0xFF && data[i + 1] == 0xD8 && data[i + 2] == 0xFF {
            if let Some(end) = jpeg_end(data, i) {
                let bytes = data[i..end].to_vec();
                if bytes.len() > 256 && !out.iter().any(|(_, b)| b == &bytes) {
                    out.push(("image/jpeg".to_string(), bytes));
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn image_blocks_from_bytes(images: &[(String, Vec<u8>)], assets: &mut HashMap<String, Asset>) -> Vec<Block> {
    let mut blocks = Vec::new();
    for (idx, (mime, bytes)) in images.iter().enumerate() {
        let n = idx + 1;
        let id = format!("img{}", n);
        let ext = if mime == "image/jpeg" { "jpg" } else { "png" };
        let (w, h) = if mime == "image/png" {
            png_dims(bytes).map(|(w, h)| (w as f64, h as f64)).unwrap_or((320.0, 200.0))
        } else {
            (320.0, 200.0)
        };
        let max_w = 650.0;
        let (dw, dh) = if w > max_w {
            (max_w, (h * max_w / w).max(1.0))
        } else {
            (w, h)
        };
        assets.insert(
            id.clone(),
            Asset {
                mime: mime.clone(),
                filename: format!("image{}.{}", n, ext),
                data_base64: base64::engine::general_purpose::STANDARD.encode(bytes),
                width: Some(dw),
                height: Some(dh),
            },
        );
        blocks.push(Block::Image {
            id: format!("img{}", 1000 + n),
            asset_id: id,
            width: dw,
            height: dh,
            align: "center".to_string(),
            alt: format!("image {}", n),
        });
    }
    blocks
}

/// Build an image block from the PICF record at `fc` in the Data stream.
fn image_block_from_picf(
    data: &[u8],
    fc: usize,
    idx: usize,
    align: &str,
    assets: &mut HashMap<String, Asset>,
) -> Option<Block> {
    if fc + 40 > data.len() {
        return None;
    }
    let lcb = read_u32(data, fc) as usize;
    if lcb < 40 {
        return None;
    }
    let end = fc.saturating_add(lcb).min(data.len());
    let rec = &data[fc..end];
    let images = scan_images_in(rec);
    let (mime, bytes) = images.into_iter().next()?;
    let ext = if mime == "image/jpeg" { "jpg" } else { "png" };
    let dxa = read_u16(data, fc + 28) as f64;
    let dya = read_u16(data, fc + 30) as f64;
    let mx = read_u16(data, fc + 32) as f64;
    let my = read_u16(data, fc + 34) as f64;
    let sx = if mx > 0.0 { mx / 1000.0 } else { 1.0 };
    let sy = if my > 0.0 { my / 1000.0 } else { 1.0 };
    let (nat_w, nat_h) = if mime == "image/png" {
        png_dims(&bytes).map(|(w, h)| (w as f64, h as f64)).unwrap_or((320.0, 200.0))
    } else {
        (320.0, 200.0)
    };
    let w_px = if dxa > 0.0 && mx > 0.0 { dxa * sx / 15.0 } else { nat_w };
    let h_px = if dya > 0.0 && my > 0.0 { dya * sy / 15.0 } else { nat_h };
    let id = format!("img{}", idx);
    assets.insert(
        id.clone(),
        Asset {
            mime: mime.clone(),
            filename: format!("image{}.{}", idx, ext),
            data_base64: base64::engine::general_purpose::STANDARD.encode(&bytes),
            width: Some(w_px),
            height: Some(h_px),
        },
    );
    Some(Block::Image {
        id: format!("img{}", 1000 + idx),
        asset_id: id,
        width: w_px,
        height: h_px,
        align: align.to_string(),
        alt: format!("image {}", idx),
    })
}

fn align_from_jc(jc: u8) -> &'static str {
    match jc {
        1 => "center",
        2 => "right",
        3 => "justify",
        _ => "left",
    }
}

struct ParaBuilder {
    runs: Vec<Run>,
    buf: String,
    buf_style: RunStyle,
    pprops: DocParaProps,
}

impl ParaBuilder {
    fn new() -> Self {
        ParaBuilder {
            runs: Vec::new(),
            buf: String::new(),
            buf_style: RunStyle::default(),
            pprops: DocParaProps::default(),
        }
    }
    fn flush_buf(&mut self) {
        if !self.buf.is_empty() {
            self.runs.push(Run {
                text: std::mem::take(&mut self.buf),
                style: self.buf_style.clone(),
            });
        }
    }
    fn push_char(&mut self, ch: char, style: &RunStyle) {
        if ch == '\n' || ch == '\t' {
            self.flush_buf();
            self.runs.push(Run {
                text: ch.to_string(),
                style: style.clone(),
            });
            return;
        }
        let same = self.buf.is_empty()
            || serde_json::to_string(&self.buf_style).ok() == serde_json::to_string(style).ok();
        if !same {
            self.flush_buf();
            self.buf_style = style.clone();
        } else if self.buf.is_empty() {
            self.buf_style = style.clone();
        }
        self.buf.push(ch);
    }
    fn push_field(&mut self, field: &str, style: &RunStyle) {
        self.flush_buf();
        let mut st = style.clone();
        st.page_field = Some(field.to_string());
        self.runs.push(Run {
            text: "1".to_string(),
            style: st,
        });
    }
    fn is_empty(&self) -> bool {
        self.runs.is_empty() && self.buf.trim().is_empty()
    }
    fn take_paragraph(&mut self) -> Block {
        self.flush_buf();
        let runs = compact_runs(std::mem::take(&mut self.runs));
        let align = align_from_jc(self.pprops.jc).to_string();
        let is_toc = runs.iter().any(|r| {
            r.style
                .link
                .as_deref()
                .map_or(false, |l| l.starts_with("#_Toc"))
        }) && runs.iter().any(|r| r.text.contains('\t'));
        let style = if is_toc {
            "toc"
        } else {
            match self.pprops.outlvl {
                0 => "h1",
                1 => "h2",
                2 => "h3",
                _ => "normal",
            }
        }
        .to_string();
        let mut fmt = ParaFmt::default();
        // Word paragraphs have no before/after spacing unless a style sets it.
        fmt.space_before = Some(self.pprops.space_before.unwrap_or(0) as f64 / 20.0);
        fmt.space_after = Some(self.pprops.space_after.unwrap_or(0) as f64 / 20.0);
        if let (Some(dya), Some(mult)) = (self.pprops.line_dya, self.pprops.line_mult) {
            if dya < 0 {
                fmt.line_exact_pt = Some((-dya as f64) / 20.0);
            } else if dya > 0 {
                if mult == 1 {
                    fmt.line_height = Some(dya as f64 / 240.0);
                } else {
                    fmt.line_exact_pt = Some(dya as f64 / 20.0);
                }
            }
        }
        if let Some(v) = self.pprops.ind_left {
            if v != 0 {
                // indent_left is carried on the paragraph itself below.
            }
        }
        if let Some(v) = self.pprops.ind_first {
            fmt.indent_first = Some(v as f64 / 15.0);
        }
        if let Some(v) = self.pprops.ind_right {
            fmt.indent_right = Some(v as f64 / 15.0);
        }
        if self.pprops.page_break_before {
            fmt.page_break_before = Some(true);
        }
        if self.pprops.keep_next {
            fmt.keep_next = Some(true);
        }
        if let Some(b) = &self.pprops.border_bottom {
            fmt.border_bottom = b.to_spec();
        }
        if !self.pprops.tabs.is_empty() {
            let tabs: Vec<TabStop> = self
                .pprops
                .tabs
                .iter()
                .map(|(pos, align, leader)| TabStop {
                    pos_px: *pos as f64 / 15.0,
                    align: match align {
                        1 => "center",
                        2 => "right",
                        _ => "left",
                    }
                    .to_string(),
                    leader: match leader {
                        1 => "dot",
                        2 => "dash",
                        _ => "",
                    }
                    .to_string(),
                })
                .collect();
            fmt.tabs = Some(tabs);
        }
        let fmt_opt = if fmt.is_empty() {
            None
        } else {
            Some(Box::new(fmt))
        };
        let indent_left = self.pprops.ind_left.map(|v| v as f64 / 15.0).filter(|v| *v != 0.0);
        self.pprops = DocParaProps::default();
        Block::Paragraph {
            id: String::new(),
            style,
            align,
            list: None,
            indent_left,
            fmt: fmt_opt,
            runs,
        }
    }
}

fn table_cell_fmt(row: &DocTableRow, r: usize, total_rows: usize, c: usize, cols: usize) -> CellFmt {
    let cell = row.cells.get(c);
    let table_border = |side: usize| -> Option<DocBorder> {
        // side: 0 top, 1 left, 2 bottom, 3 right
        let idx = match side {
            0 => {
                if r == 0 {
                    0
                } else {
                    4
                }
            }
            2 => {
                if r + 1 == total_rows {
                    2
                } else {
                    4
                }
            }
            1 => {
                if c == 0 {
                    1
                } else {
                    5
                }
            }
            _ => {
                if c + 1 == cols {
                    3
                } else {
                    5
                }
            }
        };
        row.table_borders[idx].clone()
    };
    let mut borders = CellBorders::default();
    for side in 0..4 {
        let mut border = cell
            .and_then(|cl| cl.borders[side].clone())
            .or_else(|| table_border(side));
        if let Some(b) = border.as_mut() {
            if let Some(colors) = row.side_colors.get(side) {
                if let Some(col) = colors.get(c).and_then(|x| *x) {
                    b.color = Some(col);
                }
            }
        }
        let spec = border.as_ref().and_then(|b| b.to_spec());
        match side {
            0 => borders.top = spec,
            1 => borders.left = spec,
            2 => borders.bottom = spec,
            _ => borders.right = spec,
        }
    }
    let pad = cell
        .map(|cl| {
            [
                cl.pad_top as f64 / 15.0,
                cl.pad_right as f64 / 15.0,
                cl.pad_bottom as f64 / 15.0,
                cl.pad_left as f64 / 15.0,
            ]
        })
        .unwrap_or([0.0, 108.0 / 15.0, 0.0, 108.0 / 15.0]);
    CellFmt {
        shading: cell.and_then(|cl| cl.shading.clone()),
        borders: Some(borders),
        padding: Some(pad),
        valign: cell.and_then(|cl| cl.valign.clone()),
    }
}

fn build_doc_blocks(
    toks: &[Tok],
    data: &[u8],
    assets: &mut HashMap<String, Asset>,
    section_break_cps: &[usize],
) -> (Vec<Block>, Vec<usize>) {
    let mut blocks: Vec<Block> = Vec::new();
    let mut section_starts: Vec<usize> = Vec::new();
    let mut para = ParaBuilder::new();
    let mut table_rows: Vec<Vec<TableCell>> = Vec::new();
    let mut table_row_props: Vec<Option<DocTableRow>> = Vec::new();
    let mut row_cells: Vec<TableCell> = Vec::new();
    let mut cell_blocks: Vec<Block> = Vec::new();
    let mut img_idx = 0usize;
    let mut table_cols = 0usize;

    let flush_table = |blocks: &mut Vec<Block>,
                       table_rows: &mut Vec<Vec<TableCell>>,
                       table_row_props: &mut Vec<Option<DocTableRow>>,
                       table_cols: &mut usize| {
        if table_rows.is_empty() {
            return;
        }
        let cols = table_rows.iter().map(|r| r.len()).max().unwrap_or(0);
        if cols > 0 {
            let mut rows = std::mem::take(table_rows);
            let props = std::mem::take(table_row_props);
            let total_rows = rows.len();
            for (ri, row) in rows.iter_mut().enumerate() {
                while row.len() < cols {
                    row.push(TableCell::empty());
                }
                let rp = props.get(ri).and_then(|p| p.as_ref());
                if let Some(rp) = rp {
                    for (ci, cell) in row.iter_mut().enumerate() {
                        let cf = table_cell_fmt(rp, ri, total_rows, ci, cols);
                        cell.fmt = Some(Box::new(cf));
                    }
                }
            }
            let first = props.first().and_then(|p| p.as_ref());
            let widths: Vec<f64> = first
                .map(|rp| {
                    rp.widths
                        .iter()
                        .map(|w| (*w as f64 / 15.0).max(1.0))
                        .collect()
                })
                .unwrap_or_default();
            let widths = if widths.len() == cols {
                widths
            } else {
                vec![1.0; cols]
            };
            let fmt = first.map(|rp| {
                Box::new(TableFmt {
                    width_px: rp.width.map(|w| w as f64 / 15.0),
                    align: Some(match rp.jc {
                        1 => "center",
                        2 => "right",
                        _ => "left",
                    }
                    .to_string()),
                })
            });
            let header = first.map(|rp| rp.is_header).unwrap_or(false);
            blocks.push(Block::Table {
                id: String::new(),
                header,
                widths,
                fmt,
                rows,
            });
        } else {
            table_rows.clear();
            table_row_props.clear();
        }
        *table_cols = 0;
    };

    for tok in toks.iter() {
        let ch = tok.ch;
        if let Some(field) = tok.field {
            para.pprops = tok.pprops.clone();
            para.push_field(field, &tok.style);
            continue;
        }
        match ch {
            '\x01' => {
                // Inline image anchor.
                let align = align_from_jc(tok.pprops.jc).to_string();
                let block = tok
                    .pic_fc
                    .and_then(|fc| image_block_from_picf(data, fc as usize, img_idx + 1, &align, assets));
                if let Some(block) = block {
                    if !para.is_empty() {
                        let b = para.take_paragraph();
                        if table_rows.is_empty() && row_cells.is_empty() {
                            blocks.push(b);
                        } else {
                            cell_blocks.push(b);
                        }
                    }
                    if table_rows.is_empty() && row_cells.is_empty() {
                        flush_table(&mut blocks, &mut table_rows, &mut table_row_props, &mut table_cols);
                        blocks.push(block);
                    } else {
                        cell_blocks.push(block);
                    }
                    img_idx += 1;
                }
            }
            '\r' => {
                para.pprops = tok.pprops.clone();
                let b = para.take_paragraph();
                let empty = b.as_paragraph().map(|p| p.runs.is_empty()).unwrap_or(true);
                if tok.pprops.in_table {
                    // A paragraph that only holds an inline picture has no extra line.
                    if !(empty && matches!(cell_blocks.last(), Some(Block::Image { .. }))) {
                        cell_blocks.push(b);
                    }
                } else {
                    flush_table(&mut blocks, &mut table_rows, &mut table_row_props, &mut table_cols);
                    if !(empty && matches!(blocks.last(), Some(Block::Image { .. }))) {
                        blocks.push(b);
                    }
                }
            }
            '\x07' => {
                para.pprops = tok.pprops.clone();
                let b = para.take_paragraph();
                let empty = b.as_paragraph().map(|p| p.runs.is_empty()).unwrap_or(true);
                let after_image = empty && matches!(cell_blocks.last(), Some(Block::Image { .. }));
                if (!empty && !after_image) || (cell_blocks.is_empty() && !tok.pprops.ttp) {
                    cell_blocks.push(b);
                }
                if tok.pprops.ttp {
                    // End of table row.
                    if !cell_blocks.is_empty() {
                        row_cells.push(TableCell {
                            blocks: std::mem::take(&mut cell_blocks),
                            align: None,
                            fmt: None,
                        });
                    }
                    if !row_cells.is_empty() {
                        table_rows.push(std::mem::take(&mut row_cells));
                        table_row_props.push(tok.pprops.table.as_deref().cloned());
                        table_cols = table_cols.max(1);
                    }
                } else {
                    // End of table cell.
                    let cell = TableCell {
                        blocks: if cell_blocks.is_empty() {
                            vec![Block::empty_paragraph()]
                        } else {
                            std::mem::take(&mut cell_blocks)
                        },
                        align: None,
                        fmt: None,
                    };
                    row_cells.push(cell);
                }
            }
            '\x0c' => {
                if !para.is_empty() {
                    let b = para.take_paragraph();
                    if table_rows.is_empty() && row_cells.is_empty() {
                        blocks.push(b);
                    } else {
                        cell_blocks.push(b);
                    }
                }
                flush_table(&mut blocks, &mut table_rows, &mut table_row_props, &mut table_cols);
                blocks.push(Block::Pagebreak { id: String::new() });
                if section_break_cps.contains(&tok.cp) {
                    section_starts.push(blocks.len());
                }
            }
            '\x0b' => {
                para.push_char('\n', &tok.style);
            }
            '\x02' | '\x03' | '\x04' | '\x05' | '\x06' | '\x08' | '\x0e' | '\x0f' => {}
            _ => {
                para.pprops = tok.pprops.clone();
                para.push_char(ch, &tok.style);
            }
        }
    }
    if !para.is_empty() {
        let b = para.take_paragraph();
        if !table_rows.is_empty() || !row_cells.is_empty() {
            cell_blocks.push(b);
        } else {
            blocks.push(b);
        }
    }
    if !cell_blocks.is_empty() || !row_cells.is_empty() {
        if !cell_blocks.is_empty() {
            row_cells.push(TableCell {
                blocks: cell_blocks,
                align: None,
                fmt: None,
            });
        }
        if !row_cells.is_empty() {
            table_rows.push(row_cells);
            table_row_props.push(None);
        }
    }
    flush_table(&mut blocks, &mut table_rows, &mut table_row_props, &mut table_cols);
    (blocks, section_starts)
}

struct SectionInfo {
    end_cp: usize,
    page: Page,
    header_range: (usize, usize),
    footer_range: (usize, usize),
    page_number_format: String,
    page_number_start: u32,
    page_number_restart: bool,
}

fn parse_sections(word: &[u8], table: &[u8]) -> Vec<SectionInfo> {
    let mut out: Vec<SectionInfo> = Vec::new();
    if word.len() < 0xD0 || table.len() < 8 {
        return out;
    }
    let fc = read_u32(word, 0xCA) as usize;
    let lcb = read_u32(word, 0xCE) as usize;
    if lcb < 16 || fc.checked_add(lcb).map_or(true, |e| e > table.len()) {
        return out;
    }
    let plc = &table[fc..fc + lcb];
    let n = (lcb - 4) / 16;
    if n == 0 {
        return out;
    }
    let hdd = {
        let fc = read_u32(word, 0xF2) as usize;
        let lcb = read_u32(word, 0xF6) as usize;
        if lcb >= 4 && fc.checked_add(lcb).map_or(false, |e| e <= table.len()) {
            let sl = &table[fc..fc + lcb];
            let ncps = (lcb - 4) / 4 + 1;
            (0..ncps).map(|i| read_u32(sl, i * 4) as usize).collect::<Vec<usize>>()
        } else {
            Vec::new()
        }
    };
    for i in 0..n {
        let end_cp = read_u32(plc, (i + 1) * 4) as usize;
        let sed = &plc[(n + 1) * 4 + i * 12..(n + 1) * 4 + (i + 1) * 12];
        let fc_sepx = read_u32(sed, 2) as usize;
        let mut page = Page::default();
        let mut nfc = 0u8;
        let mut restart = false;
        let mut start = 1u32;
        if fc_sepx > 0 && fc_sepx + 2 <= word.len() {
            let cb = read_u16(word, fc_sepx) as usize;
            let sep = &word[fc_sepx + 2..(fc_sepx + 2 + cb).min(word.len())];
            let mut j = 0usize;
            while j + 2 <= sep.len() {
                let sprm = read_u16(sep, j);
                j += 2;
                let spra = (sprm >> 13) & 7;
                let len = match spra {
                    0 | 1 => 1usize,
                    2 | 4 | 5 => 2,
                    3 => 4,
                    7 => 3,
                    _ => {
                        if j >= sep.len() {
                            break;
                        }
                        let cb2 = sep[j] as usize;
                        j += 1 + cb2;
                        continue;
                    }
                };
                if j + len > sep.len() {
                    break;
                }
                let val = &sep[j..j + len];
                j += len;
                match sprm {
                    0xB01F => page.width = read_u16(val, 0) as f64 / 15.0,
                    0xB020 => page.height = read_u16(val, 0) as f64 / 15.0,
                    0xB021 => page.margin_left = read_u16(val, 0) as f64 / 15.0,
                    0xB022 => page.margin_right = read_u16(val, 0) as f64 / 15.0,
                    0x9023 => page.margin_top = (read_u16(val, 0) as i16).max(0) as f64 / 15.0,
                    0x9024 => page.margin_bottom = (read_u16(val, 0) as i16).max(0) as f64 / 15.0,
                    0xB017 => page.header = read_u16(val, 0) as f64 / 15.0,
                    0xB018 => page.footer = read_u16(val, 0) as f64 / 15.0,
                    0x300E => {
                        if !val.is_empty() {
                            nfc = val[0];
                        }
                    }
                    0x3011 => restart = !val.is_empty() && val[0] != 0,
                    0x501C => start = read_u16(val, 0) as u32,
                    0x7044 => {
                        if val.len() >= 4 {
                            start = read_u32(val, 0);
                        }
                    }
                    _ => {}
                }
            }
        }
        let (header_range, footer_range) = {
            let base = 6 + i * 6;
            let h = if base + 1 < hdd.len() {
                (hdd[base + 1], hdd[base + 2])
            } else {
                (0, 0)
            };
            let f = if base + 3 < hdd.len() {
                (hdd[base + 3], hdd[base + 4])
            } else {
                (0, 0)
            };
            (h, f)
        };
        out.push(SectionInfo {
            end_cp,
            page,
            header_range,
            footer_range,
            page_number_format: if nfc == 2 { "lowerRoman".to_string() } else { "decimal".to_string() },
            page_number_start: start.max(1),
            page_number_restart: restart,
        });
    }
    out
}

fn story_blocks(
    raw: &[RawChar],
    ccp_text: usize,
    range: (usize, usize),
    data: &[u8],
    assets: &mut HashMap<String, Asset>,
) -> Vec<Block> {
    let (a, b) = range;
    if b <= a {
        return Vec::new();
    }
    let lo = ccp_text + a;
    let hi = ccp_text + b;
    let slice: Vec<RawChar> = raw
        .iter()
        .filter(|r| r.cp >= lo && r.cp < hi)
        .cloned()
        .collect();
    if slice.is_empty() {
        return Vec::new();
    }
    let toks = process_doc_fields(&slice);
    let (mut blocks, _) = build_doc_blocks(&toks, data, assets, &[]);
    while matches!(blocks.last(), Some(Block::Paragraph { runs, .. }) if runs.is_empty() || runs.iter().all(|r| r.text.trim().is_empty() && r.style.page_field.is_none())) {
        blocks.pop();
    }
    blocks
}

fn read_binary_doc(data: &[u8]) -> Result<(DocModel, Vec<String>), String> {
    let cfb = parse_cfb(data).map_err(|e| format!("invalid .doc: {}", e))?;
    let word = cfb_stream(data, &cfb, "WordDocument")
        .ok_or_else(|| "WordDocument stream not found in .doc".to_string())?;
    let flags = if word.len() >= 12 {
        read_u16(&word, 0x0A)
    } else {
        0
    };
    let table_name = if flags & 0x0200 != 0 {
        "1Table"
    } else {
        "0Table"
    };
    let table = cfb_stream(data, &cfb, table_name)
        .or_else(|| cfb_stream(data, &cfb, "0Table"))
        .or_else(|| cfb_stream(data, &cfb, "1Table"))
        .unwrap_or_default();
    let data_stream = cfb_stream(data, &cfb, "Data").unwrap_or_default();
    let mut warnings = Vec::new();
    warnings.push(crate::t!("cmd.serve.ndoc_warn_doc_legacy"));
    let mut doc = DocModel::default();
    doc.format = "doc".to_string();

    let ccp_text = if word.len() >= 0x50 {
        read_u32(&word, 0x4C) as usize
    } else {
        0
    };
    let sections_info = parse_sections(&word, &table);

    let mut assets: HashMap<String, Asset> = HashMap::new();
    if let Some(raw_chars) = extract_rich_chars(&word, &table, &data_stream) {
        let main_raw: Vec<RawChar> = raw_chars
            .iter()
            .filter(|r| ccp_text == 0 || r.cp < ccp_text)
            .cloned()
            .collect();
        let section_break_cps: Vec<usize> = if sections_info.len() > 1 {
            sections_info
                .iter()
                .take(sections_info.len() - 1)
                .map(|s| s.end_cp.saturating_sub(1))
                .collect()
        } else {
            Vec::new()
        };
        let toks = process_doc_fields(&main_raw);
        let (mut blocks, section_starts) =
            build_doc_blocks(&toks, &data_stream, &mut assets, &section_break_cps);
        // Append any images that had no anchor in the text.
        let anchor_count = toks.iter().filter(|t| t.ch == '\x01' && t.pic_fc.is_some()).count();
        let scanned = scan_images_in(&data_stream);
        if anchor_count == 0 && !scanned.is_empty() {
            let fallback = image_blocks_from_bytes(&scanned, &mut assets);
            blocks.extend(fallback);
        }
        if blocks.is_empty() {
            blocks.push(Block::empty_paragraph());
        }
        if sections_info.len() > 1 {
            let mut sections: Vec<Section> = Vec::new();
            for (i, info) in sections_info.iter().enumerate() {
                let header = story_blocks(&raw_chars, ccp_text, info.header_range, &data_stream, &mut assets);
                let footer = story_blocks(&raw_chars, ccp_text, info.footer_range, &data_stream, &mut assets);
                let start_block = if i == 0 {
                    0
                } else {
                    section_starts.get(i - 1).copied().unwrap_or(0)
                };
                sections.push(Section {
                    start_block,
                    page: info.page.clone(),
                    header,
                    footer,
                    page_number_format: info.page_number_format.clone(),
                    page_number_start: info.page_number_start,
                    page_number_restart: info.page_number_restart,
                });
            }
            doc.page = sections[0].page.clone();
            doc.sections = Some(sections);
        } else if let Some(info) = sections_info.first() {
            doc.page = info.page.clone();
        }
        doc.blocks = blocks;
        doc.assets = assets;
        return Ok((doc, warnings));
    }

    // Fallback: plain text extraction.
    let mut text = extract_word_text(&word, &table).unwrap_or_default();
    if text.trim().is_empty() {
        text = naive_word_text(&word);
    }
    doc.blocks = plain_text_blocks(&clean_word_text(&text));
    let scanned = scan_images_in(&data_stream);
    if !scanned.is_empty() {
        let fallback = image_blocks_from_bytes(&scanned, &mut assets);
        doc.blocks.extend(fallback);
    }
    doc.assets = assets;
    Ok((doc, warnings))
}

fn extract_word_text(word: &[u8], table: &[u8]) -> Option<String> {
    if word.len() < 0x1AA || table.is_empty() {
        return None;
    }
    let fc_clx = read_u32(word, 0x01A2) as usize;
    let lcb_clx = read_u32(word, 0x01A6) as usize;
    if lcb_clx == 0 || fc_clx.checked_add(lcb_clx)? > table.len() {
        return None;
    }
    let clx = &table[fc_clx..fc_clx + lcb_clx];
    let mut p = 0usize;
    let mut piece_start = None;
    while p < clx.len() {
        match clx[p] {
            0x01 => {
                p += 1;
                if p + 2 > clx.len() {
                    return None;
                }
                let cb = read_u16(clx, p) as usize;
                p += 2 + cb;
            }
            0x02 => {
                p += 1;
                if p + 4 > clx.len() {
                    return None;
                }
                let lcb = read_u32(clx, p) as usize;
                p += 4;
                if p + lcb > clx.len() || lcb < 4 {
                    return None;
                }
                piece_start = Some((p, lcb));
                break;
            }
            _ => return None,
        }
    }
    let (pt_off, pt_len) = piece_start?;
    let n = (pt_len - 4) / 12;
    if n == 0 {
        return None;
    }
    let cps_off = pt_off;
    let pcds_off = cps_off + (n + 1) * 4;
    if pcds_off + n * 8 > clx.len() {
        return None;
    }
    let mut out = String::new();
    for i in 0..n {
        let cp_start = read_u32(clx, cps_off + i * 4) as usize;
        let cp_end = read_u32(clx, cps_off + (i + 1) * 4) as usize;
        if cp_end <= cp_start {
            continue;
        }
        let count = cp_end - cp_start;
        let pcd = pcds_off + i * 8;
        if pcd + 8 > clx.len() {
            break;
        }
        let fc_raw = read_u32(clx, pcd + 2);
        let compressed = fc_raw & 0x4000_0000 != 0;
        let fc = (fc_raw & !0x4000_0000) as usize;
        if compressed {
            let off = fc / 2;
            if off + count > word.len() {
                continue;
            }
            for &b in &word[off..off + count] {
                out.push(cp1252_char(b));
            }
        } else {
            let off = fc;
            if off + count * 2 > word.len() {
                continue;
            }
            let units: Vec<u16> = (0..count).map(|k| read_u16(word, off + k * 2)).collect();
            out.push_str(&String::from_utf16_lossy(&units));
        }
    }
    Some(out)
}

fn naive_word_text(word: &[u8]) -> String {
    // Last-resort text extraction from the WordDocument stream: scan UTF-16LE
    // runs (handles CJK text) and printable ASCII runs.
    let mut utf16_runs: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut i = 0usize;
    while i + 1 < word.len() {
        let u = read_u16(word, i);
        let ok = u == 0x09
            || u == 0x0A
            || u == 0x0D
            || (u >= 0x20 && u != 0xFFFF && !(0xE000..=0xF8FF).contains(&u));
        if ok {
            cur.push(if u == 0x0D { '\n' } else { char::from_u32(u as u32).unwrap_or(' ') });
        } else {
            if cur.chars().filter(|c| !c.is_whitespace()).count() >= 4 {
                utf16_runs.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
        i += 2;
    }
    if cur.chars().filter(|c| !c.is_whitespace()).count() >= 4 {
        utf16_runs.push(cur);
    }
    if !utf16_runs.is_empty() {
        return utf16_runs.join("\n");
    }
    let mut out = String::new();
    let start = 0x800.min(word.len());
    let mut i = start;
    while i < word.len() {
        let b = word[i];
        if b == b'\r' {
            out.push('\n');
            i += 1;
        } else if (0x20..0x7F).contains(&b) || b == b'\t' {
            out.push(b as char);
            i += 1;
        } else {
            i += 1;
        }
    }
    out
}

fn clean_word_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\r' => out.push('\n'),
            '\x07' | '\x0b' => out.push('\t'),
            '\x0c' => out.push('\n'),
            c if (c as u32) < 0x20 && c != '\n' && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

// ── RTF reading ──────────────────────────────────────────────────────────

#[derive(Clone)]
struct RtfState {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    font_size: Option<f64>,
    color_idx: usize,
    align: String,
}

impl Default for RtfState {
    fn default() -> Self {
        RtfState {
            bold: false,
            italic: false,
            underline: false,
            strike: false,
            font_size: None,
            color_idx: 0,
            align: "left".to_string(),
        }
    }
}

fn rtf_hex_color(colors: &[String], idx: usize) -> Option<String> {
    if idx == 0 {
        return None;
    }
    colors.get(idx - 1).cloned()
}

fn parse_rtf(text: &str) -> DocModel {
    let colors = parse_rtf_colors(text);
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut stack: Vec<(bool, RtfState)> = Vec::new();
    let mut skip = false;
    let mut state = RtfState::default();
    let mut paragraphs: Vec<Block> = Vec::new();
    let mut runs: Vec<Run> = Vec::new();
    let mut buf = String::new();

    let flush_run = |runs: &mut Vec<Run>, buf: &mut String, state: &RtfState| {
        if buf.is_empty() {
            return;
        }
        let style = RunStyle {
            font_family: None,
            font_size_pt: state.font_size,
            bold: if state.bold { Some(true) } else { None },
            italic: if state.italic { Some(true) } else { None },
            underline: if state.underline { Some(true) } else { None },
            strike: if state.strike { Some(true) } else { None },
            color: rtf_hex_color(&colors, state.color_idx),
            highlight: None,
            link: None,
                    font_family_ea: None,
            page_field: None,
};
        runs.push(Run {
            text: std::mem::take(buf),
            style,
        });
    };

    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                flush_run(&mut runs, &mut buf, &state);
                stack.push((skip, state.clone()));
                i += 1;
            }
            b'}' => {
                flush_run(&mut runs, &mut buf, &state);
                if let Some((old_skip, old_state)) = stack.pop() {
                    skip = old_skip;
                    state = old_state;
                }
                i += 1;
            }
            b'\\' => {
                i += 1;
                if i >= bytes.len() {
                    break;
                }
                let c = bytes[i];
                if c == b'\\' || c == b'{' || c == b'}' {
                    if !skip {
                        buf.push(c as char);
                    }
                    i += 1;
                } else if c == b'\'' {
                    if i + 2 < bytes.len() {
                        let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("00");
                        if let Ok(v) = u8::from_str_radix(hex, 16) {
                            if !skip {
                                buf.push(cp1252_char(v));
                            }
                        }
                        i += 3;
                    } else {
                        i += 1;
                    }
                } else if c == b'*' {
                    skip = true;
                    i += 1;
                } else if c == b'~' {
                    if !skip {
                        buf.push('\u{00A0}');
                    }
                    i += 1;
                } else if c == b'-' {
                    i += 1;
                } else if c == b'\n' || c == b'\r' {
                    i += 1;
                } else if c.is_ascii_alphabetic() {
                    let start = i;
                    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word = std::str::from_utf8(&bytes[start..i]).unwrap_or("");
                    let mut sign = 1i32;
                    let num_start = i;
                    if i < bytes.len() && bytes[i] == b'-' {
                        sign = -1;
                        i += 1;
                    }
                    let digits_start = i;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                    let has_param = i > digits_start;
                    let param: i32 = if has_param {
                        std::str::from_utf8(&bytes[digits_start..i])
                            .ok()
                            .and_then(|s| s.parse::<i32>().ok())
                            .unwrap_or(0)
                            * sign
                    } else {
                        0
                    };
                    let _ = num_start;
                    if i < bytes.len() && bytes[i] == b' ' {
                        i += 1;
                    }
                    let dest = matches!(
                        word,
                        "fonttbl"
                            | "colortbl"
                            | "stylesheet"
                            | "info"
                            | "pict"
                            | "object"
                            | "listtable"
                            | "listoverridetable"
                            | "header"
                            | "headerl"
                            | "headerr"
                            | "headerf"
                            | "footer"
                            | "footerl"
                            | "footerr"
                            | "footerf"
                            | "generator"
                            | "themedata"
                            | "colorschememapping"
                            | "latentstyles"
                            | "datastore"
                            | "xmlnstbl"
                            | "rsidtbl"
                            | "mmathPr"
                            | "filetbl"
                            | "revtbl"
                            | "fldinst"
                            | "shp"
                            | "shpinst"
                    );
                    if dest {
                        skip = true;
                        continue;
                    }
                    if skip {
                        continue;
                    }
                    match word {
                        "par" | "sect" => {
                            flush_run(&mut runs, &mut buf, &state);
                            let mut para = Paragraph {
                                id: String::new(),
                                style: "normal".to_string(),
                                align: state.align.clone(),
                                list: None,
                                indent_left: None,
                                runs: std::mem::take(&mut runs),
                                                            fmt: None,
};
                            if para.runs.is_empty() {
                                para.runs.push(Run::plain(""));
                            }
                            paragraphs.push(block_para(para));
                            state.align = "left".to_string();
                        }
                        "line" => buf.push('\n'),
                        "tab" => buf.push('\t'),
                        "cell" => buf.push('\t'),
                        "row" => {
                            flush_run(&mut runs, &mut buf, &state);
                            paragraphs.push(block_para(Paragraph {
                                id: String::new(),
                                style: "normal".to_string(),
                                align: "left".to_string(),
                                list: None,
                                indent_left: None,
                                runs: std::mem::take(&mut runs),
                                                            fmt: None,
}));
                        }
                        "pard" => {
                            state.align = "left".to_string();
                        }
                        "ql" => state.align = "left".to_string(),
                        "qc" => state.align = "center".to_string(),
                        "qr" => state.align = "right".to_string(),
                        "qj" => state.align = "justify".to_string(),
                        "plain" => {
                            let align = state.align.clone();
                            state = RtfState::default();
                            state.align = align;
                        }
                        "b" => state.bold = if has_param { param != 0 } else { true },
                        "i" => state.italic = if has_param { param != 0 } else { true },
                        "ul" => state.underline = if has_param { param != 0 } else { true },
                        "ulnone" => state.underline = false,
                        "strike" => state.strike = if has_param { param != 0 } else { true },
                        "fs" => {
                            if param > 0 {
                                state.font_size = Some(param as f64 / 2.0);
                            }
                        }
                        "cf" => state.color_idx = param.max(0) as usize,
                        "u" => {
                            let code = if param < 0 {
                                (param + 65536) as u32
                            } else {
                                param as u32
                            };
                            if let Some(ch) = char::from_u32(code) {
                                buf.push(ch);
                            }
                            // Skip the fallback character following \uN.
                            if i < bytes.len() && bytes[i] != b'\\' && bytes[i] != b'{' && bytes[i] != b'}' {
                                i += 1;
                            }
                        }
                        _ => {}
                    }
                } else {
                    i += 1;
                }
            }
            b'\r' | b'\n' => {
                i += 1;
            }
            _ => {
                if !skip {
                    // Decode one UTF-8 character from raw RTF text.
                    let rest = &text[i..];
                    if let Some(ch) = rest.chars().next() {
                        if ch != '\\' && ch != '{' && ch != '}' {
                            buf.push(ch);
                            i += ch.len_utf8();
                            continue;
                        }
                    }
                }
                i += 1;
            }
        }
    }
    flush_run(&mut runs, &mut buf, &state);
    if !runs.is_empty() || paragraphs.is_empty() {
        let mut para = Paragraph {
            id: String::new(),
            style: "normal".to_string(),
            align: state.align.clone(),
            list: None,
            indent_left: None,
            runs,
                    fmt: None,
};
        if para.runs.is_empty() {
            para.runs.push(Run::plain(""));
        }
        paragraphs.push(block_para(para));
    }
    let mut doc = DocModel::default();
    doc.format = "doc".to_string();
    doc.blocks = paragraphs;
    doc
}

fn parse_rtf_colors(text: &str) -> Vec<String> {
    let mut colors = Vec::new();
    let Some(pos) = text.find("\\colortbl") else {
        return colors;
    };
    let rest = &text[pos + "\\colortbl".len()..];
    let mut r = 0u8;
    let mut g = 0u8;
    let mut b = 0u8;
    let mut any = false;
    let mut i = 0usize;
    let bytes = rest.as_bytes();
    while i < bytes.len() {
        match bytes[i] {
            b'}' => break,
            b'\\' => {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let word = std::str::from_utf8(&bytes[start..i]).unwrap_or("");
                let mut num = 0u32;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    num = num * 10 + (bytes[i] - b'0') as u32;
                    i += 1;
                }
                match word {
                    "red" => {
                        r = num.min(255) as u8;
                        any = true;
                    }
                    "green" => {
                        g = num.min(255) as u8;
                        any = true;
                    }
                    "blue" => {
                        b = num.min(255) as u8;
                        any = true;
                    }
                    _ => {}
                }
                if i < bytes.len() && bytes[i] == b' ' {
                    i += 1;
                }
            }
            b';' => {
                if any {
                    colors.push(format!("#{:02x}{:02x}{:02x}", r, g, b));
                }
                r = 0;
                g = 0;
                b = 0;
                any = false;
                i += 1;
            }
            _ => i += 1,
        }
    }
    colors
}

fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

// ── RTF writing ──────────────────────────────────────────────────────────

fn rtf_escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '\n' => out.push_str("\\line "),
            '\t' => out.push_str("\\tab "),
            c if (c as u32) < 0x20 => {}
            c if (c as u32) < 0x7F => out.push(c),
            c => {
                let mut units = [0u16; 2];
                for u in c.encode_utf16(&mut units) {
                    let n = *u as i32;
                    let signed = if n > 32767 { n - 65536 } else { n };
                    out.push_str(&format!("\\u{}?", signed));
                }
            }
        }
    }
    out
}

fn collect_colors(doc: &DocModel) -> Vec<String> {
    let mut out = Vec::new();
    let mut add = |c: &Option<String>| {
        if let Some(h) = c {
            if let Some(norm) = super::model::normalize_hex(h) {
                if !out.contains(&norm) {
                    out.push(norm);
                }
            }
        }
    };
    fn walk_blocks(blocks: &[Block], add: &mut impl FnMut(&Option<String>)) {
        for b in blocks {
            match b {
                Block::Paragraph { runs, .. } => {
                    for r in runs {
                        add(&r.style.color);
                        add(&r.style.highlight);
                    }
                }
                Block::Table { rows, .. } => {
                    for row in rows {
                        for cell in row {
                            walk_blocks(&cell.blocks, add);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    walk_blocks(&doc.blocks, &mut add);
    out
}

fn rtf_run_controls(style: &RunStyle, color_idx: Option<usize>, heading_size: Option<f64>) -> String {
    let mut s = String::new();
    let size = style.font_size_pt.or(heading_size);
    if let Some(sz) = size {
        let half = (sz * 2.0).round().clamp(2.0, 400.0) as i32;
        s.push_str(&format!("\\fs{} ", half));
    }
    if style.bold == Some(true) {
        s.push_str("\\b ");
    }
    if style.italic == Some(true) {
        s.push_str("\\i ");
    }
    if style.underline == Some(true) {
        s.push_str("\\ul ");
    }
    if style.strike == Some(true) {
        s.push_str("\\strike ");
    }
    if let Some(ci) = color_idx {
        s.push_str(&format!("\\cf{} ", ci));
    }
    s
}

fn write_rtf_runs(out: &mut String, runs: &[Run], colors: &[String], heading_size: Option<f64>) {
    for run in runs {
        if run.text.is_empty() {
            continue;
        }
        let color_idx = run
            .style
            .color
            .as_deref()
            .and_then(super::model::normalize_hex)
            .and_then(|c| colors.iter().position(|x| x == &c))
            .map(|i| i + 1);
        let controls = rtf_run_controls(&run.style, color_idx, heading_size);
        out.push('{');
        out.push_str(&controls);
        out.push_str(&rtf_escape(&run.text));
        out.push('}');
    }
}

fn write_rtf_paragraph(
    out: &mut String,
    p: &Paragraph,
    colors: &[String],
    counters: &mut HashMap<u8, usize>,
) {
    let (heading_size, bold_heading): (Option<f64>, bool) = match p.style.as_str() {
        "title" => (Some(28.0), true),
        "h1" => (Some(20.0), true),
        "h2" => (Some(16.0), true),
        "h3" => (Some(13.0), true),
        _ => (None, false),
    };
    let align = match p.align.as_str() {
        "center" => "\\qc",
        "right" => "\\qr",
        "justify" => "\\qj",
        _ => "\\ql",
    };
    out.push_str("\\pard\\plain");
    out.push_str(align);
    let mut prefix = String::new();
    if let Some(li) = &p.list {
        let level = li.level.min(5) as usize;
        let indent = (level as i32 + 1) * 360;
        out.push_str(&format!("\\li{} \\fi-240 ", indent));
        if li.kind == "number" {
            let counter = counters.entry(li.level).or_insert(0);
            *counter += 1;
            let n = li.start.unwrap_or(0).max(0) as usize + *counter - 1;
            prefix = format!("{}. ", n.max(1));
        } else {
            let bullet = match level {
                0 => "\u{2022} ",
                1 => "o ",
                _ => "\u{25AA} ",
            };
            prefix = bullet.to_string();
        }
    } else {
        counters.clear();
    }
    if let Some(left) = p.indent_left {
        if left > 0.0 {
            out.push_str(&format!("\\li{} ", (left * 20.0).round() as i32));
        }
    }
    if let Some(sz) = heading_size {
        let half = (sz * 2.0).round() as i32;
        out.push_str(&format!("\\fs{} ", half));
    }
    if bold_heading {
        out.push_str("\\b ");
    }
    if !prefix.is_empty() {
        out.push_str(&rtf_escape(&prefix));
    }
    write_rtf_runs(out, &p.runs, colors, heading_size);
    out.push_str("\\par\n");
}

fn write_rtf_table(out: &mut String, table: &Table, colors: &[String]) {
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
    let total_twips = 9360.0; // ~6.5in
    let mut cellx = Vec::new();
    let mut acc = 0.0;
    for w in &weights {
        acc += w / sum * total_twips;
        cellx.push(acc.round() as i32);
    }
    for (ri, row) in table.rows.iter().enumerate() {
        out.push_str("\\trowd\\trgaph108\\trleft0");
        if ri == 0 && table.header {
            out.push_str("\\trhdr");
        }
        for x in &cellx {
            out.push_str(&format!("\\cellx{}", x));
        }
        out.push('\n');
        for cell in row {
            out.push_str("\\pard\\intbl\\ql ");
            for (bi, b) in cell.blocks.iter().enumerate() {
                if bi > 0 {
                    out.push_str("\\par ");
                }
                if let Block::Paragraph { runs, .. } = b {
                    let bold = ri == 0 && table.header;
                    if bold {
                        out.push_str("\\b ");
                    }
                    write_rtf_runs(out, runs, colors, None);
                    if bold {
                        out.push_str("\\b0 ");
                    }
                }
            }
            out.push_str("\\cell ");
        }
        out.push_str("\\row\n");
    }
}

pub fn write_doc(doc: &DocModel) -> Result<(Vec<u8>, Vec<String>), String> {
    let colors = collect_colors(doc);
    let mut out = String::from(
        "{\\rtf1\\ansi\\ansicpg1252\\deff0{\\fonttbl{\\f0 Calibri;}}\n",
    );
    out.push_str(&format!(
        "\\paperw{}\\paperh{}\\margl{}\\margr{}\\margt{}\\margb{}\n",
        (doc.page.width * 20.0).round() as i32,
        (doc.page.height * 20.0).round() as i32,
        (doc.page.margin_left * 20.0).round() as i32,
        (doc.page.margin_right * 20.0).round() as i32,
        (doc.page.margin_top * 20.0).round() as i32,
        (doc.page.margin_bottom * 20.0).round() as i32
    ));
    if !colors.is_empty() {
        out.push_str("{\\colortbl;");
        for c in &colors {
            let h = c.trim_start_matches('#');
            let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0);
            out.push_str(&format!("\\red{}\\green{}\\blue{};", r, g, b));
        }
        out.push_str("}\n");
    }
    let mut warnings = Vec::new();
    let mut counters: HashMap<u8, usize> = HashMap::new();
    for block in &doc.blocks {
        match block {
            Block::Paragraph {
                style,
                align,
                list,
                indent_left,
                runs,
                ..
            } => {
                let p = Paragraph {
                    id: String::new(),
                    style: style.clone(),
                    align: align.clone(),
                    list: list.clone(),
                    indent_left: *indent_left,
                    runs: runs.clone(),
                                    fmt: None,
};
                write_rtf_paragraph(&mut out, &p, &colors, &mut counters);
            }
            Block::Table {
                header,
                widths,
                rows,
                ..
            } => {
                counters.clear();
                let tbl = Table {
                    id: String::new(),
                    header: *header,
                    widths: widths.clone(),
                    rows: rows.clone(),
                                    fmt: None,
};
                write_rtf_table(&mut out, &tbl, &colors);
            }
            Block::Image { .. } => {
                if !warnings.contains(&crate::t!("cmd.serve.ndoc_warn_doc_images")) {
                    warnings.push(crate::t!("cmd.serve.ndoc_warn_doc_images"));
                }
            }
            Block::Pagebreak { .. } => out.push_str("\\page\n"),
        }
    }
    out.push('}');
    Ok((out.into_bytes(), warnings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::model::{ListInfo, Page};

    #[test]
    fn rtf_roundtrip_preserves_text_and_basic_formatting() {
        let mut doc = DocModel::default();
        doc.format = "doc".to_string();
        doc.page = Page::default();
        doc.blocks = vec![
            block_para(Paragraph {
                id: "p1".into(),
                style: "h1".into(),
                align: "center".into(),
                list: None,
                indent_left: None,
                runs: vec![Run {
                    text: "Title".into(),
                    style: RunStyle {
                        bold: Some(true),
                        color: Some("#1f4e79".into()),
                        ..Default::default()
                    },
                }],
                            fmt: None,
}),
            block_para(Paragraph {
                id: "p2".into(),
                style: "normal".into(),
                align: "left".into(),
                list: Some(ListInfo {
                    kind: "bullet".into(),
                    level: 0,
                    start: None, ..Default::default() }),
                indent_left: None,
                runs: vec![
                    Run::plain("Plain "),
                    Run {
                        text: "italic".into(),
                        style: RunStyle {
                            italic: Some(true),
                            underline: Some(true),
                            ..Default::default()
                        },
                    },
                ],
                            fmt: None,
}),
            block_table(Table {
                id: "t1".into(),
                header: true,
                widths: vec![1.0, 1.0],
                rows: vec![
                    vec![
                        TableCell {
                            blocks: vec![block_para(Paragraph {
                                id: "c1".into(),
                                style: "normal".into(),
                                align: "left".into(),
                                list: None,
                                indent_left: None,
                                runs: vec![Run::plain("A")],
                                                            fmt: None,
})],
                            align: None,
                                                    fmt: None,
},
                        TableCell {
                            blocks: vec![block_para(Paragraph {
                                id: "c2".into(),
                                style: "normal".into(),
                                align: "left".into(),
                                list: None,
                                indent_left: None,
                                runs: vec![Run::plain("B")],
                                                            fmt: None,
})],
                            align: None,
                                                    fmt: None,
},
                    ],
                    vec![
                        TableCell {
                            blocks: vec![block_para(Paragraph {
                                id: "c3".into(),
                                style: "normal".into(),
                                align: "left".into(),
                                list: None,
                                indent_left: None,
                                runs: vec![Run::plain("1")],
                                                            fmt: None,
})],
                            align: None,
                                                    fmt: None,
},
                        TableCell {
                            blocks: vec![block_para(Paragraph {
                                id: "c4".into(),
                                style: "normal".into(),
                                align: "left".into(),
                                list: None,
                                indent_left: None,
                                runs: vec![Run::plain("2")],
                                                            fmt: None,
})],
                            align: None,
                                                    fmt: None,
},
                    ],
                ],
                            fmt: None,
}),
        ];
        let (bytes, warnings) = write_doc(&doc).unwrap();
        assert!(warnings.is_empty());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.doc");
        std::fs::write(&path, &bytes).unwrap();
        let (read, _) = read_doc(&path).unwrap();
        assert_eq!(read.format, "doc");
        let text: Vec<String> = read
            .blocks
            .iter()
            .filter_map(|b| b.as_paragraph().map(|p| p.text()))
            .collect();
        assert!(text.iter().any(|t| t.contains("Title")));
        assert!(text.iter().any(|t| t.contains("Plain") && t.contains("italic")));
        assert!(text.iter().any(|t| t.contains("A") && t.contains("B")));
        // Bold + color survive RTF round-trip on the title.
        let title = read.blocks[0].as_paragraph().unwrap();
        assert_eq!(title.runs[0].style.bold, Some(true));
        assert_eq!(title.runs[0].style.color.as_deref(), Some("#1f4e79"));
    }

    #[test]
    fn html_renamed_to_doc_is_readable() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("page.doc");
        std::fs::write(
            &path,
            "<html><body><table><tr><td>Hello</td><td>World</td></tr></table></body></html>",
        )
        .unwrap();
        let (doc, _) = read_doc(&path).unwrap();
        let text: String = doc
            .blocks
            .iter()
            .filter_map(|b| b.as_paragraph().map(|p| p.text()))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("Hello"));
        assert!(text.contains("World"));
    }

    #[test]
    fn extracts_text_from_binary_word_piece_table() {
        // Minimal WordDocument stream with a FIB pointing at a 1-piece CLX.
        let mut word = vec![0u8; 0x800];
        word[0x0A..0x0C].copy_from_slice(&0x0200u16.to_le_bytes()); // use 1Table
        word[0x01A2..0x01A6].copy_from_slice(&7u32.to_le_bytes()); // fcClx (nonzero!)
        word[0x01A6..0x01AA].copy_from_slice(&21u32.to_le_bytes()); // lcbClx (whole CLX)
        let text_off = 0x400usize;
        word[text_off..text_off + 5].copy_from_slice(b"Hello");
        // CLX: Pcdt(0x02) + lcb(16) + CP[0]=0, CP[1]=5 + PCD(fc compressed)
        let mut table = vec![0u8; 7]; // padding before the CLX
        table.push(0x02);
        table.extend_from_slice(&16u32.to_le_bytes());
        table.extend_from_slice(&0u32.to_le_bytes());
        table.extend_from_slice(&5u32.to_le_bytes());
        let fc = 0x4000_0000u32 | ((text_off as u32) * 2);
        let mut pcd = [0u8; 8];
        pcd[2..6].copy_from_slice(&fc.to_le_bytes());
        table.extend_from_slice(&pcd);
        let extracted = extract_word_text(&word, &table).unwrap();
        assert_eq!(extracted, "Hello");
    }

    #[test]
    fn write_doc_warns_when_dropping_images() {
        let mut doc = DocModel::default();
        doc.format = "doc".to_string();
        doc.assets.insert(
            "img1".into(),
            Asset {
                mime: "image/png".into(),
                filename: "a.png".into(),
                data_base64: "iVBORw0KGgo=".into(),
                width: None,
                height: None,
            },
        );
        doc.blocks.push(Block::Image {
            id: "i1".into(),
            asset_id: "img1".into(),
            width: 100.0,
            height: 100.0,
            align: "center".into(),
            alt: "pic".into(),
        });
        let (_bytes, warnings) = write_doc(&doc).unwrap();
        assert!(!warnings.is_empty());
    }

    fn raw_ch(ch: char) -> RawChar {
        RawChar {
            cp: 0,
            ch,
            style: RunStyle::default(),
            pprops: DocParaProps::default(),
            pic_fc: None,
        }
    }

    fn raw_str(s: &str) -> Vec<RawChar> {
        s.chars().map(raw_ch).collect()
    }

    #[test]
    fn toc_fields_render_clean_text_and_bookmark_links() {
        // Nested fields like Word's TOC: outer TOC field whose result contains
        // HYPERLINK and PAGEREF fields. Instructions must not leak into text.
        let raw = raw_str(concat!(
            "\u{13} TOC \\o \"1-3\" \\h \\z \\u \u{14}",
            "\u{13} HYPERLINK \\l \"_Toc1\" \u{14}一、项目背景\u{15}\t",
            "\u{13} PAGEREF _Toc1 \\h \u{14}5\u{15}\r",
            "\u{15}",
            "\u{13} HYPERLINK \"https://example.com/a\" \\o \"tip\" \u{14}site\u{15}",
        ));
        let toks = process_doc_fields(&raw);
        let text: String = toks.iter().map(|t| t.ch).collect();
        assert_eq!(text, "一、项目背景\t5\rsite");
        assert!(!text.contains("HYPERLINK"));
        assert!(!text.contains("PAGEREF"));
        assert_eq!(toks[0].style.link.as_deref(), Some("#_Toc1"));
        assert_eq!(toks[3].style.link.as_deref(), Some("#_Toc1"));
        let site = toks.last().unwrap();
        assert_eq!(site.style.link.as_deref(), Some("https://example.com/a"));
    }

    #[test]
    fn hyperlink_instruction_url_handling() {
        assert_eq!(
            extract_hyperlink_url(" HYPERLINK \\l \"_Toc248774068\" ").as_deref(),
            Some("#_Toc248774068")
        );
        assert_eq!(
            extract_hyperlink_url(" HYPERLINK \"https://example.com/x y\" \\o \"tip\" ").as_deref(),
            Some("https://example.com/x y")
        );
        assert_eq!(
            extract_hyperlink_url(" HYPERLINK \"\\\\\\\\server\\\\share\\\\file\" ").as_deref(),
            Some("\\\\server\\share\\file")
        );
        assert_eq!(extract_hyperlink_url(" PAGEREF _Toc1 \\h "), None);
    }

    fn push_lpstd(out: &mut Vec<u8>, base: [u16; 5], name: &str, upx: &[Vec<u8>]) {
        let mut std = Vec::new();
        for w in base {
            std.extend_from_slice(&w.to_le_bytes());
        }
        let units: Vec<u16> = name.encode_utf16().collect();
        std.extend_from_slice(&(units.len() as u16).to_le_bytes());
        for u in &units {
            std.extend_from_slice(&u.to_le_bytes());
        }
        std.extend_from_slice(&0u16.to_le_bytes());
        for blob in upx {
            std.extend_from_slice(&(blob.len() as u16).to_le_bytes());
            std.extend_from_slice(blob);
            if blob.len() % 2 == 1 {
                std.push(0);
            }
        }
        out.extend_from_slice(&(std.len() as u16).to_le_bytes());
        out.extend_from_slice(&std);
    }

    fn upx_papx(istd: u16, sprms: &[u8]) -> Vec<u8> {
        let mut blob = Vec::new();
        blob.extend_from_slice(&istd.to_le_bytes());
        blob.extend_from_slice(sprms);
        blob
    }

    #[test]
    fn tab_sprm_parses_positions_then_descriptors() {
        let mut tabs = Vec::new();
        // cb=8, cDel=0, cAdd=2, positions 4706/9411, descriptors 0x01 (center) 0x02 (right)
        let val = [0x08, 0x00, 0x02, 0x62, 0x12, 0xc3, 0x24, 0x01, 0x02];
        parse_tab_sprm(&val, &mut tabs);
        assert_eq!(tabs, vec![(4706, 1, 0), (9411, 2, 0)]);
    }

    #[test]
    fn border_colors_use_rgb_bytes_with_auto_flag() {
        assert_eq!(colorref_rgb(&[0xd9, 0xe2, 0xec, 0x00]), Some([0xd9, 0xe2, 0xec]));
        assert_eq!(colorref_rgb(&[0x00, 0x00, 0x00, 0xff]), None);
        assert_eq!(colorref_rgb(&[0xff, 0xff, 0xff, 0xff]), None);
        assert_eq!(colorref_hex(&[0x0e, 0x74, 0x90, 0x00]).as_deref(), Some("#0e7490"));
    }

    #[test]
    fn stylesheet_resolves_inherited_sizes_and_headings() {
        // Build a minimal STSH with Normal (10.5pt) and Heading 1 (16pt bold,
        // outline level 0) based on Normal.
        let mut stsh = Vec::new();
        // LPStshi: cbStshi = 18, STSHI: cstd=2, cbSTDBaseInFile=10, flags=1, ...
        stsh.extend_from_slice(&18u16.to_le_bytes());
        stsh.extend_from_slice(&2u16.to_le_bytes());
        stsh.extend_from_slice(&10u16.to_le_bytes());
        stsh.extend_from_slice(&1u16.to_le_bytes());
        stsh.extend_from_slice(&0u16.to_le_bytes());
        stsh.extend_from_slice(&15u16.to_le_bytes());
        stsh.extend_from_slice(&0u16.to_le_bytes());
        stsh.extend_from_slice(&[0u8; 6]); // ftcAsci/FE/Other
        // Normal: sti=0, stk=1, istdBase=0xFFF, cupx=2
        push_lpstd(
            &mut stsh,
            [0x6000, 0xFFF1, 0x0002, 0, 0],
            "Normal",
            &[upx_papx(0, &[]), vec![0x43, 0x4A, 21, 0]],
        );
        // Heading 1: sti=1, stk=1, base=0, cupx=2, papx outlvl=0, chpx hps=32 bold
        let h1_chpx = vec![0x43, 0x4A, 32, 0, 0x35, 0x08, 0x01];
        push_lpstd(
            &mut stsh,
            [0x6001, 0x0001, 0x0002, 0, 0],
            "Heading 1",
            &[upx_papx(1, &[0x40, 0x26, 0x00]), h1_chpx],
        );
        let mut word = vec![0u8; 0xAA];
        let lcb = stsh.len() as u32;
        word[0xA2..0xA6].copy_from_slice(&0u32.to_le_bytes());
        word[0xA6..0xAA].copy_from_slice(&lcb.to_le_bytes());
        let styles = parse_doc_styles(&word, &stsh);
        assert_eq!(styles.styles.len(), 2);
        let (p0, c0) = styles.resolve(0);
        assert_eq!(p0.outlvl, 9);
        assert_eq!(c0.hps, Some(21));
        assert!(!c0.bold);
        let (p1, c1) = styles.resolve(1);
        assert_eq!(p1.outlvl, 0);
        assert_eq!(c1.hps, Some(32));
        assert!(c1.bold);
        assert_eq!(styles.heading_from_name(1), Some(0));
    }
}

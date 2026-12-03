//! Record readers: whitespace/FS text, CSV/TSV, JSON Lines and JSON.

use super::error::QelError;
use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputFormat {
    Text,
    Csv,
    Tsv,
    JsonLines,
    Json,
}

#[derive(Debug, Clone)]
pub(crate) struct ReaderOptions {
    pub format: InputFormat,
    pub fs: String,
    pub rs: String,
    pub header: bool,
}

impl Default for ReaderOptions {
    fn default() -> Self {
        Self {
            format: InputFormat::Text,
            fs: " ".to_string(),
            rs: "\n".to_string(),
            header: false,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Record {
    pub raw: String,
    pub fields: Vec<String>,
    pub names: Option<Vec<String>>,
}

/// Read all records for one input source. Headers are consumed per source,
/// matching how awk resets FNR and headers for each file.
pub(crate) fn read_records(text: &str, opts: &ReaderOptions) -> Result<Vec<Record>, QelError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    match opts.format {
        InputFormat::Text => read_text(text, opts),
        InputFormat::Csv => read_delimited(text, opts, ','),
        InputFormat::Tsv => read_delimited(text, opts, '\t'),
        InputFormat::JsonLines => read_json_lines(text, opts),
        InputFormat::Json => read_json(text, opts),
    }
}

/// Split a raw text record using FS. FS `" "` means runs of whitespace;
/// `""` means one character per field; everything else is an ERE.
pub(crate) fn split_fields(raw: &str, fs: &str) -> Result<Vec<String>, QelError> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    if fs == " " {
        return Ok(raw.split_whitespace().map(str::to_string).collect());
    }
    if fs.is_empty() {
        return Ok(raw.chars().map(|c| c.to_string()).collect());
    }
    let re = Regex::new(fs)
        .map_err(|e| QelError::input(format!("invalid field separator regex '{fs}': {e}")))?;
    Ok(re.split(raw).map(str::to_string).collect())
}

fn read_text(text: &str, opts: &ReaderOptions) -> Result<Vec<Record>, QelError> {
    let raw_records = split_records(text, &opts.rs);
    let mut records = Vec::new();
    let mut names: Option<Vec<String>> = None;
    for (i, raw) in raw_records.iter().enumerate() {
        let fields = split_fields(raw, &opts.fs)?;
        if i == 0 && opts.header {
            names = Some(fields);
            continue;
        }
        records.push(Record {
            raw: raw.clone(),
            fields,
            names: names.clone(),
        });
    }
    Ok(records)
}

fn split_records<'a>(text: &'a str, rs: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    if rs == "\n" {
        let mut lines: Vec<String> = text
            .split('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line).to_string())
            .collect();
        if text.ends_with('\n') {
            lines.pop();
        }
        return lines;
    }
    if rs.is_empty() {
        // Paragraph mode: blank lines separate records, and newlines within a
        // paragraph become spaces (the POSIX awk behaviour).
        let normalized = text.replace("\r\n", "\n");
        let mut out = Vec::new();
        let mut current: Vec<&str> = Vec::new();
        for line in normalized.split('\n') {
            if line.trim().is_empty() {
                if !current.is_empty() {
                    out.push(current.join(" "));
                    current.clear();
                }
            } else {
                current.push(line);
            }
        }
        if !current.is_empty() {
            out.push(current.join(" "));
        }
        return out;
    }
    let mut parts: Vec<String> = text.split(rs).map(str::to_string).collect();
    if text.ends_with(rs) {
        parts.pop();
    }
    parts
}

fn read_delimited(text: &str, opts: &ReaderOptions, delim: char) -> Result<Vec<Record>, QelError> {
    let rows = parse_delimited(text, delim)?;
    let mut records = Vec::new();
    let mut names: Option<Vec<String>> = None;
    for (i, row) in rows.into_iter().enumerate() {
        if i == 0 && opts.header {
            names = Some(row);
            continue;
        }
        let raw = row.join(&delim.to_string());
        records.push(Record {
            raw,
            fields: row,
            names: names.clone(),
        });
    }
    Ok(records)
}

/// RFC-4180-style parser with doubled quotes and embedded newlines.
fn parse_delimited(text: &str, delim: char) -> Result<Vec<Vec<String>>, QelError> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = normalized.chars().peekable();
    let mut in_quotes = false;
    let mut quoted_field = false;

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            '"' if field.is_empty() && !quoted_field => {
                in_quotes = true;
                quoted_field = true;
            }
            c if c == delim => {
                row.push(std::mem::take(&mut field));
                quoted_field = false;
            }
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                quoted_field = false;
            }
            other => field.push(other),
        }
    }
    if in_quotes {
        return Err(QelError::input("unterminated quoted field"));
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

fn read_json_lines(text: &str, opts: &ReaderOptions) -> Result<Vec<Record>, QelError> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let value: serde_json::Value = serde_json::from_str(line)
            .map_err(|e| QelError::input(format!("JSON on line {}: {e}", i + 1)))?;
        out.push(json_record(line.to_string(), &value, opts.header)?);
    }
    Ok(out)
}

fn read_json(text: &str, opts: &ReaderOptions) -> Result<Vec<Record>, QelError> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| QelError::input(format!("invalid JSON: {e}")))?;
    let mut out = Vec::new();
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                let raw = serde_json::to_string(&item).unwrap_or_else(|_| "null".to_string());
                out.push(json_record(raw, &item, opts.header)?);
            }
        }
        other => {
            let raw = text.trim().to_string();
            out.push(json_record(raw, &other, opts.header)?);
        }
    }
    Ok(out)
}

fn json_record(raw: String, value: &serde_json::Value, header: bool) -> Result<Record, QelError> {
    match value {
        serde_json::Value::Object(map) => {
            let names: Vec<String> = map.keys().cloned().collect();
            let fields: Vec<String> = map.values().map(json_field).collect();
            Ok(Record {
                raw,
                fields,
                names: header.then_some(names),
            })
        }
        serde_json::Value::Array(values) => Ok(Record {
            raw,
            fields: values.iter().map(json_field).collect(),
            names: None,
        }),
        scalar => Ok(Record {
            raw,
            fields: vec![json_field(scalar)],
            names: None,
        }),
    }
}

fn json_field(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_opts() -> ReaderOptions {
        ReaderOptions::default()
    }

    #[test]
    fn whitespace_fields_skip_runs() {
        let recs = read_records("  a  b\tc \n\n", &text_opts()).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].fields, vec!["a", "b", "c"]);
        assert!(recs[1].fields.is_empty());
        assert!(split_fields("", ",").unwrap().is_empty());
    }

    #[test]
    fn fs_regex_and_trailing_empty_fields() {
        assert_eq!(split_fields("a,b,", ",").unwrap(), vec!["a", "b", ""]);
        assert_eq!(
            split_fields("a1b22c", "[0-9]+").unwrap(),
            vec!["a", "b", "c"]
        );
    }

    #[test]
    fn leading_bom_is_ignored() {
        let recs = read_records("\u{feff}a b\n", &text_opts()).unwrap();
        assert_eq!(recs[0].fields, vec!["a", "b"]);
    }

    #[test]
    fn header_is_consumed_per_source() {
        let opts = ReaderOptions {
            header: true,
            fs: ",".into(),
            ..ReaderOptions::default()
        };
        let recs = read_records("name,age\na,10\nb,20\n", &opts).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].fields, vec!["a", "10"]);
        assert_eq!(
            recs[0].names.as_ref().unwrap(),
            &vec!["name".to_string(), "age".to_string()]
        );
    }

    #[test]
    fn csv_handles_quotes_and_newlines() {
        let opts = ReaderOptions {
            format: InputFormat::Csv,
            header: true,
            ..ReaderOptions::default()
        };
        let recs = read_records("name,note\n\"a, b\",\"line\none\"\n", &opts).unwrap();
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0].fields, vec!["a, b", "line\none"]);
        assert_eq!(recs[0].raw, "a, b,line\none");
    }

    #[test]
    fn json_lines_expose_object_columns() {
        let opts = ReaderOptions {
            format: InputFormat::JsonLines,
            header: true,
            ..ReaderOptions::default()
        };
        let recs = read_records("{\"a\":1,\"b\":\"x\"}\n{\"a\":2,\"b\":\"y\"}\n", &opts).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].fields, vec!["1", "x"]);
        assert_eq!(
            recs[0].names.as_ref().unwrap(),
            &vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn json_array_becomes_records() {
        let opts = ReaderOptions {
            format: InputFormat::Json,
            ..ReaderOptions::default()
        };
        let recs = read_records("[{\"a\":1},{\"a\":2}]", &opts).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[1].fields, vec!["2"]);
    }
}

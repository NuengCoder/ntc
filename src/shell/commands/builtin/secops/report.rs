//! Security report written into the current directory, as Markdown or JSON.

use super::{audit, firewall, hardening, overview, ports, users, Section, util};
use std::path::{Path, PathBuf};

/// One collected report: the same sections feed both output formats.
pub(super) struct Report {
    generated: String,
    stamp: String,
    host: String,
    user: String,
    sections: Vec<Section>,
}

impl Report {
    /// Run every check once and keep the results.
    pub(super) fn collect() -> Self {
        let now = chrono::Local::now();
        let host = sysinfo::System::host_name().unwrap_or_else(|| "unknown".to_string());

        let mut sections: Vec<Section> = Vec::new();
        sections.extend(overview::sections());
        sections.push(Section::new("Firewall", firewall::status_lines()));
        sections.extend(hardening::sections());
        sections.extend(ports::sections());
        sections.extend(users::sections());
        sections.extend(audit::sections(30));
        sections.push(Section::new(
            "Host / Port Scan",
            vec![
                "Not included: a scan needs a target. Run `secops`, then `scan <host>`."
                    .to_string(),
            ],
        ));

        Self {
            generated: now.format("%Y-%m-%d %H:%M:%S").to_string(),
            stamp: now.format("%Y%m%d_%H%M%S").to_string(),
            host,
            user: util::current_user(),
            sections,
        }
    }

    /// `secops_report_<stamp>.md`.
    pub(super) fn write_markdown(&self, dir: &Path) -> Result<PathBuf, String> {
        let path = dir.join(format!("secops_report_{}.md", self.stamp));
        write(&path, self.markdown())
    }

    /// `secops_report_<stamp>.json`.
    pub(super) fn write_json(&self, dir: &Path) -> Result<PathBuf, String> {
        let path = dir.join(format!("secops_report_{}.json", self.stamp));
        write(&path, self.json())
    }

    /// `secops_report_<stamp>.csv`.
    pub(super) fn write_csv(&self, dir: &Path) -> Result<PathBuf, String> {
        let path = dir.join(format!("secops_report_{}.csv", self.stamp));
        write(&path, self.csv())
    }

    fn markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("# Security Operations Report\n\n");
        out.push_str(&format!("- Generated: {}\n", self.generated));
        out.push_str(&format!("- Host: {}\n", self.host));
        out.push_str(&format!("- User: {}\n\n", self.user));

        for section in &self.sections {
            out.push_str(&format!("## {}\n\n```text\n", section.title));
            for line in &section.lines {
                out.push_str(line);
                out.push('\n');
            }
            out.push_str("```\n\n");
        }
        out
    }

    /// Two columns, `section,line`: one row per reported line, so a
    /// spreadsheet can filter on the section name.
    fn csv(&self) -> String {
        let mut out = String::from("section,line\n");
        let mut row = |section: &str, line: &str| {
            out.push_str(&csv_field(section));
            out.push(',');
            out.push_str(&csv_field(line));
            out.push('\n');
        };
        row("Report", &format!("Generated: {}", self.generated));
        row("Report", &format!("Host: {}", self.host));
        row("Report", &format!("User: {}", self.user));
        for section in &self.sections {
            for line in &section.lines {
                row(&section.title, line);
            }
        }
        out
    }

    fn json(&self) -> String {
        let sections: Vec<serde_json::Value> = self
            .sections
            .iter()
            .map(|section| serde_json::json!({ "title": &section.title, "lines": &section.lines }))
            .collect();
        let value = serde_json::json!({
            "title": "Security Operations Report",
            "generated": &self.generated,
            "host": &self.host,
            "user": &self.user,
            "sections": sections,
        });
        serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
    }
}

/// Quote a CSV field when it holds a comma, a quote or a line break.
fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn write(path: &Path, content: String) -> Result<PathBuf, String> {
    std::fs::write(path, content)
        .map_err(|error| format!("cannot write {}: {}", path.display(), error))?;
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Report {
        Report {
            generated: "2026-01-01 00:00:00".into(),
            stamp: "20260101_000000".into(),
            host: "test-host".into(),
            user: "tester".into(),
            sections: vec![Section::new("Firewall", vec!["Domain profile: ON".into()])],
        }
    }

    #[test]
    fn markdown_has_front_matter_and_fenced_sections() {
        let text = sample().markdown();
        assert!(text.starts_with("# Security Operations Report"));
        assert!(text.contains("- Host: test-host"));
        assert!(text.contains("## Firewall"));
        assert!(text.contains("```text\nDomain profile: ON\n```"));
    }

    #[test]
    fn csv_has_a_header_and_one_row_per_line() {
        let text = sample().csv();
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("section,line"));
        assert_eq!(lines.next(), Some("Report,Generated: 2026-01-01 00:00:00"));
        assert_eq!(lines.next(), Some("Report,Host: test-host"));
        assert_eq!(lines.next(), Some("Report,User: tester"));
        assert_eq!(lines.next(), Some("Firewall,Domain profile: ON"));
    }

    #[test]
    fn csv_quotes_commas_and_quotes() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn json_has_front_matter_and_sections() {
        let value: serde_json::Value = serde_json::from_str(&sample().json()).unwrap();
        assert_eq!(value["host"], "test-host");
        assert_eq!(value["user"], "tester");
        assert_eq!(value["sections"][0]["title"], "Firewall");
        assert_eq!(value["sections"][0]["lines"][0], "Domain profile: ON");
    }
}

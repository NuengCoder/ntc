#[cfg(not(target_os = "android"))]
mod docx;
mod html;
mod json;
mod md;
#[cfg(not(target_os = "android"))]
mod pdf;
mod txt;
#[cfg(not(target_os = "android"))]
mod xlsx;

#[cfg(not(target_os = "android"))]
pub use docx::generate_docx_report;
pub use html::HtmlReportGenerator;
pub use json::JsonReportGenerator;
pub use md::MarkdownReportGenerator;
#[cfg(not(target_os = "android"))]
pub use pdf::generate_pdf_report;
pub use txt::generate_txt_report;
#[cfg(not(target_os = "android"))]
pub use xlsx::generate_xlsx_report;

use crate::config::Config;
use crate::filetype::{is_supported_format_with_config, FormatConfig};
use crate::t;
use anyhow::{bail, Result};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

thread_local! {
    /// Ignore rules for the report being generated on this thread. Every
    /// generator builds its own tree, so the filters travel with the report
    /// call instead of through seven generator signatures.
    static ACTIVE_IGNORES: std::cell::RefCell<crate::explorer::IgnoreRules> =
        std::cell::RefCell::new(crate::explorer::IgnoreRules::default());
}

struct ActiveIgnores(crate::explorer::IgnoreRules);

impl Drop for ActiveIgnores {
    fn drop(&mut self) {
        ACTIVE_IGNORES.with(|slot| *slot.borrow_mut() = std::mem::take(&mut self.0));
    }
}

fn enter_ignores(rules: &crate::explorer::IgnoreRules) -> ActiveIgnores {
    ACTIVE_IGNORES
        .with(|slot| ActiveIgnores(std::mem::replace(&mut *slot.borrow_mut(), rules.clone())))
}

/// Hide entries matched by the active `report project` ignore flags.
pub(crate) fn prune_report_ignores(tree: &mut crate::explorer::TreeNode) {
    ACTIVE_IGNORES.with(|rules| {
        let rules = rules.borrow();
        crate::explorer::prune_tree_by_ignores(tree, &rules);
    });
}

pub(crate) fn report_entry_ignored(name: &str, is_dir: bool) -> bool {
    ACTIVE_IGNORES.with(|rules| rules.borrow().matches(name, is_dir))
}

/// Size of `dir` with the active report ignore rules applied.
pub(crate) fn report_target_size(dir: &Path) -> u64 {
    ACTIVE_IGNORES
        .with(|rules| crate::explorer::calculate_target_size_filtered(dir, true, &rules.borrow()))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReportFormat {
    Txt,
    Html,
    Json,
    Md,
    Pdf,
    Docx,
    Xlsx,
}

impl ReportFormat {
    #[allow(dead_code)] // retained public API
    pub fn from_extension(filename: &str) -> Self {
        let path = Path::new(filename);
        match path.extension().and_then(|e| e.to_str()) {
            Some("html" | "htm") => ReportFormat::Html,
            Some("json") => ReportFormat::Json,
            Some("md" | "markdown") => ReportFormat::Md,
            Some("pdf") => ReportFormat::Pdf,
            Some("docx") => ReportFormat::Docx,
            Some("xlsx") => ReportFormat::Xlsx,
            _ => ReportFormat::Txt,
        }
    }

    pub fn extension(&self) -> &str {
        match self {
            ReportFormat::Txt => "txt",
            ReportFormat::Html => "html",
            ReportFormat::Json => "json",
            ReportFormat::Md => "md",
            ReportFormat::Pdf => "pdf",
            ReportFormat::Docx => "docx",
            ReportFormat::Xlsx => "xlsx",
        }
    }

    #[allow(dead_code)] // retained public API
    pub fn is_binary(&self) -> bool {
        #[cfg(not(target_os = "android"))]
        {
            matches!(
                self,
                ReportFormat::Pdf | ReportFormat::Docx | ReportFormat::Xlsx
            )
        }
        #[cfg(target_os = "android")]
        {
            false
        }
    }
}

/// Walk files in a directory, skipping ignored directories, and classify
/// each file as supported (text) or unsupported (binary/ignored).
/// Returns (supported_paths, unsupported_paths), both sorted.
pub(crate) fn collect_report_files(
    dir_path: &Path,
    max_depth: usize,
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let eff = Config::effective_igcare();
    let fmt_cfg = FormatConfig::from_both();

    let walker = WalkDir::new(dir_path)
        .max_depth(max_depth)
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            if e.file_type().is_dir() {
                let name = e.file_name().to_string_lossy().to_lowercase();
                if report_entry_ignored(&name, true) {
                    return false;
                }
                return !eff.dir_ignored(&name);
            }
            true
        });

    let mut supported = Vec::new();
    let mut unsupported = Vec::new();

    for entry in walker.filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if report_entry_ignored(&entry.file_name().to_string_lossy(), false) {
                continue;
            }
            let path = entry.path().to_path_buf();
            if is_supported_format_with_config(&path, &fmt_cfg) {
                supported.push(path);
            } else {
                unsupported.push(path);
            }
        }
    }

    supported.sort();
    unsupported.sort();
    (supported, unsupported)
}

#[allow(dead_code)] // retained public API
pub fn generate_report(dir_path: &Path, format: ReportFormat) -> Result<String> {
    let dir_name = dir_path
        .file_name()
        .map(|n| n.to_string_lossy())
        .unwrap_or_else(|| std::borrow::Cow::Borrowed("root"));
    let output_filename = format!("{}.{}", dir_name, format.extension());
    let output_path = crate::output::build_output_path(&output_filename);

    generate_report_to(dir_path, format, &output_path.to_string_lossy())
}

/// [`generate_report_to`] with the `report project` ignore flags applied to
/// both the rendered tree and the collected file list.
pub fn generate_report_to_filtered(
    dir_path: &Path,
    format: ReportFormat,
    output_file: &str,
    ignore: &crate::explorer::IgnoreRules,
) -> Result<String> {
    let _guard = enter_ignores(ignore);
    generate_report_to(dir_path, format, output_file)
}

pub fn generate_report_to(
    dir_path: &Path,
    format: ReportFormat,
    output_file: &str,
) -> Result<String> {
    let output_path = std::path::Path::new(output_file).to_path_buf();

    match format {
        ReportFormat::Txt => {
            generate_txt_report(dir_path, &output_path)?;
        }
        ReportFormat::Html => {
            HtmlReportGenerator::generate(dir_path, &output_path, None)?;
        }
        ReportFormat::Json => {
            JsonReportGenerator::generate(dir_path, &output_path, true, None)?;
        }
        ReportFormat::Md => {
            MarkdownReportGenerator::generate(dir_path, &output_path, None)?;
        }
        #[cfg(not(target_os = "android"))]
        ReportFormat::Pdf => {
            generate_pdf_report(dir_path, &output_path)?;
        }
        #[cfg(not(target_os = "android"))]
        ReportFormat::Docx => {
            generate_docx_report(dir_path, &output_path)?;
        }
        #[cfg(not(target_os = "android"))]
        ReportFormat::Xlsx => {
            generate_xlsx_report(dir_path, &output_path)?;
        }
        #[cfg(target_os = "android")]
        ReportFormat::Pdf | ReportFormat::Docx | ReportFormat::Xlsx => {
            bail!(
                "{} report format is not supported on Android",
                format.extension().to_uppercase()
            );
        }
    }

    println!("{}", t!("report.saved_to", output_path.display()));
    Ok(output_path.to_string_lossy().to_string())
}

// Add this function to generate report as string (for clipboard)
#[allow(dead_code)] // retained public API
pub fn generate_report_to_string(dir_path: &Path, format: ReportFormat) -> Result<String> {
    if format.is_binary() {
        bail!(
            "{} report cannot be copied to clipboard (binary format)",
            format.extension().to_uppercase()
        );
    }
    // Create a temporary file
    let temp_dir = std::env::temp_dir();
    let temp_filename = format!("ntc_temp_{}.{}", std::process::id(), format.extension());
    let temp_path = temp_dir.join(temp_filename);

    // Generate report to temp file using existing function
    generate_report_to(dir_path, format, &temp_path.to_string_lossy())?;

    // Read the content
    let content = std::fs::read_to_string(&temp_path)?;

    // Clean up temp file
    let _ = std::fs::remove_file(temp_path);

    Ok(content)
}

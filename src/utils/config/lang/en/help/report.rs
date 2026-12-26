use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.report.title".into(), "REPORT COMMANDS:".into());

    m.insert(
        "help.report.project".into(),
        "report project <fmt> [path] --name <file> ## Project report saved under <file>".into(),
    );

    m.insert(
        "help.report.clip".into(),
        "report clip <n> ## Show clipboard history entry in full".into(),
    );

    m.insert(
        "help.report.example1".into(),
        "report project html . --name docs/project ## HTML report with a collapsible tree saved as docs/project.html".into(),
    );

    m.insert("help.report.example2".into(), "report clip 1".into());
    m.insert("help.report.note".into(), "Formats: txt, json, md, html, pdf, docx, xlsx; supports ignore flags (-if/-ie/-id/-i).".into());
    m.insert("help.report.example3".into(), "report project json . --name docs/project ## JSON report".into());
    m.insert("help.report.example4".into(), "report project md src --name reports/src ## Markdown report".into());
    m.insert("help.report.example5".into(), "report clip 2 ## Show clipboard entry 2 in full".into());
}

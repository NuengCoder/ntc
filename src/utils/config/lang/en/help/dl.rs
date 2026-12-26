use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.dl.title".into(), "DL COMMAND:".into());

    m.insert(
        "help.dl.usage".into(),
        "dl <url> [-o <file>] ## Download a file with progress".into(),
    );

    m.insert(
        "help.dl.example1".into(),
        "dl https://example.com/file.zip ## Download with progress".into(),
    );
    m.insert("help.dl.usage_resume".into(), "dl <url> --resume ## Start and resume a staged download".into());
    m.insert("help.dl.usage_resume_pick".into(), "dl --resume ## Pick an unfinished download to continue".into());
    m.insert("help.dl.usage_stop".into(), "dl --stop ## Pick a running download and stop it".into());
    m.insert("help.dl.usage_history".into(), "dl --history ## Show the download history".into());
    m.insert("help.dl.usage_cancel".into(), "dl --cancel <number|url> ## Remove a history record".into());
    m.insert("help.dl.example2".into(), "dl https://example.com/file.zip -o myfile.zip ## Download with a custom name".into());
    m.insert("help.dl.example3".into(), "dl https://example.com/big.iso --resume ## Start a resumable download".into());
    m.insert("help.dl.example4".into(), "dl --resume ## Continue an unfinished download".into());
    m.insert("help.dl.example5".into(), "dl --stop ## Stop a running download".into());
    m.insert("help.dl.example6".into(), "dl --history ## Show past downloads".into());
    m.insert("help.dl.example7".into(), "dl --cancel 2 ## Remove record number 2".into());
}

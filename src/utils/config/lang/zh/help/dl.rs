use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.dl.title".into(), "DL 命令：".into());

    m.insert(
        "help.dl.usage".into(),
        "dl <url> [-o <file>] ## 下载文件并显示进度".into(),
    );

    m.insert(
        "help.dl.example1".into(),
        "dl https://example.com/file.zip ## 下载并显示进度".into(),
    );
    m.insert("help.dl.usage_resume".into(), "dl <url> --resume ## 开始和恢复分阶段下载".into());
    m.insert("help.dl.usage_resume_pick".into(), "dl --resume ## 选择未完成的下载继续".into());
    m.insert("help.dl.usage_stop".into(), "dl --stop ## 选择一个正在运行的下载并将其停止".into());
    m.insert("help.dl.usage_history".into(), "dl --history ## 显示下载历史记录".into());
    m.insert("help.dl.usage_cancel".into(), "dl --cancel <number|url> ## 删除一条历史记录".into());
    m.insert("help.dl.example2".into(), "dl https://example.com/file.zip -o myfile.zip ## 使用自定义名称下载".into());
    m.insert("help.dl.example3".into(), "dl https://example.com/big.iso --resume ## 开始可断点下载".into());
    m.insert("help.dl.example4".into(), "dl --resume ## 继续未完成的下载".into());
    m.insert("help.dl.example5".into(), "dl --stop ## 停止正在运行的下载".into());
    m.insert("help.dl.example6".into(), "dl --history ## 显示过去的下载".into());
    m.insert("help.dl.example7".into(), "dl --cancel 2 ## 删除2号记录".into());
}

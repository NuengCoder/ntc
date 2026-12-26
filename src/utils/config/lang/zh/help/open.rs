use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.open.title".into(), "OPEN 命令：".into());

    m.insert(
        "help.open.usage".into(),
        "open [-e|--edit] <path> ## 用编辑器或合适的程序打开文件".into(),
    );

    m.insert(
        "help.open.folder".into(),
        "目录在 nfe 中打开，这是 ntc 的文件浏览器（没有终端时用系统文件管理器）".into(),
    );

    m.insert(
        "help.open.text".into(),
        "文本、源代码和扩展名未知的文件在 ntc 编辑器（ne）中打开".into(),
    );

    m.insert(
        "help.open.other".into(),
        "网页、图片、音频、视频、PDF、办公文件、压缩包和程序用系统默认程序打开".into(),
    );

    m.insert(
        "help.open.plain".into(),
        "开头字节为二进制（NUL 字节）的文件用系统默认程序打开，不用编辑器".into(),
    );

    m.insert(
        "help.open.edit".into(),
        "-e / --edit 用 ntc 编辑器打开任何文件，包括网页或媒体文件".into(),
    );

    m.insert(
        "help.open.bare".into(),
        "不用命令词也能打开路径：`index.html` 和 `src/` 会直接打开".into(),
    );

    m.insert(
        "help.open.example1".into(),
        "open index.html ## 在浏览器中打开该页面".into(),
    );

    m.insert(
        "help.open.example2".into(),
        "open src/ ## 在 nfe 中浏览该目录".into(),
    );

    m.insert(
        "help.open.example3".into(),
        "open notes.md ## 在 ntc 编辑器中编辑 notes.md".into(),
    );

    m.insert(
        "help.open.example4".into(),
        "open -e index.html ## 在 ntc 编辑器中编辑该页面".into(),
    );
    m.insert("help.open.example5".into(), "open report.pdf ## 使用OS默认程序打开".into());
    m.insert("help.open.example6".into(), "open data.bin ## 使用 OS 程序打开二进制文件".into());
    m.insert("help.open.example7".into(), "index.html ## 裸路径无需“开放”即可工作".into());
}

use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.serve.title".into(), "SERVE 命令：".into());

    m.insert(
        "help.serve.service".into(),
        "serve <service> ## 选择服务（单独 `serve` 列出全部）".into(),
    );

    m.insert(
        "help.serve.service_help".into(),
        "serve <service> help ## 显示该服务的全部旗标与示例".into(),
    );

    m.insert(
        "help.serve.chess".into(),
        "serve chess [--online] ## 国际象棋 hotseat/AI/教练（--online：大厅 + 房间）".into(),
    );

    m.insert(
        "help.serve.xo".into(),
        "serve xo [--online] ## 太空主题 XO：Simple/Complex/SComplex、机器人、2-4 人在线房间".into(),
    );

    m.insert(
        "help.serve.git".into(),
        "serve git [目录] ## Git 图形界面：状态、diff、暂存、提交、分支、标签、stash、push/pull"
            .into(),
    );

    m.insert(
        "help.serve.arc".into(),
        "serve arc [目录] ## 压缩包图形界面：创建、查看和解压".into(),
    );

    m.insert(
        "help.serve.ndb".into(),
        "serve ndb ## 浏览 SQLite 和本机数据库：选择此文件夹中的数据库或用 --connect 连接远程、查看结构/数据、ER 图，可选 --write"
            .into(),
    );

    m.insert(
        "help.serve.theme".into(),
        "serve theme ## 主题图形界面：编辑、预览、保存与应用主题".into(),
    );

    m.insert(
        "help.serve.fake".into(),
        "serve fake ## 假数据界面：类型或已保存分组，预览 txt/json/csv/sql".into(),
    );

    m.insert(
        "help.serve.config".into(),
        "serve config ## 配置界面：设置与服务默认值（命令行编辑器仍在 config serve）".into(),
    );

    m.insert(
        "help.serve.backup".into(),
        "serve backup [路径] ## 备份界面：创建、对比、恢复、撤销、清空此文件夹".into(),
    );

    m.insert(
        "help.serve.ral".into(),
        "serve ral ## 查看运行别名、提示与展开预览（只读）".into(),
    );

    m.insert(
        "help.serve.ran".into(),
        "serve ran ## 查看 NTCRANFILE 目标、依赖与试运行计划".into(),
    );

    m.insert(
        "help.serve.files".into(),
        "serve files [--share] ## 文件网盘：浏览器上传/下载，--share 显示局域网 URL + 二维码"
            .into(),
    );

    m.insert(
        "help.serve.http_server".into(),
        "serve http-server [目录] ## 为文件夹提供静态服务（默认当前目录）".into(),
    );

    m.insert(
        "help.serve.mdview".into(),
        "serve mdview [目录] ## Markdown 查看/编辑，保存到文件旁".into(),
    );

    m.insert(
        "help.serve.mycom".into(),
        "serve mycom [--all] ## 进程、端口与系统面板（--all：Wi-Fi + GPU）".into(),
    );

    m.insert(
        "help.serve.calmath".into(),
        "serve calmath ## 浏览器计算器：数学、单位与哈希".into(),
    );

    m.insert(
        "help.serve.igcare".into(),
        "serve igcare ## 忽略/关注规则编辑器，支持 JSON 导入导出".into(),
    );

    m.insert(
        "help.serve.deadlock".into(),
        "serve deadlock ## 加密笔记库（用口令解锁）".into(),
    );

    m.insert(
        "help.serve.tutorial".into(),
        "serve tutorial ## 交互式课程目录与实验区".into(),
    );

    m.insert(
        "help.serve.network".into(),
        "serve network ## HTTP 请求工作台（工具、构造器、邮件、网页）".into(),
    );

    m.insert(
        "help.serve.editor".into(),
        "serve editor [dir] ## 网页编辑器：nfe 资源管理器、标签页、终端、Monaco 与全部模式".into(),
    );

    m.insert(
        "help.serve.example1".into(),
        "serve files --share ## 在 files 默认端口启动文件网盘并显示局域网二维码".into(),
    );

    m.insert(
        "help.serve.example2".into(),
        "serve backup . ## 对比并恢复此文件夹".into(),
    );

    m.insert(
        "help.serve.example3".into(),
        "serve git ## 当前仓库的 Git 图形界面".into(),
    );

    m.insert(
        "help.serve.example4".into(),
        "serve config ## 设置与各服务的端口/绑定".into(),
    );
    m.insert("help.serve.nsheet".into(), "serve nsheet [目录] [--allow-write] ## 电子表格网页界面：打开/新建 CSV/TSV/JSON/XLSX/XLS，编辑/排序/筛选/导出（编辑需 --allow-write）".into());
    m.insert("help.serve.ndoc".into(), "serve ndoc [目录] [--allow-write] ## 文档编辑器网页界面：打开/新建 DOCX/DOC/HTML/Markdown/TXT，设置字体、列表、表格和图片（编辑需 --allow-write）".into());
    m.insert("help.serve.nppt".into(), "serve nppt [目录] ## 演示查看器网页界面：打开 PPTX，显示缩略图、缩放和幻灯片放映（只读）".into());
    m.insert("help.serve.example5".into(), "serve http-server ./dist ## dist 的静态文件服务器".into());
    m.insert("help.serve.example6".into(), "serve nsheet . --allow-write ## 可编辑电子表格 UI".into());
    m.insert("help.serve.example7".into(), "serve ndoc . --allow-write ## 文档编辑器UI".into());
    m.insert("help.serve.example8".into(), "serve ndb --write ## 带写入功能的数据库浏览器".into());
    m.insert("help.serve.example9".into(), "serve editor . ## 此文件夹的 Web 编辑器".into());
    m.insert("help.serve.example10".into(), "serve mdview docs ## Markdown 查看器".into());
    m.insert("help.serve.example11".into(), "serve theme ## 主题预览和编辑器".into());
    m.insert("help.serve.example12".into(), "serve arc ## 存档浏览器".into());
    m.insert("help.serve.example13".into(), "serve nppt . ## 演示查看器".into());
    m.insert("help.serve.example14".into(), "serve <service> help ## 一项服务的完整标志和示例".into());
}

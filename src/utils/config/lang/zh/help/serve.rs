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
        "serve ndb ## 浏览 SQLite：选择此文件夹中的数据库、查看结构/数据、ER 图，可选 --write"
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
        "serve ral ## Inspect run aliases, hints and expansion previews (read-only)".into(),
    );

    m.insert(
        "help.serve.ran".into(),
        "serve ran ## Inspect NTCRANFILE targets, dependencies and dry-run plans".into(),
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
}

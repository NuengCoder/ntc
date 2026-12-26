use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("cmd.serve.db_title".into(), "数据库：".into());

    m.insert(
        "cmd.serve.example_default".into(),
        "  serve files           HTTP 使用 files 默认端口".into(),
    );

    m.insert(
        "cmd.serve.example_port".into(),
        "  serve files 3000       HTTP 运行于 3000 端口".into(),
    );

    m.insert(
        "cmd.serve.example_spa".into(),
        "  serve files --spa      SPA 模式（React Router 回退）".into(),
    );

    m.insert(
        "cmd.serve.example_tunnel".into(),
        "  serve files --tunnel   HTTP + cloudflared 隧道".into(),
    );

    m.insert("cmd.serve.examples_title".into(), "示例：".into());

    m.insert(
        "cmd.serve.files_stored_title".into(),
        "文件存储位置：".into(),
    );

    m.insert(
        "cmd.serve.help_bind".into(),
        "  --bind, -b <地址>    绑定地址（默认：0.0.0.0）".into(),
    );

    m.insert(
        "cmd.serve.help_help".into(),
        "  --help, -h           显示此帮助".into(),
    );

    m.insert(
        "cmd.serve.help_port".into(),
        "  --port, -p <端口>    监听端口（默认：按服务，见 `serve config`）".into(),
    );

    m.insert(
        "cmd.serve.help_spa".into(),
        "  --spa                SPA 模式（回退到 index.html）".into(),
    );

    m.insert("cmd.serve.help_title".into(), "HTTP 文件服务器".into());

    m.insert(
        "cmd.serve.help_tunnel".into(),
        "  --tunnel, -t         通过 cloudflared 隧道暴露".into(),
    );

    m.insert(
        "cmd.serve.help_share".into(),
        "  --share [路径]        检查网络并显示局域网 URL + 二维码".into(),
    );

    m.insert(
        "cmd.serve.help_qr".into(),
        "  --qr                  强制显示二维码（含 --share 效果）".into(),
    );

    m.insert(
        "cmd.serve.help_no_qr".into(),
        "  --no-qr               不显示二维码".into(),
    );

    m.insert(
        "cmd.serve.help_quiet".into(),
        "  --quiet, --no-log     关闭传输/文件操作访问日志".into(),
    );

    m.insert(
        "cmd.serve.example_share".into(),
        "  serve files 8080 --share  检查网络并打印局域网 URL + 二维码".into(),
    );

    m.insert(
        "cmd.serve.share_checking".into(),
        "正在检查网络连接……".into(),
    );

    m.insert(
        "cmd.serve.share_online".into(),
        "网络正常 —— 分享模式".into(),
    );

    m.insert(
        "cmd.serve.share_offline".into(),
        "无网络连接 —— 仅显示本地地址。".into(),
    );

    m.insert("cmd.serve.share_lan_title".into(), "局域网：".into());

    m.insert("cmd.serve.share_path_title".into(), "分享：".into());

    m.insert(
        "cmd.serve.share_no_lan".into(),
        "未找到局域网地址 —— 仅显示本地地址。".into(),
    );

    m.insert(
        "cmd.serve.share_bound_loopback".into(),
        "已绑定到回环地址：局域网设备无法访问（请使用默认 0.0.0.0）。".into(),
    );

    m.insert(
        "cmd.serve.share_not_private".into(),
        "检测到的地址 {} 不是私有局域网段。".into(),
    );

    m.insert(
        "cmd.serve.share_not_private_hint".into(),
        "手机分享需要 10.x.x.x、172.16-31.x.x 或 192.168.x.x。".into(),
    );

    m.insert(
        "cmd.serve.share_qr_fail".into(),
        "二维码渲染失败：{}".into(),
    );

    m.insert(
        "cmd.serve.help_usage".into(),
        "serve files [端口] [选项]".into(),
    );

    m.insert(
        "cmd.serve.help_web_dir".into(),
        "  --web-dir, -w <目录> 使用自定义前端目录".into(),
    );

    m.insert(
        "cmd.serve.help_auth".into(),
        "  --auth <用户名:密码>  访问 /api/* 需要登录（例如 --auth admin:secret）".into(),
    );

    m.insert(
        "cmd.serve.example_auth".into(),
        "  serve files 8080 --auth admin:secret   8080 端口 HTTP，API 需要登录".into(),
    );

    m.insert(
        "cmd.serve.invalid_auth".into(),
        "无效的 --auth（用法：--auth <用户名:密码>）".into(),
    );

    m.insert("cmd.serve.missing_auth".into(), "缺少 --auth 的值".into());

    m.insert(
        "cmd.serve.auth_on".into(),
        "已为用户 '{}' 启用 API 登录验证".into(),
    );

    m.insert(
        "cmd.serve.help_lock".into(),
        "  --lock                只读：允许下载/列出，禁止上传/编辑/创建/删除".into(),
    );

    m.insert(
        "cmd.serve.lock_on".into(),
        "只读模式 (--lock)：已阻止上传、编辑、创建和删除".into(),
    );
    m.insert(
        "cmd.serve.url_web".into(),
        "网页界面：   {}  （浏览 + 拖拽上传）".into(),
    );

    m.insert(
        "cmd.serve.url_upload".into(),
        "上传接口：   {}  （POST multipart，字段名 file）".into(),
    );

    m.insert(
        "cmd.serve.url_download".into(),
        "下载地址：   {}  （后面接文件路径）".into(),
    );

    m.insert(
        "cmd.serve.url_info".into(),
        "说明页面：   {}  （这是什么 + curl/wget/ntc 示例）".into(),
    );

    m.insert("cmd.serve.invalid_port".into(), "无效的端口".into());

    m.insert("cmd.serve.missing_bind".into(), "缺少绑定地址".into());

    m.insert("cmd.serve.missing_dir".into(), "缺少目录".into());

    m.insert("cmd.serve.missing_port".into(), "缺少端口".into());

    m.insert("cmd.serve.options_title".into(), "选项：".into());

    m.insert("cmd.serve.stopped".into(), "服务器已停止。".into());

    m.insert("cmd.serve.unknown_option".into(), "未知：{}".into());

    m.insert("cmd.serve.usage_title".into(), "用法：".into());

    m.insert(
        "cmd.serve.cloudflared_starting".into(),
        "cloudflared 隧道正在启动（PID {}）".into(),
    );

    m.insert(
        "cmd.serve.cloudflared_missing".into(),
        "未找到 cloudflared：{}。安装：{}".into(),
    );

    m.insert(
        "cmd.serve.chess_soon".into(),
        "`serve chess` 即将推出（在线多人）".into(),
    );

    m.insert(
        "cmd.serve.services_title".into(),
        "Serve — 请选择服务".into(),
    );

    m.insert(
        "cmd.serve.services_usage".into(),
        "serve <服务> [选项]（裸 `serve` 不运行任何服务）".into(),
    );

    m.insert(
        "cmd.serve.services_help_usage".into(),
        "serve <服务> help  显示该服务的全部旗标与示例".into(),
    );

    m.insert("cmd.serve.services_header".into(), "服务：".into());

    m.insert(
        "cmd.serve.services_row_files".into(),
        "  files         文件网盘 Web 界面（浏览器上传/下载）".into(),
    );

    m.insert(
        "cmd.serve.services_row_http".into(),
        "  http-server   当前目录的静态服务器".into(),
    );

    m.insert(
        "cmd.serve.services_row_chess".into(),
        "  chess         双人热座象棋（浏览器对弈）".into(),
    );

    m.insert(
        "cmd.serve.services_row_xo".into(),
        "  xo            太空主题 XO（井字棋）：Simple/Complex/SComplex、机器人、2-4 人在线房间".into(),
    );

    m.insert(
        "cmd.serve.services_row_git".into(),
        "  git           Git 图形界面：状态、diff、暂存、提交、分支、标签、stash、push/pull".into(),
    );

    m.insert(
        "cmd.serve.services_row_arc".into(),
        "  arc           压缩包图形界面：创建、查看与解压".into(),
    );

    m.insert(
        "cmd.serve.services_row_theme".into(),
        "  theme         主题图形界面：编辑、预览、保存与应用主题".into(),
    );

    m.insert(
        "cmd.serve.services_row_config".into(),
        "  config        查看/设置各服务默认值（端口、绑定）".into(),
    );

    m.insert(
        "cmd.serve.services_example_files".into(),
        "  serve files --port 9000".into(),
    );

    m.insert(
        "cmd.serve.services_example_http".into(),
        "  serve http-server ./dist".into(),
    );

    m.insert(
        "cmd.serve.services_example_network".into(),
        "  serve network".into(),
    );

    m.insert(
        "cmd.serve.services_example_calmath".into(),
        "  serve calmath".into(),
    );

    m.insert(
        "cmd.serve.services_example_ndb".into(),
        "  serve ndb --connect mysql://root:123456@localhost:3306/".into(),
    );

    m.insert(
        "cmd.serve.http_title".into(),
        "HTTP 静态服务器（当前目录）".into(),
    );

    m.insert(
        "cmd.serve.http_usage".into(),
        "serve http-server [目录] [--port 8000] [选项]".into(),
    );

    m.insert(
        "cmd.serve.example_http_default".into(),
        "  serve http-server            在 http-server 默认端口托管当前目录".into(),
    );

    m.insert(
        "cmd.serve.example_http_dir".into(),
        "  serve http-server ./dist --port 8001   在 8001 上托管 ./dist".into(),
    );

    m.insert(
        "cmd.serve.example_http_auth".into(),
        "  serve http-server --auth admin:secret  需要登录".into(),
    );

    m.insert(
        "cmd.serve.help_auth_http".into(),
        "  --auth <user:pass>     所有路由都需要登录（例如 --auth admin:secret）".into(),
    );

    m.insert("cmd.serve.http_serving".into(), "正在托管".into());

    m.insert("cmd.serve.http_no_dir".into(), "目录 '{}' 不存在".into());

    m.insert(
        "cmd.serve.current_defaults".into(),
        "已配置默认值（serve config）：端口 {}，绑定 {}".into(),
    );

    m.insert(
        "cmd.serve.chess_no_auth".into(),
        "`serve chess` 不支持 --auth（热座模式无需登录）".into(),
    );

    m.insert("cmd.serve.chess_serving".into(), "象棋服务器运行于".into());

    m.insert("cmd.serve.chess_title".into(), "象棋（双人热座）".into());

    m.insert(
        "cmd.serve.chess_usage".into(),
        "serve chess [--port 8000] [选项]".into(),
    );

    m.insert(
        "cmd.serve.example_chess_default".into(),
        "  serve chess              在 chess 默认端口运行象棋".into(),
    );

    m.insert(
        "cmd.serve.example_chess_port".into(),
        "  serve chess --port 9000  在 9000 上运行象棋".into(),
    );

    m.insert(
        "cmd.serve.help_online".into(),
        "  --online              启用在线大厅和房间（访客、快速匹配、教练房）".into(),
    );

    m.insert(
        "cmd.serve.example_chess_online".into(),
        "  serve chess --online -b 0.0.0.0 --share  局域网在线象棋并显示二维码".into(),
    );

    m.insert(
        "cmd.serve.xo_no_auth".into(),
        "`serve xo` 不支持 --auth（游戏服务器无需登录）".into(),
    );

    m.insert("cmd.serve.xo_serving".into(), "XO 服务器运行于".into());

    m.insert(
        "cmd.serve.xo_title".into(),
        "XO（Simple / Complex / SComplex）".into(),
    );

    m.insert(
        "cmd.serve.xo_usage".into(),
        "serve xo [--port 8000] [--online] [选项]".into(),
    );

    m.insert(
        "cmd.serve.example_xo_default".into(),
        "  serve xo              在 xo 默认端口运行 XO".into(),
    );

    m.insert(
        "cmd.serve.example_xo_port".into(),
        "  serve xo --port 9000  在 9000 上运行 XO".into(),
    );

    m.insert(
        "cmd.serve.example_xo_online".into(),
        "  serve xo --online -b 0.0.0.0 --share  局域网在线 XO 并显示二维码".into(),
    );

    m.insert(
        "cmd.serve.git_serving".into(),
        "Git 服务器运行于 {}（{}）".into(),
    );

    m.insert("cmd.serve.git_title".into(), "Git（浏览器界面）".into());

    m.insert(
        "cmd.serve.git_usage".into(),
        "serve git [目录] [--port 8000] [--bind 地址]".into(),
    );

    m.insert(
        "cmd.serve.git_help_port".into(),
        "  --port, -p <端口>    监听端口（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.git_help_bind".into(),
        "  --bind, -b <地址>    绑定地址（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.git_example".into(),
        "  serve git --port 9000  在 9000 上托管当前仓库".into(),
    );

    m.insert("cmd.serve.git_no_repo".into(), "不是 Git 仓库：{}".into());

    m.insert(
        "cmd.serve.git_no_git".into(),
        "未安装 git 或不在 PATH 中".into(),
    );

    m.insert(
        "cmd.serve.git_local_warning".into(),
        "已绑定到回环地址：局域网设备无法访问（请使用 --bind 0.0.0.0）。".into(),
    );

    m.insert(
        "cmd.serve.arc_serving".into(),
        "压缩包服务器运行于 {}（{}）".into(),
    );

    m.insert("cmd.serve.arc_title".into(), "压缩包（浏览器界面）".into());

    m.insert(
        "cmd.serve.arc_usage".into(),
        "serve arc [目录] [--port 8000] [--bind 地址]".into(),
    );

    m.insert(
        "cmd.serve.arc_help_port".into(),
        "  --port, -p <端口>    监听端口（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.arc_help_bind".into(),
        "  --bind, -b <地址>    绑定地址（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.arc_example".into(),
        "  serve arc --port 9000  在 9000 上托管当前目录".into(),
    );

    m.insert("cmd.serve.arc_no_dir".into(), "目录 '{}' 不存在".into());

    m.insert(
        "cmd.serve.arc_local_warning".into(),
        "已绑定到回环地址：局域网设备无法访问（请使用 --bind 0.0.0.0）。".into(),
    );

    m.insert("cmd.serve.theme_title".into(), "主题（浏览器界面）".into());

    m.insert(
        "cmd.serve.theme_usage".into(),
        "serve theme [--port 8000] [--bind 地址]".into(),
    );

    m.insert(
        "cmd.serve.theme_help_port".into(),
        "  --port, -p <端口>    监听端口（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.theme_help_bind".into(),
        "  --bind, -b <地址>    绑定地址（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.theme_example".into(),
        "  serve theme --port 9000  在 9000 上编辑主题".into(),
    );

    m.insert(
        "cmd.serve.theme_serving".into(),
        "主题服务器运行于 {}（{}）".into(),
    );

    m.insert(
        "cmd.serve.theme_local_warning".into(),
        "已绑定到回环地址：局域网设备无法访问（请使用 --bind 0.0.0.0）。".into(),
    );

    m.insert(
        "cmd.serve.services_row_ndb".into(),
        "  ndb           浏览 SQLite 和本机数据库：查看此文件夹并用 --connect 连接远程，可选 --write".into(),
    );

    m.insert("cmd.serve.ndb_title".into(), "数据库浏览器".into());

    m.insert(
        "cmd.serve.ndb_usage".into(),
        "serve ndb [--port 8000] [--bind 地址] [--auth user:pass] [--write] [--connect <url>]".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_port".into(),
        "  --port, -p <端口>    监听端口（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_bind".into(),
        "  --bind, -b <地址>    绑定地址（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_write".into(),
        "  --write              允许 INSERT/UPDATE/DELETE/REPLACE；首次写入前会生成 <名称>.bak.<时间戳> 副本".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_connect".into(),
        "  --connect <url>      添加只读本机数据库：mysql://root:123456@localhost:3306/（端口 3306/1433/1521/5432/50000；数据库/服务名可选；可重复）".into(),
    );

    m.insert(
        "cmd.serve.ndb_serving".into(),
        "正在 {} 上提供 {} 中的数据库".into(),
    );

    m.insert(
        "cmd.serve.ndb_write_on".into(),
        "已启用写入：每次仅一条 INSERT、UPDATE、DELETE 或 REPLACE；数据库首次写入前会在旁边生成 <名称>.bak.<时间戳> 备份。".into(),
    );

    m.insert(
        "cmd.serve.ndb_readonly".into(),
        "只读：仅允许 SELECT、PRAGMA、EXPLAIN、WITH、VALUES 和 TABLE；使用 --write 开启行级写入。"
            .into(),
    );

    m.insert(
        "cmd.serve.ndb_local_warning".into(),
        "仅回环：局域网设备无法访问（使用 --bind 0.0.0.0 并配合 --auth 共享）。".into(),
    );

    m.insert(
        "cmd.serve.ndb_no_db".into(),
        "在 {} 中未找到可读取的 SQLite 数据库 - 请将 .db、.sqlite 或 .sqlite3 文件复制到那里，或用 --connect 添加远程连接"
            .into(),
    );

    m.insert(
        "cmd.serve.ndb_flags_only".into(),
        "'{}' 不是选项：`serve ndb` 只接受参数 - 请在页面中选择数据库".into(),
    );

    m.insert(
        "cmd.serve.ndb_requires_auth".into(),
        "拒绝在 {} 上无 --auth <user:pass> 暴露数据库".into(),
    );

    m.insert(
        "cmd.serve.ndb_example".into(),
        "  serve ndb --port 9000  在 9000 端口列出此文件夹的数据库".into(),
    );

    m.insert(
        "cmd.serve.ndb_example_connect".into(),
        "  serve ndb --connect mysql://root:123456@localhost:3306/  添加只读本机 MySQL 数据库".into(),
    );

    m.insert(
        "cmd.serve.services_row_fake".into(),
        "  fake          假数据界面：选择类型或分组，预览生成的行".into(),
    );

    m.insert(
        "cmd.serve.services_row_config".into(),
        "  config        配置界面：在浏览器中编辑全部设置和服务默认值".into(),
    );

    m.insert(
        "cmd.serve.services_example_fake".into(),
        "  serve fake --port 9000".into(),
    );

    m.insert("cmd.serve.fake_title".into(), "假数据（浏览器界面）".into());

    m.insert(
        "cmd.serve.fake_usage".into(),
        "serve fake [--port 8000] [--bind 地址]".into(),
    );

    m.insert(
        "cmd.serve.fake_help_port".into(),
        "  --port, -p <端口>     监听端口（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.fake_help_bind".into(),
        "  --bind, -b <地址>     绑定地址（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.fake_example".into(),
        "  serve fake --port 9000  在 9000 端口打开假数据界面".into(),
    );

    m.insert(
        "cmd.serve.fake_serving".into(),
        "假数据服务器运行于 {}".into(),
    );

    m.insert(
        "cmd.serve.fake_local_warning".into(),
        "已绑定到回环地址：局域网设备无法访问（请使用 --bind 0.0.0.0）。".into(),
    );

    m.insert(
        "cmd.serve.config_title".into(),
        "NTC 配置（浏览器界面）".into(),
    );

    m.insert(
        "cmd.serve.config_usage".into(),
        "serve config [--port 8000] [--bind 地址]".into(),
    );

    m.insert(
        "cmd.serve.config_help_port".into(),
        "  --port, -p <端口>     监听端口（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.config_help_bind".into(),
        "  --bind, -b <地址>     绑定地址（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.config_example".into(),
        "  serve config --port 9000  在 9000 端口打开配置界面".into(),
    );

    m.insert(
        "cmd.serve.config_serving".into(),
        "配置服务器运行于 {}".into(),
    );

    m.insert(
        "cmd.serve.config_local_warning".into(),
        "已绑定到回环地址：局域网设备无法访问（请使用 --bind 0.0.0.0）。".into(),
    );

    m.insert(
        "cmd.serve.services_row_backup".into(),
        "  backup        备份界面：为此文件夹创建、对比、恢复、撤销和清空备份".into(),
    );

    m.insert(
        "cmd.serve.services_example_backup".into(),
        "  serve backup --port 9000".into(),
    );

    m.insert("cmd.serve.backup_title".into(), "备份（浏览器界面）".into());

    m.insert(
        "cmd.serve.backup_usage".into(),
        "serve backup [路径] [--port 8000] [--bind 地址]".into(),
    );

    m.insert(
        "cmd.serve.backup_help_port".into(),
        "  --port, -p <端口>     监听端口（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.backup_help_bind".into(),
        "  --bind, -b <地址>     绑定地址（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.backup_example".into(),
        "  serve backup --port 9000  在 9000 端口管理此文件夹的备份".into(),
    );

    m.insert(
        "cmd.serve.backup_serving".into(),
        "备份服务器运行于 {} ({})".into(),
    );

    m.insert(
        "cmd.serve.backup_local_warning".into(),
        "已绑定到回环地址：局域网设备无法访问（请使用 --bind 0.0.0.0）。".into(),
    );

    m.insert("cmd.serve.backup_no_dir".into(), "目录未找到：{}".into());

    m.insert(
        "cmd.serve.services_row_mdview".into(),
        "  mdview        带实时预览的 Markdown 编辑器（直接写入 .md 文件）".into(),
    );

    m.insert(
        "cmd.serve.mdview_title".into(),
        "Markdown 编辑器（浏览器界面）".into(),
    );

    m.insert(
        "cmd.serve.mdview_usage".into(),
        "serve mdview [目录] [--port 8000] [--bind 地址]".into(),
    );

    m.insert(
        "cmd.serve.mdview_help_port".into(),
        "  --port, -p <端口>     监听端口（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.mdview_help_bind".into(),
        "  --bind, -b <地址>     绑定地址（默认：{}）".into(),
    );

    m.insert(
        "cmd.serve.mdview_example".into(),
        "  serve mdview docs --port 9000  在 9000 端口编辑 docs/ 下的 markdown".into(),
    );

    m.insert(
        "cmd.serve.mdview_serving".into(),
        "Markdown 编辑器：{} 监听 {}".into(),
    );

    m.insert("cmd.serve.mdview_no_dir".into(), "不是文件夹：{}".into());

    m.insert(
        "cmd.serve.mdview_local_warning".into(),
        "已绑定回环地址：只有本机可以编辑这些文件（如需共享请用 --bind 0.0.0.0）".into(),
    );

    m.insert(
        "cmd.serve.services_row_ral".into(),
        "  ral           Alias studio: list aliases, inspect hints, preview expansions".into(),
    );

    m.insert(
        "cmd.serve.services_row_ran".into(),
        "  ran           Task dashboard: inspect NTCRANFILE targets, deps and dry-run plans".into(),
    );

    m.insert(
        "cmd.serve.ral_title".into(),
        "Run aliases (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.ral_usage".into(),
        "serve ral [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.ral_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.ral_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.ral_example".into(),
        "  serve ral --port 9000  Open the alias inspector on port 9000".into(),
    );
    m.insert(
        "cmd.serve.ral_serving".into(),
        "Alias inspector on {}".into(),
    );
    m.insert(
        "cmd.serve.ral_local_warning".into(),
        "Bound to loopback: only this machine can inspect aliases (use --bind 0.0.0.0 to share)"
            .into(),
    );
    m.insert(
        "cmd.serve.ral_read_only_warning".into(),
        "Non-loopback bind: edits are disabled; restart on 127.0.0.1 to change aliases".into(),
    );

    m.insert(
        "cmd.serve.ran_title".into(),
        "Task dashboard (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.ran_usage".into(),
        "serve ran [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.ran_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.ran_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.ran_help_allow_run".into(),
        "  --allow-run, -r       Enable running targets from the dashboard (loopback only)".into(),
    );
    m.insert(
        "cmd.serve.ran_example".into(),
        "  serve ran --port 9000  Open the task dashboard on port 9000".into(),
    );
    m.insert(
        "cmd.serve.ran_example_run".into(),
        "  serve ran --allow-run  Open the dashboard with target execution enabled".into(),
    );
    m.insert(
        "cmd.serve.ran_run_enabled".into(),
        "Target execution is enabled (loopback only); runs are unauthenticated — keep the tab private"
            .into(),
    );
    m.insert(
        "cmd.serve.ran_run_loopback".into(),
        "--allow-run requires a loopback bind (127.0.0.1, localhost or ::1)".into(),
    );
    m.insert(
        "cmd.serve.ran_serving".into(),
        "Task dashboard on {}".into(),
    );
    m.insert(
        "cmd.serve.ran_local_warning".into(),
        "Bound to loopback: only this machine can inspect the ranfile (use --bind 0.0.0.0 to share)".into(),
    );

    m.insert(
        "cmd.serve.services_row_mycom".into(),
        "  mycom         Machine dashboard: CPU, memory, disks, processes, spec and env".into(),
    );

    m.insert(
        "cmd.serve.mycom_title".into(),
        "Machine dashboard (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.mycom_usage".into(),
        "serve mycom [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.mycom_example".into(),
        "  serve mycom --port 9000  Open the machine dashboard on port 9000".into(),
    );
    m.insert(
        "cmd.serve.mycom_serving".into(),
        "Machine dashboard on {}".into(),
    );
    m.insert(
        "cmd.serve.mycom_local_warning".into(),
        "Bound to a non-loopback address: anyone who can reach it sees this machine's processes and environment".into(),
    );

    m.insert(
        "cmd.serve.mycom_help_all".into(),
        "  --all                 同时探测 GPU 与 Wi-Fi 硬件".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_allow_edit".into(),
        "  --allow-edit, -e      启用用户/系统 PATH 与启动项编辑器".into(),
    );
    m.insert(
        "cmd.serve.mycom_edit_disabled".into(),
        "编辑已禁用：请使用 --allow-edit 重新启动仪表盘".into(),
    );
    m.insert(
        "cmd.serve.mycom_edit_needs_admin".into(),
        "编辑 PATH 需要提权（管理员或 root）".into(),
    );
    m.insert(
        "cmd.serve.mycom_bad_level".into(),
        "未知的 PATH 级别：{}".into(),
    );
    m.insert(
        "cmd.serve.mycom_unknown_action".into(),
        "未知操作：{}".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_entry_required".into(),
        "请输入目录".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_entry_invalid".into(),
        "目录过长或包含换行符".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_index_required".into(),
        "缺少路径位置".into(),
    );
    m.insert(
        "cmd.serve.mycom_startup_name_required".into(),
        "请输入启动项名称（最多 128 个字符）".into(),
    );
    m.insert(
        "cmd.serve.mycom_startup_command_invalid".into(),
        "启动命令过长或包含换行符".into(),
    );

    m.insert(
        "cmd.serve.services_row_calmath".into(),
        "  calmath       Calculator: math, encode, decode and convert".into(),
    );
    m.insert(
        "cmd.serve.calmath_title".into(),
        "计算器（浏览器界面）".into(),
    );
    m.insert(
        "cmd.serve.calmath_usage".into(),
        "serve calmath [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.calmath_help_port".into(),
        "  --port, -p <port>     监听端口（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.calmath_help_bind".into(),
        "  --bind, -b <addr>     绑定地址（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.calmath_example".into(),
        "  serve calmath --port 9000  在 9000 端口打开计算器".into(),
    );
    m.insert("cmd.serve.calmath_serving".into(), "计算器运行于 {}".into());
    m.insert(
        "cmd.serve.calmath_empty_expression".into(),
        "请输入表达式".into(),
    );
    m.insert(
        "cmd.serve.calmath_expression_too_long".into(),
        "表达式过长（最多 {} 个字符）".into(),
    );
    m.insert(
        "cmd.serve.calmath_unknown_mode".into(),
        "未知模式：{}".into(),
    );

    m.insert(
        "cmd.serve.services_row_igcare".into(),
        "  igcare        忽略/关照列表：全局与本地两份存储，可在浏览器中编辑".into(),
    );
    m.insert(
        "cmd.serve.igcare_title".into(),
        "忽略/关照列表（浏览器界面）".into(),
    );
    m.insert(
        "cmd.serve.igcare_usage".into(),
        "serve igcare [--port 8000] [--bind addr] [--allow-edit]".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_port".into(),
        "  --port, -p <port>     监听端口（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_bind".into(),
        "  --bind, -b <addr>     绑定地址（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_allow_edit".into(),
        "  --allow-edit, -e      允许增删条目（仅限回环地址）".into(),
    );
    m.insert(
        "cmd.serve.igcare_example".into(),
        "  serve igcare --allow-edit  打开仪表盘并启用列表编辑".into(),
    );
    m.insert(
        "cmd.serve.igcare_serving".into(),
        "忽略/关照仪表盘运行于 {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_loopback_warning".into(),
        "--allow-edit 需要回环地址：在此地址上列表保持只读".into(),
    );
    m.insert(
        "cmd.serve.igcare_edit_disabled".into(),
        "编辑已禁用：请在回环地址上以 --allow-edit 重新启动仪表盘".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_store".into(),
        "未知存储：{}".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_list".into(),
        "未知列表：{}".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_action".into(),
        "未知操作：{}".into(),
    );
    m.insert(
        "cmd.serve.igcare_value_required".into(),
        "必须填写内容".into(),
    );
    m.insert(
        "cmd.serve.igcare_value_invalid".into(),
        "内容过长（最多 {} 个字符）或包含换行".into(),
    );
    m.insert(
        "cmd.serve.igcare_no_local_config".into(),
        "此目录没有 ntconfig.toml：运行 `local init` 创建本地存储".into(),
    );
    m.insert("cmd.serve.igcare_import_empty".into(), "文件为空".into());
    m.insert(
        "cmd.serve.igcare_import_too_large".into(),
        "文件过大（最多 {} KiB）".into(),
    );
    m.insert(
        "cmd.serve.igcare_import_failed".into(),
        "无法读取 .ntc.igcare 文件：{}".into(),
    );
    m.insert(
        "cmd.serve.services_row_deadlock".into(),
        "  deadlock      加密密码库，用主密码解锁".into(),
    );
    m.insert(
        "cmd.serve.deadlock_title".into(),
        "密码库（浏览器界面）".into(),
    );
    m.insert(
        "cmd.serve.deadlock_usage".into(),
        "serve deadlock [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.deadlock_help_port".into(),
        "  --port, -p <port>     监听端口（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.deadlock_help_bind".into(),
        "  --bind, -b <addr>     绑定地址；仅限回环（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.deadlock_example".into(),
        "  serve deadlock  打开密码库并用主密码解锁".into(),
    );
    m.insert(
        "cmd.serve.deadlock_serving".into(),
        "密码库运行于 {}".into(),
    );
    m.insert(
        "cmd.serve.deadlock_loopback_only".into(),
        "--bind 必须是回环地址（127.0.0.1、localhost 或 ::1）：密码库 API 会传输密钥".into(),
    );
    m.insert(
        "cmd.serve.deadlock_master_required".into(),
        "必须输入主密码".into(),
    );
    m.insert(
        "cmd.serve.deadlock_wrong_master".into(),
        "主密码错误".into(),
    );
    m.insert(
        "cmd.serve.deadlock_no_vault".into(),
        "还没有密码库：先在终端运行一次 `deadlock` 创建".into(),
    );
    m.insert(
        "cmd.serve.deadlock_vault_error".into(),
        "无法读取密码库：{}".into(),
    );
    m.insert(
        "cmd.serve.deadlock_name_required".into(),
        "必须填写 pass-env 名称".into(),
    );
    m.insert(
        "cmd.serve.deadlock_name_invalid".into(),
        "名称只能使用字母、数字、`_`、`-` 和 `.`（最多 64 个字符）".into(),
    );
    m.insert(
        "cmd.serve.deadlock_password_required".into(),
        "必须填写密码".into(),
    );
    m.insert(
        "cmd.serve.deadlock_password_invalid".into(),
        "密码过长（最多 {} 个字符）或包含换行".into(),
    );
    m.insert(
        "cmd.serve.deadlock_secret_missing".into(),
        "没有名为 {} 的密码".into(),
    );

    m.insert(
        "cmd.serve.services_row_tutorial".into(),
        "  tutorial      引导课程：每一步的目标、提示和命令，可在此阅读".into(),
    );
    m.insert(
        "cmd.serve.tutorial_title".into(),
        "教程（浏览器界面）".into(),
    );
    m.insert(
        "cmd.serve.tutorial_usage".into(),
        "serve tutorial [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.tutorial_help_port".into(),
        "  --port, -p <port>     监听端口（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.tutorial_help_bind".into(),
        "  --bind, -b <addr>     绑定地址（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.tutorial_example".into(),
        "  serve tutorial  在这里阅读课程，然后运行 `tutorial <lesson>` 练习".into(),
    );
    m.insert("cmd.serve.tutorial_serving".into(), "教程运行于 {}".into());
    m.insert(
        "cmd.serve.tutorial_workspace_error".into(),
        "无法准备教程工作区：{}".into(),
    );

    m.insert(
        "cmd.serve.services_row_network".into(),
        "  network       HTTP、DNS、端口与网页扫描、ping/trace、传输、邮件与外部工具".into(),
    );
    m.insert(
        "cmd.serve.network_title".into(),
        "网络实验台（浏览器界面）".into(),
    );
    m.insert(
        "cmd.serve.network_usage".into(),
        "serve network [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.network_help_port".into(),
        "  --port, -p <port>     监听端口（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.network_help_bind".into(),
        "  --bind, -b <addr>     绑定地址（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.network_example".into(),
        "  serve network  在浏览器中构建请求、扫描、探测、传输与发信".into(),
    );
    m.insert(
        "cmd.serve.network_serving".into(),
        "网络实验台运行于 {}".into(),
    );
    m.insert(
        "cmd.serve.network_invalid_payload".into(),
        "请求体必须是 JSON".into(),
    );
    m.insert(
        "cmd.serve.network_bad_method".into(),
        "不支持的方法：{}".into(),
    );
    m.insert(
        "cmd.serve.network_url_required".into(),
        "需要填写 URL".into(),
    );
    m.insert(
        "cmd.serve.network_url_too_long".into(),
        "URL 过长（最多 {} 字节）".into(),
    );
    m.insert(
        "cmd.serve.network_url_scheme".into(),
        "只支持 http:// 和 https:// 的 URL".into(),
    );
    m.insert(
        "cmd.serve.network_body_too_large".into(),
        "请求体过大（最多 {} 字节）".into(),
    );
    m.insert(
        "cmd.serve.network_headers_invalid".into(),
        "标头必须是简单的名称/值对（最多 100 个，每个 8 KB，且不能换行）".into(),
    );
    m.insert(
        "cmd.serve.network_token_required".into(),
        "需要填写 Bearer 令牌".into(),
    );
    m.insert(
        "cmd.serve.network_user_required".into(),
        "基本认证需要用户名".into(),
    );
    m.insert(
        "cmd.serve.network_request_failed".into(),
        "请求失败：{}".into(),
    );
    m.insert(
        "cmd.serve.network_host_required".into(),
        "需要填写主机".into(),
    );
    m.insert(
        "cmd.serve.network_bad_record".into(),
        "不支持的记录类型：{}".into(),
    );
    m.insert(
        "cmd.serve.network_bad_ports".into(),
        "端口范围无效：{}".into(),
    );
    m.insert(
        "cmd.serve.network_too_many_ports".into(),
        "单次扫描端口过多（最多 {}）".into(),
    );
    m.insert(
        "cmd.serve.network_resolve_failed".into(),
        "无法解析主机：{}".into(),
    );
    m.insert(
        "cmd.serve.network_local_only".into(),
        "该工具在本机运行：请用回环地址启动服务后再使用".into(),
    );
    m.insert(
        "cmd.serve.network_local_off".into(),
        "已绑定到网络地址：探测、传输工具与外部工具已关闭".into(),
    );
    m.insert(
        "cmd.serve.network_target_required".into(),
        "需要目标地址".into(),
    );
    m.insert("cmd.serve.network_bad_target".into(), "目标无效：{}".into());
    m.insert(
        "cmd.serve.network_path_required".into(),
        "需要保存路径".into(),
    );
    m.insert(
        "cmd.serve.network_path_is_dir".into(),
        "{} 是文件夹：请指定文件名".into(),
    );
    m.insert(
        "cmd.serve.network_file_required".into(),
        "请选择要上传的文件".into(),
    );
    m.insert(
        "cmd.serve.network_file_missing".into(),
        "文件不存在：{}".into(),
    );
    m.insert(
        "cmd.serve.network_write_failed".into(),
        "无法写入 {}：{}".into(),
    );
    m.insert(
        "cmd.serve.network_transfer_failed".into(),
        "传输失败：{}".into(),
    );
    m.insert(
        "cmd.serve.network_transfer_status".into(),
        "服务器对 {} 返回 {}".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_server".into(),
        "需要 SMTP 服务器".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_user".into(),
        "需要用户名（即发件地址）".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_to".into(),
        "至少需要一个收件人".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_subject".into(),
        "需要邮件主题".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_failed".into(),
        "发送失败：{}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_unknown".into(),
        "未知工具：{}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_args".into(),
        "参数过多（最多 {} 字节）".into(),
    );
    m.insert(
        "cmd.serve.network_tool_target".into(),
        "请给出目标或参数".into(),
    );
    m.insert(
        "cmd.serve.network_tool_missing".into(),
        "本机未安装 {}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_failed".into(),
        "无法运行 {}：{}".into(),
    );

    m.insert(
        "cmd.serve.tutorial_help_full".into(),
        "  --full                在浏览器实验室中运行各步骤命令（仅回环）".into(),
    );
    m.insert(
        "cmd.serve.tutorial_example_full".into(),
        "  serve tutorial --full  直接在页面中练习各步骤".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_on".into(),
        "实验室模式已开启：页面会在教程工作区中运行步骤命令".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_loopback".into(),
        "--full 会在这台机器上执行命令，因此 --bind 必须是回环地址（127.0.0.1、localhost 或 ::1）"
            .into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_off".into(),
        "浏览器实验室未开启：请用 `serve tutorial --full` 重新启动服务".into(),
    );
    m.insert(
        "cmd.serve.tutorial_unknown_lesson".into(),
        "未知课程：{}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_line_required".into(),
        "请先输入命令".into(),
    );
    m.insert(
        "cmd.serve.tutorial_line_too_long".into(),
        "该行过长（最多 {} 个字符）".into(),
    );
    m.insert(
        "cmd.serve.tutorial_no_lesson".into(),
        "请先在实验室中打开一课".into(),
    );
    m.insert(
        "cmd.serve.tutorial_lesson_done".into(),
        "该课程已完成".into(),
    );
    m.insert(
        "cmd.serve.tutorial_blocked".into(),
        "`{}` 不能在教程实验室中运行".into(),
    );
    m.insert(
        "cmd.serve.tutorial_terminal_only".into(),
        "`{}` 需要终端：请在 ntc 中运行".into(),
    );
    m.insert("cmd.serve.tutorial_timeout".into(), "超时（{} 秒）".into());
    m.insert("cmd.serve.tutorial_no_output".into(), "（无输出）".into());
    m.insert(
        "cmd.serve.tutorial_reset_failed".into(),
        "无法重置课程素材：{}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_no_dir".into(),
        "没有该文件夹：{}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_outside".into(),
        "实验室不能离开教程工作区".into(),
    );
    m.insert("cmd.serve.tutorial_skipped".into(), "已跳过一步。".into());
    m.insert(
        "cmd.serve.tutorial_shell_failed".into(),
        "无法启动实验终端：{}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_gone".into(),
        "实验终端已退出：请重新开始本课".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_gone_err".into(),
        "实验终端不再读取输入：{}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_confused".into(),
        "实验终端已丢失当前课程：请重新开始本课".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_kept".into(),
        "`{}` 会关闭实验终端；请改为打开另一课".into(),
    );

    m.insert(
        "cmd.serve.mycom_example".into(),
        "  serve mycom --port 9000  在 9000 端口打开机器仪表盘".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_bind".into(),
        "  --bind, -b <addr>     绑定地址（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_port".into(),
        "  --port, -p <port>     监听端口（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.mycom_local_warning".into(),
        "绑定到非回环地址：任何能访问的人都能看到这台机器的进程和环境".into(),
    );
    m.insert("cmd.serve.mycom_serving".into(), "机器仪表盘：{}".into());
    m.insert(
        "cmd.serve.mycom_title".into(),
        "机器仪表盘（浏览器界面）".into(),
    );
    m.insert(
        "cmd.serve.ral_example".into(),
        "  serve ral --port 9000  在 9000 端口打开别名检查器".into(),
    );
    m.insert(
        "cmd.serve.ral_help_bind".into(),
        "  --bind, -b <addr>     绑定地址（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.ral_help_port".into(),
        "  --port, -p <port>     监听端口（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.ral_local_warning".into(),
        "绑定到回环：只有这台机器可以检查别名（用 --bind 0.0.0.0 共享）".into(),
    );
    m.insert(
        "cmd.serve.ral_read_only_warning".into(),
        "绑定到非回环：编辑已禁用；在 127.0.0.1 上重启以修改别名".into(),
    );
    m.insert("cmd.serve.ral_serving".into(), "别名检查器：{}".into());
    m.insert(
        "cmd.serve.ral_title".into(),
        "run 别名（浏览器界面）".into(),
    );
    m.insert(
        "cmd.serve.ran_example".into(),
        "  serve ran --port 9000  在 9000 端口打开任务仪表盘".into(),
    );
    m.insert(
        "cmd.serve.ran_example_run".into(),
        "  serve ran --allow-run  打开仪表盘并启用目标执行".into(),
    );
    m.insert(
        "cmd.serve.ran_help_allow_run".into(),
        "  --allow-run, -r       允许从仪表盘运行目标（仅回环）".into(),
    );
    m.insert(
        "cmd.serve.ran_help_bind".into(),
        "  --bind, -b <addr>     绑定地址（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.ran_help_port".into(),
        "  --port, -p <port>     监听端口（默认：{}）".into(),
    );
    m.insert(
        "cmd.serve.ran_local_warning".into(),
        "绑定到回环：只有这台机器可以检查 ranfile（用 --bind 0.0.0.0 共享）".into(),
    );
    m.insert(
        "cmd.serve.ran_run_enabled".into(),
        "目标执行已启用（仅回环）；运行不需要认证 — 请保持标签页私密".into(),
    );
    m.insert(
        "cmd.serve.ran_run_loopback".into(),
        "--allow-run 需要绑定回环地址（127.0.0.1、localhost 或 ::1）".into(),
    );
    m.insert("cmd.serve.ran_serving".into(), "任务仪表盘：{}".into());
    m.insert(
        "cmd.serve.ran_title".into(),
        "任务仪表盘（浏览器界面）".into(),
    );
    m.insert(
        "cmd.serve.services_row_calmath".into(),
        "  calmath       计算器：数学、编码、解码和转换".into(),
    );
    m.insert(
        "cmd.serve.services_row_mycom".into(),
        "  mycom         机器仪表盘：CPU、内存、磁盘、进程、规格和环境".into(),
    );
    m.insert(
        "cmd.serve.services_row_ral".into(),
        "  ral           别名工作台：列出别名、查看提示、预览展开".into(),
    );
    m.insert(
        "cmd.serve.services_row_ran".into(),
        "  ran           任务仪表盘：查看 NTCRANFILE 目标、依赖和 dry-run 计划".into(),
    );

    m.insert(
        "cmd.serve.services_row_editor".into(),
        "  editor        网页编辑器：nfe 资源管理器、标签页、终端、Monaco 与全部模式".into(),
    );
    m.insert(
        "cmd.serve.editor_title".into(),
        "网页编辑器（React + Monaco + 终端）".into(),
    );
    m.insert(
        "cmd.serve.editor_usage".into(),
        "serve editor [workspace] [--port 48765] [--bind 127.0.0.1] [--auth user:pass]".into(),
    );
    m.insert(
        "cmd.serve.editor_help_port".into(),
        "  --port, -p <port>     监听端口（默认：48765）".into(),
    );
    m.insert(
        "cmd.serve.editor_help_bind".into(),
        "  --bind, -b <addr>     绑定地址（默认：127.0.0.1）".into(),
    );
    m.insert(
        "cmd.serve.editor_help_auth".into(),
        "  --auth <user:pass>    需要登录（HTTP Basic + 会话 Cookie）".into(),
    );
    m.insert(
        "cmd.serve.editor_example".into(),
        "  serve editor            在当前文件夹打开网页编辑器".into(),
    );
    m.insert(
        "cmd.serve.editor_serving".into(),
        "网页编辑器运行于 {}".into(),
    );
    m.insert(
        "cmd.serve.editor_local_off".into(),
        "绑定到非回环地址：已禁用文件写入、终端和命令执行".into(),
    );
    m.insert(
        "cmd.serve.editor_local_only".into(),
        "已拒绝：此操作仅允许回环绑定".into(),
    );
    m.insert(
        "cmd.serve.editor_auth_invalid".into(),
        "--auth 值无效，应为 user:pass".into(),
    );
    m.insert(
        "cmd.serve.editor_bad_origin".into(),
        "已拒绝跨源请求".into(),
    );
    m.insert(
        "cmd.serve.editor_not_found".into(),
        "未找到".into(),
    );
    m.insert(
        "cmd.serve.editor_bad_request".into(),
        "无效请求：{}".into(),
    );
    m.insert(
        "cmd.serve.editor_path_outside".into(),
        "路径在工作区根目录之外".into(),
    );
    m.insert(
        "cmd.serve.editor_too_large".into(),
        "文件过大，网页编辑器无法打开".into(),
    );
    m.insert(
        "cmd.serve.editor_write_failed".into(),
        "写入失败：{}".into(),
    );
    m.insert("cmd.serve.services_row_nsheet".into(), "  nsheet        电子表格网页界面：打开/新建 CSV/TSV/JSON/XLSX/XLS（编辑需 --allow-write）".into());
    m.insert("cmd.serve.nsheet_no_auth".into(), "`serve nsheet` 不支持 --auth".into());
    m.insert("cmd.serve.nsheet_serving".into(), "电子表格服务器运行于 {}（{}）".into());
    m.insert("cmd.serve.nsheet_title".into(), "电子表格（网页界面）".into());
    m.insert("cmd.serve.nsheet_usage".into(), "serve nsheet [目录] [--port 8000] [--allow-write] [选项]".into());
    m.insert("cmd.serve.nsheet_no_dir".into(), "未找到目录 '{}'".into());
    m.insert("cmd.serve.example_nsheet_default".into(), "  serve nsheet              在 nsheet 默认端口启动电子表格界面".into());
    m.insert("cmd.serve.example_nsheet_port".into(), "  serve nsheet --port 9000  在 9000 端口启动电子表格界面".into());
    m.insert("cmd.serve.example_nsheet_dir".into(), "  serve nsheet ./data       打开 ./data 中的表格".into());
    m.insert("cmd.serve.nsheet_help_allow_write".into(), "  --allow-write         允许新建、编辑并保存 CSV/TSV/JSON/XLSX/XLS 文件（默认关闭）".into());
    m.insert("cmd.serve.example_nsheet_write".into(), "  serve nsheet --allow-write  允许新建/编辑并保存 CSV、TSV、JSON、XLSX 和 XLS".into());
    m.insert("cmd.serve.services_row_ndoc".into(), "  ndoc          文档网页界面：打开/新建 DOCX/DOC/HTML/Markdown/TXT，编辑并保存（编辑需 --allow-write）".into());
    m.insert("cmd.serve.services_row_nppt".into(), "  nppt          PowerPoint 演示查看器网页界面：打开 PPTX、缩略图和幻灯片放映（只读）".into());
    m.insert("cmd.serve.ndoc_no_auth".into(), "`serve ndoc` 不支持 --auth".into());
    m.insert("cmd.serve.ndoc_serving".into(), "文档服务器运行于 {}".into());
    m.insert("cmd.serve.ndoc_title".into(), "文档编辑器（网页界面）".into());
    m.insert("cmd.serve.ndoc_usage".into(), "serve ndoc [目录] [--port 8000] [--allow-write] [选项]".into());
    m.insert("cmd.serve.ndoc_no_dir".into(), "未找到目录 '{}'".into());
    m.insert("cmd.serve.example_ndoc_default".into(), "  serve ndoc              在 ndoc 默认端口启动文档编辑器".into());
    m.insert("cmd.serve.example_ndoc_port".into(), "  serve ndoc --port 9000  在 9000 端口启动文档编辑器".into());
    m.insert("cmd.serve.example_ndoc_dir".into(), "  serve ndoc ./docs        打开 ./docs 中的文档".into());
    m.insert("cmd.serve.nppt_no_auth".into(), "`serve nppt` 不支持 --auth".into());
    m.insert("cmd.serve.nppt_help_allow_write".into(), "  --allow-write         允许编辑幻灯片并保存回 PPTX 文件（默认关闭）".into());
    m.insert("cmd.serve.nppt_serving".into(), "演示服务器运行于 {}".into());
    m.insert("cmd.serve.nppt_title".into(), "演示查看器（网页界面）".into());
    m.insert("cmd.serve.nppt_usage".into(), "serve nppt [目录] [--port 8000] [选项]".into());
    m.insert("cmd.serve.nppt_no_dir".into(), "未找到目录 '{}'".into());
    m.insert("cmd.serve.example_nppt_default".into(), "  serve nppt              在 nppt 默认端口启动演示查看器".into());
    m.insert("cmd.serve.example_nppt_port".into(), "  serve nppt --port 9000  在 9000 端口启动演示查看器".into());
    m.insert("cmd.serve.example_nppt_dir".into(), "  serve nppt ./slides      打开 ./slides 中的演示文稿".into());
    m.insert("cmd.serve.ndoc_help_allow_write".into(), "  --allow-write         允许新建、编辑并保存 DOCX/HTML/Markdown/TXT 文件（默认关闭）".into());
    m.insert("cmd.serve.example_ndoc_write".into(), "  serve ndoc --allow-write  允许新建/编辑并保存 DOCX、HTML、Markdown 和 TXT".into());
    m.insert("cmd.serve.ndoc_msg_path_required".into(), "需要提供路径".into());
    m.insert("cmd.serve.ndoc_msg_path_not_allowed".into(), "不允许该路径".into());
    m.insert("cmd.serve.ndoc_msg_not_found".into(), "该文件不在所服务的文件夹中".into());
    m.insert("cmd.serve.ndoc_msg_open_only".into(), "只能打开 DOCX、DOC、HTML、Markdown 或 TXT 文件".into());
    m.insert("cmd.serve.ndoc_msg_create_disabled".into(), "已禁用创建文件。请使用 --allow-write 重新启动 `serve ndoc` 以创建文档".into());
    m.insert("cmd.serve.ndoc_msg_bad_json".into(), "JSON 请求内容无效".into());
    m.insert("cmd.serve.ndoc_msg_name_required".into(), "需要提供文件名".into());
    m.insert("cmd.serve.ndoc_msg_name_not_allowed".into(), "不允许该文件名".into());
    m.insert("cmd.serve.ndoc_msg_create_only".into(), "只能创建 DOCX、DOC、HTML、Markdown 或 TXT 文件".into());
    m.insert("cmd.serve.ndoc_msg_exists".into(), "已存在同名文件".into());
    m.insert("cmd.serve.ndoc_msg_save_disabled".into(), "已禁用保存。请使用 --allow-write 重新启动 `serve ndoc` 以保存更改".into());
    m.insert("cmd.serve.ndoc_msg_save_only".into(), "只能保存 DOCX、HTML、Markdown 和 TXT 文件".into());
    m.insert("cmd.serve.ndoc_msg_doc_required".into(), "需要提供 doc".into());
    m.insert("cmd.serve.ndoc_msg_invalid_doc".into(), "文档数据无效".into());
    m.insert("cmd.serve.ndoc_msg_payload_too_large".into(), "请求内容过大".into());
    m.insert("cmd.serve.ndoc_msg_bad_request".into(), "请求无效".into());
    m.insert("cmd.serve.ndoc_msg_unknown_endpoint".into(), "未知的 ndoc 端点".into());
    m.insert("cmd.serve.ndoc_msg_write_failed".into(), "写入失败：{}".into());
    m.insert("cmd.serve.ndoc_msg_read_failed".into(), "读取文件失败：{}".into());
    m.insert("cmd.serve.ndoc_msg_asset_unsupported".into(), "图片 '{}' 的类型 '{}' 不受支持。仅支持 PNG、JPEG 或 GIF 图片".into());
    m.insert("cmd.serve.ndoc_msg_asset_no_data".into(), "图片 '{}' 没有图像数据".into());
    m.insert("cmd.serve.ndoc_msg_asset_too_large".into(), "图片 '{}' 大于 10 MB".into());
    m.insert("cmd.serve.ndoc_msg_asset_bad_base64".into(), "图片 '{}' 的 base64 数据无效".into());
    m.insert("cmd.serve.ndoc_msg_asset_bad_data".into(), "图片 '{}' 不是有效的 PNG、JPEG 或 GIF 数据".into());
    m.insert("cmd.serve.ndoc_msg_assets_total".into(), "文档图片超过 64 MB 总限制".into());
    m.insert("cmd.serve.ndoc_msg_docx_open_failed".into(), "打开 DOCX 失败：{}".into());
    m.insert("cmd.serve.ndoc_msg_docx_invalid".into(), "DOCX 文件无效：{}".into());
    m.insert("cmd.serve.ndoc_msg_docx_missing_document".into(), "DOCX 文件无效：缺少 word/document.xml".into());
    m.insert("cmd.serve.ndoc_msg_docx_bad_xml".into(), "DOCX 文档 XML 无效".into());
    m.insert("cmd.serve.ndoc_msg_docx_missing_body".into(), "DOCX 文件无效：缺少文档正文".into());
    m.insert("cmd.serve.ndoc_msg_docx_xml_parse".into(), "XML 解析错误：{}".into());
    m.insert("cmd.serve.ndoc_msg_docx_zip_write".into(), "ZIP 写入失败：{}".into());
    m.insert("cmd.serve.ndoc_msg_docx_zip_finish".into(), "ZIP 完成失败：{}".into());
    m.insert("cmd.serve.ndoc_warn_image_format".into(), "图片 '{}' 的格式不受支持（请使用 PNG、JPEG 或 GIF），已跳过".into());
    m.insert("cmd.serve.ndoc_warn_image_size".into(), "图片 '{}' 大于 10 MB，已跳过".into());
    m.insert("cmd.serve.ndoc_warn_image_invalid".into(), "图片 '{}' 不是有效的 PNG、JPEG 或 GIF 数据，已跳过".into());
    m.insert("cmd.serve.ndoc_warn_docx_features".into(), "某些 Word 功能（页眉、页脚、批注、修订、域或对象）不会显示，并会在保存时丢弃".into());
    m.insert("cmd.serve.ndoc_warn_image_no_asset".into(), "图片 '{}' 没有可用的资源数据，已跳过".into());
    m.insert("cmd.serve.ndoc_warn_html_missing_image".into(), "缺少图片 '{}'，已跳过".into());
    m.insert("cmd.serve.ndoc_warn_html_invalid_image".into(), "嵌入的图片无效、大于 10 MB 或不是 PNG/JPEG/GIF，已跳过".into());
    m.insert("cmd.serve.ndoc_warn_external_image".into(), "不加载外部图片 URL；仅支持嵌入的数据图片".into());
    m.insert("cmd.serve.ndoc_warn_md_font_family".into(), "Markdown 会丢弃字体，不会保存".into());
    m.insert("cmd.serve.ndoc_warn_md_font_size".into(), "Markdown 会丢弃字号，不会保存".into());
    m.insert("cmd.serve.ndoc_warn_md_color".into(), "Markdown 会丢弃文字颜色和高亮，不会保存".into());
    m.insert("cmd.serve.ndoc_warn_md_underline".into(), "Markdown 会丢弃下划线/删除线格式".into());
    m.insert("cmd.serve.ndoc_warn_md_align".into(), "Markdown 会丢弃段落对齐，不会保存".into());
    m.insert("cmd.serve.ndoc_warn_md_images".into(), "Markdown 会丢弃图片；保存为 DOCX 或 HTML 后请重新添加".into());
    m.insert("cmd.serve.ndoc_warn_md_external_image".into(), "Markdown 图片需要嵌入的 data URL；不加载外部图片链接".into());
    m.insert("cmd.serve.ndoc_warn_txt_plain".into(), "TXT 仅保存纯文本；富格式、列表、表格和图片会被简化或丢弃".into());
    m.insert("cmd.serve.ndoc_ui_loading".into(), "正在加载 {}…".into());
    m.insert("cmd.serve.ndoc_ui_loaded".into(), "已加载 {}".into());
    m.insert("cmd.serve.ndoc_ui_load_failed".into(), "加载失败：{}".into());
    m.insert("cmd.serve.ndoc_ui_saving".into(), "正在保存…".into());
    m.insert("cmd.serve.ndoc_ui_saved".into(), "已保存 {}".into());
    m.insert("cmd.serve.ndoc_ui_save_failed".into(), "保存失败：{}".into());
    m.insert("cmd.serve.ndoc_ui_saving_needs_write".into(), "保存需要 --allow-write".into());
    m.insert("cmd.serve.ndoc_ui_created".into(), "已创建 {}".into());
    m.insert("cmd.serve.ndoc_ui_create_failed".into(), "创建失败：{}".into());
    m.insert("cmd.serve.ndoc_ui_read_only_new".into(), "只读：请使用 --allow-write 重新启动 serve ndoc".into());
    m.insert("cmd.serve.ndoc_ui_name_required".into(), "请先输入文件名".into());
    m.insert("cmd.serve.ndoc_ui_no_files".into(), "此文件夹中没有 DOCX、DOC、HTML、Markdown 或 TXT 文件。".into());
    m.insert("cmd.serve.ndoc_ui_list_failed".into(), "无法列出文件：{}".into());
    m.insert("cmd.serve.ndoc_ui_folder".into(), "文件夹：{}".into());
    m.insert("cmd.serve.ndoc_ui_image_type_only".into(), "仅支持 PNG、JPEG 或 GIF 图片".into());
    m.insert("cmd.serve.ndoc_ui_image_too_large".into(), "图片大于 10 MB".into());
    m.insert("cmd.serve.ndoc_ui_images_total_limit".into(), "文档图片将超过 64 MB 总限制".into());
    m.insert("cmd.serve.ndoc_ui_image_read_failed".into(), "无法读取图片".into());
    m.insert("cmd.serve.ndoc_ui_image_invalid".into(), "不是有效的 PNG、JPEG 或 GIF 图片".into());
    m.insert("cmd.serve.ndoc_ui_image_load_failed".into(), "无法加载图片".into());
    m.insert("cmd.serve.ndoc_ui_image_file_read_failed".into(), "无法读取图片文件".into());
    m.insert("cmd.serve.ndoc_ui_image_inserted".into(), "已插入图片".into());
    m.insert("cmd.serve.ndoc_ui_image_replaced".into(), "已替换图片".into());
    m.insert("cmd.serve.ndoc_ui_image_updated".into(), "已更新图片".into());
    m.insert("cmd.serve.ndoc_ui_unsaved_confirm".into(), "有未保存的更改。要打开其他文档吗？".into());
    m.insert("cmd.serve.ndoc_ui_click_in_document".into(), "请先在文档中单击".into());
    m.insert("cmd.serve.ndoc_ui_place_cursor".into(), "请先将光标放在段落中".into());
    m.insert("cmd.serve.ndoc_ui_nothing_undo".into(), "没有可撤销的操作".into());
    m.insert("cmd.serve.ndoc_ui_nothing_redo".into(), "没有可重做的操作".into());
    m.insert("cmd.serve.ndoc_ui_undo".into(), "撤销".into());
    m.insert("cmd.serve.ndoc_ui_redo".into(), "重做".into());
    m.insert("cmd.serve.ndoc_ui_page_layout_updated".into(), "页面布局已更新".into());
    m.insert("cmd.serve.ndoc_ui_column_width_updated".into(), "列宽已更新".into());
    m.insert("cmd.serve.ndoc_warn_doc_legacy".into(), "旧版 .doc：仅读取文本和基本格式，复杂 Word 特性会被丢弃".into());
    m.insert("cmd.serve.ndoc_warn_doc_images".into(), "旧版 .doc 保存时会丢弃嵌入图片".into());
}

use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("cmd.serve.db_title".into(), "Database:".into());

    m.insert(
        "cmd.serve.example_default".into(),
        "  serve files            HTTP on the files default port".into(),
    );

    m.insert(
        "cmd.serve.example_port".into(),
        "  serve files 3000       HTTP on port 3000".into(),
    );

    m.insert(
        "cmd.serve.example_spa".into(),
        "  serve files --spa      SPA fallback for React Router".into(),
    );

    m.insert(
        "cmd.serve.example_tunnel".into(),
        "  serve files --tunnel   HTTP + cloudflared tunnel".into(),
    );

    m.insert("cmd.serve.examples_title".into(), "Examples:".into());

    m.insert(
        "cmd.serve.files_stored_title".into(),
        "Files stored in:".into(),
    );

    m.insert(
        "cmd.serve.help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.help_help".into(),
        "  --help, -h            Show this help".into(),
    );

    m.insert(
        "cmd.serve.help_port".into(),
        "  --port, -p <port>     Port to listen on (default: per service, see `serve config`)"
            .into(),
    );

    m.insert(
        "cmd.serve.help_spa".into(),
        "  --spa                 SPA mode (fallback to index.html)".into(),
    );

    m.insert("cmd.serve.help_title".into(), "HTTP File Server".into());

    m.insert(
        "cmd.serve.help_tunnel".into(),
        "  --tunnel, -t          Expose via cloudflared tunnel".into(),
    );

    m.insert(
        "cmd.serve.help_share".into(),
        "  --share [path]        Check internet, show LAN URL + QR for phones".into(),
    );

    m.insert(
        "cmd.serve.help_qr".into(),
        "  --qr                  Force QR display (implies --share)".into(),
    );

    m.insert(
        "cmd.serve.help_no_qr".into(),
        "  --no-qr               Suppress QR display".into(),
    );

    m.insert(
        "cmd.serve.help_quiet".into(),
        "  --quiet, --no-log     Disable transfer/file-operation access log".into(),
    );

    m.insert(
        "cmd.serve.example_share".into(),
        "  serve files 8080 --share  Check internet, print LAN URL + QR".into(),
    );

    m.insert(
        "cmd.serve.share_checking".into(),
        "Checking internet connection...".into(),
    );

    m.insert(
        "cmd.serve.share_online".into(),
        "Internet OK — share mode".into(),
    );

    m.insert(
        "cmd.serve.share_offline".into(),
        "No internet connection — showing localhost only.".into(),
    );

    m.insert("cmd.serve.share_lan_title".into(), "LAN:".into());

    m.insert("cmd.serve.share_path_title".into(), "Share:".into());

    m.insert(
        "cmd.serve.share_no_lan".into(),
        "No LAN address found — showing localhost only.".into(),
    );

    m.insert(
        "cmd.serve.share_bound_loopback".into(),
        "Bound to loopback: LAN devices cannot reach this server (use default 0.0.0.0).".into(),
    );

    m.insert(
        "cmd.serve.share_not_private".into(),
        "Detected address {} is not a private LAN range.".into(),
    );

    m.insert(
        "cmd.serve.share_not_private_hint".into(),
        "Expected 10.x.x.x, 172.16-31.x.x or 192.168.x.x for phone sharing.".into(),
    );

    m.insert(
        "cmd.serve.share_qr_fail".into(),
        "QR render failed: {}".into(),
    );

    m.insert(
        "cmd.serve.help_usage".into(),
        "serve files [port] [options]".into(),
    );

    m.insert(
        "cmd.serve.help_web_dir".into(),
        "  --web-dir, -w <dir>   Serve custom frontend directory".into(),
    );

    m.insert(
        "cmd.serve.help_auth".into(),
        "  --auth <user:pass>    Require login for /api/* (e.g. --auth admin:secret)".into(),
    );

    m.insert(
        "cmd.serve.help_lock".into(),
        "  --lock                Read-only: allow download/list, block upload/edit/create/delete"
            .into(),
    );

    m.insert(
        "cmd.serve.lock_on".into(),
        "Read-only mode (--lock): uploads, edits, creates and deletes are blocked".into(),
    );
    m.insert(
        "cmd.serve.url_web".into(),
        "web UI:        {}  (browse + drag-and-drop upload)".into(),
    );

    m.insert(
        "cmd.serve.url_upload".into(),
        "upload:        {}  (POST multipart, field 'file')".into(),
    );

    m.insert(
        "cmd.serve.url_download".into(),
        "download:      {}  (append the file path)".into(),
    );

    m.insert(
        "cmd.serve.url_info".into(),
        "info:          {}  (what this is + curl/wget/ntc recipes)".into(),
    );

    m.insert(
        "cmd.serve.example_auth".into(),
        "  serve files 8080 --auth admin:secret   HTTP on 8080, API needs login".into(),
    );

    m.insert(
        "cmd.serve.invalid_auth".into(),
        "Invalid --auth (use --auth <user:pass>)".into(),
    );

    m.insert(
        "cmd.serve.missing_auth".into(),
        "Missing value for --auth".into(),
    );

    m.insert(
        "cmd.serve.auth_on".into(),
        "API auth enabled for user '{}'".into(),
    );

    m.insert("cmd.serve.invalid_port".into(), "Invalid port".into());

    m.insert("cmd.serve.missing_bind".into(), "Missing bind".into());

    m.insert("cmd.serve.missing_dir".into(), "Missing dir".into());

    m.insert("cmd.serve.missing_port".into(), "Missing port".into());

    m.insert("cmd.serve.options_title".into(), "Options:".into());

    m.insert("cmd.serve.stopped".into(), "Server stopped.".into());

    m.insert("cmd.serve.unknown_option".into(), "Unknown: {}".into());

    m.insert("cmd.serve.usage_title".into(), "Usage:".into());

    m.insert(
        "cmd.serve.cloudflared_starting".into(),
        "Cloudflared tunnel starting (PID {})".into(),
    );

    m.insert(
        "cmd.serve.cloudflared_missing".into(),
        "cloudflared not found: {}. Install: {}".into(),
    );

    m.insert(
        "cmd.serve.chess_soon".into(),
        "`serve chess` is coming soon (online multiplayer)".into(),
    );

    m.insert(
        "cmd.serve.services_title".into(),
        "Serve — pick a service".into(),
    );

    m.insert(
        "cmd.serve.services_usage".into(),
        "serve <service> [options]  (bare `serve` runs nothing)".into(),
    );

    m.insert(
        "cmd.serve.services_help_usage".into(),
        "serve <service> help  Show every flag and example for one service".into(),
    );

    m.insert("cmd.serve.services_header".into(), "Services:".into());

    m.insert(
        "cmd.serve.services_row_files".into(),
        "  files         File-drive web UI (upload/download in browser)".into(),
    );

    m.insert(
        "cmd.serve.services_row_http".into(),
        "  http-server   Static server for the current directory".into(),
    );

    m.insert(
        "cmd.serve.services_row_chess".into(),
        "  chess         2-player hotseat chess in the browser".into(),
    );

    m.insert(
        "cmd.serve.services_row_git".into(),
        "  git           Git GUI: status, diff, stage, commit, branches, tags, stash, push/pull"
            .into(),
    );

    m.insert(
        "cmd.serve.services_row_arc".into(),
        "  arc           Archive GUI: create, browse/extract archives".into(),
    );

    m.insert(
        "cmd.serve.services_row_theme".into(),
        "  theme         Theme GUI: edit, preview, save and apply themes".into(),
    );

    m.insert(
        "cmd.serve.services_row_config".into(),
        "  config        Show/set per-service defaults (port, bind)".into(),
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
        "  serve ndb --write".into(),
    );

    m.insert(
        "cmd.serve.http_title".into(),
        "HTTP Static Server (CWD)".into(),
    );

    m.insert(
        "cmd.serve.http_usage".into(),
        "serve http-server [dir] [--port 8000] [options]".into(),
    );

    m.insert(
        "cmd.serve.example_http_default".into(),
        "  serve http-server            Serve CWD on the http-server default port".into(),
    );

    m.insert(
        "cmd.serve.example_http_dir".into(),
        "  serve http-server ./dist --port 8001   Serve ./dist on 8001".into(),
    );

    m.insert(
        "cmd.serve.example_http_auth".into(),
        "  serve http-server --auth admin:secret  Require login".into(),
    );

    m.insert(
        "cmd.serve.help_auth_http".into(),
        "  --auth <user:pass>    Require login for all routes (e.g. --auth admin:secret)".into(),
    );

    m.insert("cmd.serve.http_serving".into(), "Serving".into());

    m.insert(
        "cmd.serve.http_no_dir".into(),
        "Directory '{}' not found".into(),
    );

    m.insert(
        "cmd.serve.current_defaults".into(),
        "Configured defaults (serve config): port {}, bind {}".into(),
    );

    m.insert(
        "cmd.serve.chess_no_auth".into(),
        "`serve chess` takes no --auth (hotseat has no login)".into(),
    );

    m.insert("cmd.serve.chess_serving".into(), "Chess server on".into());

    m.insert(
        "cmd.serve.chess_title".into(),
        "Chess (2-player hotseat)".into(),
    );

    m.insert(
        "cmd.serve.chess_usage".into(),
        "serve chess [--port 8000] [options]".into(),
    );

    m.insert(
        "cmd.serve.example_chess_default".into(),
        "  serve chess              Chess on the chess default port".into(),
    );

    m.insert(
        "cmd.serve.example_chess_port".into(),
        "  serve chess --port 9000  Chess on port 9000".into(),
    );

    m.insert(
        "cmd.serve.help_online".into(),
        "  --online              Enable online lobby + rooms (guests, quick match, coach rooms)"
            .into(),
    );

    m.insert(
        "cmd.serve.example_chess_online".into(),
        "  serve chess --online -b 0.0.0.0 --share  Online chess over LAN with QR".into(),
    );

    m.insert(
        "cmd.serve.git_serving".into(),
        "Git server on {} ({})".into(),
    );

    m.insert("cmd.serve.git_title".into(), "Git (browser UI)".into());

    m.insert(
        "cmd.serve.git_usage".into(),
        "serve git [dir] [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.git_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );

    m.insert(
        "cmd.serve.git_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );

    m.insert(
        "cmd.serve.git_example".into(),
        "  serve git --port 9000  Serve the current repository on 9000".into(),
    );

    m.insert(
        "cmd.serve.git_no_repo".into(),
        "Not a git repository: {}".into(),
    );

    m.insert(
        "cmd.serve.git_no_git".into(),
        "git is not installed or not on PATH".into(),
    );

    m.insert(
        "cmd.serve.git_local_warning".into(),
        "Bound to loopback: LAN devices cannot reach this server (use --bind 0.0.0.0).".into(),
    );

    m.insert(
        "cmd.serve.arc_serving".into(),
        "Archive server on {} ({})".into(),
    );

    m.insert("cmd.serve.arc_title".into(), "Archive (browser UI)".into());

    m.insert(
        "cmd.serve.arc_usage".into(),
        "serve arc [dir] [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.arc_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );

    m.insert(
        "cmd.serve.arc_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );

    m.insert(
        "cmd.serve.arc_example".into(),
        "  serve arc --port 9000  Serve the current directory on 9000".into(),
    );

    m.insert(
        "cmd.serve.arc_no_dir".into(),
        "Directory '{}' not found".into(),
    );

    m.insert(
        "cmd.serve.arc_local_warning".into(),
        "Bound to loopback: LAN devices cannot reach this server (use --bind 0.0.0.0).".into(),
    );

    m.insert("cmd.serve.theme_title".into(), "Theme (browser UI)".into());

    m.insert(
        "cmd.serve.theme_usage".into(),
        "serve theme [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.theme_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );

    m.insert(
        "cmd.serve.theme_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );

    m.insert(
        "cmd.serve.theme_example".into(),
        "  serve theme --port 9000  Edit themes on port 9000".into(),
    );

    m.insert(
        "cmd.serve.theme_serving".into(),
        "Theme server on {} ({})".into(),
    );

    m.insert(
        "cmd.serve.theme_local_warning".into(),
        "Bound to loopback: LAN devices cannot reach this server (use --bind 0.0.0.0).".into(),
    );

    m.insert(
        "cmd.serve.services_row_ndb".into(),
        "  ndb           SQLite browser: pick a database in the folder, browse it, optional --write".into(),
    );

    m.insert("cmd.serve.ndb_title".into(), "Database browser".into());

    m.insert(
        "cmd.serve.ndb_usage".into(),
        "serve ndb [--port 8000] [--bind addr] [--auth user:pass] [--write]".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_write".into(),
        "  --write               Allow INSERT/UPDATE/DELETE/REPLACE; a <name>.bak.<stamp> copy is made before the first write".into(),
    );

    m.insert(
        "cmd.serve.ndb_serving".into(),
        "Serving the databases in {} on {}".into(),
    );

    m.insert(
        "cmd.serve.ndb_write_on".into(),
        "Writes enabled: one INSERT, UPDATE, DELETE or REPLACE at a time; a <name>.bak.<stamp> backup lands next to the database before its first write.".into(),
    );

    m.insert(
        "cmd.serve.ndb_readonly".into(),
        "Read-only: SELECT, PRAGMA, EXPLAIN, WITH, VALUES and TABLE only; start with --write to allow row-level writes.".into(),
    );

    m.insert(
        "cmd.serve.ndb_local_warning".into(),
        "Loopback only: LAN devices cannot reach this server (use --bind 0.0.0.0 plus --auth to share).".into(),
    );

    m.insert(
        "cmd.serve.ndb_no_db".into(),
        "No readable SQLite database found in {} - copy a .db, .sqlite or .sqlite3 file there"
            .into(),
    );

    m.insert(
        "cmd.serve.ndb_flags_only".into(),
        "'{}' is not an option: `serve ndb` takes flags only - pick the database in the page"
            .into(),
    );

    m.insert(
        "cmd.serve.ndb_requires_auth".into(),
        "Refusing to expose the database on {} without --auth <user:pass>".into(),
    );

    m.insert(
        "cmd.serve.ndb_example".into(),
        "  serve ndb --port 9000  List this folder's databases on port 9000".into(),
    );

    m.insert(
        "cmd.serve.services_row_fake".into(),
        "  fake          Fake-data GUI: pick types or a saved group, preview rows".into(),
    );

    m.insert(
        "cmd.serve.services_row_config".into(),
        "  config        Configuration GUI: every setting and serve default in the browser".into(),
    );

    m.insert(
        "cmd.serve.services_example_fake".into(),
        "  serve fake --port 9000".into(),
    );

    m.insert(
        "cmd.serve.fake_title".into(),
        "Fake data (browser UI)".into(),
    );

    m.insert(
        "cmd.serve.fake_usage".into(),
        "serve fake [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.fake_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );

    m.insert(
        "cmd.serve.fake_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );

    m.insert(
        "cmd.serve.fake_example".into(),
        "  serve fake --port 9000  Open the fake-data UI on port 9000".into(),
    );

    m.insert(
        "cmd.serve.fake_serving".into(),
        "Fake-data server on {}".into(),
    );

    m.insert(
        "cmd.serve.fake_local_warning".into(),
        "Bound to loopback: LAN devices cannot reach this server (use --bind 0.0.0.0).".into(),
    );

    m.insert(
        "cmd.serve.config_title".into(),
        "NTC configuration (browser UI)".into(),
    );

    m.insert(
        "cmd.serve.config_usage".into(),
        "serve config [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.config_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );

    m.insert(
        "cmd.serve.config_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );

    m.insert(
        "cmd.serve.config_example".into(),
        "  serve config --port 9000  Open the configuration UI on port 9000".into(),
    );

    m.insert(
        "cmd.serve.config_serving".into(),
        "Configuration server on {}".into(),
    );

    m.insert(
        "cmd.serve.config_local_warning".into(),
        "Bound to loopback: LAN devices cannot reach this server (use --bind 0.0.0.0).".into(),
    );

    m.insert(
        "cmd.serve.services_row_backup".into(),
        "  backup        Backup GUI: create, diff, restore, undo, clear this folder".into(),
    );

    m.insert(
        "cmd.serve.services_example_backup".into(),
        "  serve backup --port 9000".into(),
    );

    m.insert(
        "cmd.serve.backup_title".into(),
        "Backup (browser UI)".into(),
    );

    m.insert(
        "cmd.serve.backup_usage".into(),
        "serve backup [path] [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.backup_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );

    m.insert(
        "cmd.serve.backup_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );

    m.insert(
        "cmd.serve.backup_example".into(),
        "  serve backup --port 9000  Manage this folder's backups on port 9000".into(),
    );

    m.insert(
        "cmd.serve.backup_serving".into(),
        "Backup server on {} ({})".into(),
    );

    m.insert(
        "cmd.serve.backup_local_warning".into(),
        "Bound to loopback: LAN devices cannot reach this server (use --bind 0.0.0.0).".into(),
    );

    m.insert(
        "cmd.serve.backup_no_dir".into(),
        "Directory '{}' not found".into(),
    );

    m.insert(
        "cmd.serve.services_row_mdview".into(),
        "  mdview        Markdown editor with a live preview (writes .md files)".into(),
    );

    m.insert(
        "cmd.serve.mdview_title".into(),
        "Markdown editor (browser UI)".into(),
    );

    m.insert(
        "cmd.serve.mdview_usage".into(),
        "serve mdview [dir] [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.mdview_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );

    m.insert(
        "cmd.serve.mdview_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );

    m.insert(
        "cmd.serve.mdview_example".into(),
        "  serve mdview docs --port 9000  Edit the markdown under docs/ on port 9000".into(),
    );

    m.insert(
        "cmd.serve.mdview_serving".into(),
        "Markdown editor for {} on {}".into(),
    );

    m.insert("cmd.serve.mdview_no_dir".into(), "Not a folder: {}".into());

    m.insert(
        "cmd.serve.mdview_local_warning".into(),
        "Bound to loopback: only this machine can edit these files (use --bind 0.0.0.0 to share)"
            .into(),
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
        "cmd.serve.mycom_help_allow_edit".into(),
        "  --allow-edit, -e      Enable the user/system PATH and startup editors".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_all".into(),
        "  --all                 Also probe GPU and Wi-Fi hardware".into(),
    );
    m.insert(
        "cmd.serve.mycom_edit_disabled".into(),
        "Editing is disabled: restart the dashboard with --allow-edit".into(),
    );
    m.insert(
        "cmd.serve.mycom_edit_needs_admin".into(),
        "Editing PATH requires an elevated shell (administrator or root)".into(),
    );
    m.insert(
        "cmd.serve.mycom_bad_level".into(),
        "Unknown PATH level: {}".into(),
    );
    m.insert(
        "cmd.serve.mycom_unknown_action".into(),
        "Unknown action: {}".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_entry_required".into(),
        "A directory is required".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_entry_invalid".into(),
        "Directory is too long or contains a line break".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_index_required".into(),
        "Path positions are required".into(),
    );
    m.insert(
        "cmd.serve.mycom_startup_name_required".into(),
        "Startup entry name is required (max 128 characters)".into(),
    );
    m.insert(
        "cmd.serve.mycom_startup_command_invalid".into(),
        "Startup command is too long or contains a line break".into(),
    );

    m.insert(
        "cmd.serve.services_row_calmath".into(),
        "  calmath       Calculator: math, encode, decode and convert".into(),
    );
    m.insert(
        "cmd.serve.calmath_title".into(),
        "Calculator (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.calmath_usage".into(),
        "serve calmath [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.calmath_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.calmath_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.calmath_example".into(),
        "  serve calmath --port 9000  Open the calculator on port 9000".into(),
    );
    m.insert(
        "cmd.serve.calmath_serving".into(),
        "Calculator on {}".into(),
    );
    m.insert(
        "cmd.serve.calmath_empty_expression".into(),
        "Expression is required".into(),
    );
    m.insert(
        "cmd.serve.calmath_expression_too_long".into(),
        "Expression is too long (max {} characters)".into(),
    );
    m.insert(
        "cmd.serve.calmath_unknown_mode".into(),
        "Unknown mode: {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_igcare".into(),
        "  igcare        Ignore/care lists: the global and local stores, editable".into(),
    );
    m.insert(
        "cmd.serve.igcare_title".into(),
        "Ignore/care lists (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.igcare_usage".into(),
        "serve igcare [--port 8000] [--bind addr] [--allow-edit]".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_allow_edit".into(),
        "  --allow-edit, -e      Allow adding and removing entries (loopback only)".into(),
    );
    m.insert(
        "cmd.serve.igcare_example".into(),
        "  serve igcare --allow-edit  Open the dashboard with the list editors enabled".into(),
    );
    m.insert(
        "cmd.serve.igcare_serving".into(),
        "Ignore/care dashboard on {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_loopback_warning".into(),
        "--allow-edit needs a loopback bind: the lists stay read-only on this address".into(),
    );
    m.insert(
        "cmd.serve.igcare_edit_disabled".into(),
        "Editing is disabled: restart the dashboard with --allow-edit on loopback".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_store".into(),
        "Unknown store: {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_list".into(),
        "Unknown list: {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_action".into(),
        "Unknown action: {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_value_required".into(),
        "A value is required".into(),
    );
    m.insert(
        "cmd.serve.igcare_value_invalid".into(),
        "Value is too long (max {} characters) or contains a line break".into(),
    );
    m.insert(
        "cmd.serve.igcare_no_local_config".into(),
        "No ntconfig.toml in this directory: run `local init` to create the local store".into(),
    );
    m.insert(
        "cmd.serve.igcare_import_empty".into(),
        "The file is empty".into(),
    );
    m.insert(
        "cmd.serve.igcare_import_too_large".into(),
        "File is too large (max {} KiB)".into(),
    );
    m.insert(
        "cmd.serve.igcare_import_failed".into(),
        "Could not read the .ntc.igcare file: {}".into(),
    );
    m.insert(
        "cmd.serve.services_row_deadlock".into(),
        "  deadlock      Encrypted password vault, unlocked with the master password".into(),
    );
    m.insert(
        "cmd.serve.deadlock_title".into(),
        "Password vault (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.deadlock_usage".into(),
        "serve deadlock [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.deadlock_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.deadlock_help_bind".into(),
        "  --bind, -b <addr>     Bind address; loopback only (default: {})".into(),
    );
    m.insert(
        "cmd.serve.deadlock_example".into(),
        "  serve deadlock  Open the vault and unlock it with the master password".into(),
    );
    m.insert(
        "cmd.serve.deadlock_serving".into(),
        "Password vault on {}".into(),
    );
    m.insert(
        "cmd.serve.deadlock_loopback_only".into(),
        "--bind must be a loopback address (127.0.0.1, localhost or ::1): the vault API carries secrets".into(),
    );
    m.insert(
        "cmd.serve.deadlock_master_required".into(),
        "The master password is required".into(),
    );
    m.insert(
        "cmd.serve.deadlock_wrong_master".into(),
        "Wrong master password".into(),
    );
    m.insert(
        "cmd.serve.deadlock_no_vault".into(),
        "No vault yet: run `deadlock` in a terminal once to create it".into(),
    );
    m.insert(
        "cmd.serve.deadlock_vault_error".into(),
        "Could not read the vault: {}".into(),
    );
    m.insert(
        "cmd.serve.deadlock_name_required".into(),
        "A pass-env name is required".into(),
    );
    m.insert(
        "cmd.serve.deadlock_name_invalid".into(),
        "Names use letters, digits, `_`, `-` and `.` (max 64 characters)".into(),
    );
    m.insert(
        "cmd.serve.deadlock_password_required".into(),
        "The password is required".into(),
    );
    m.insert(
        "cmd.serve.deadlock_password_invalid".into(),
        "Password is too long (max {} characters) or contains a line break".into(),
    );
    m.insert(
        "cmd.serve.deadlock_secret_missing".into(),
        "No secret named {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_tutorial".into(),
        "  tutorial      Guided lessons: every step, hint and command, readable here".into(),
    );
    m.insert(
        "cmd.serve.tutorial_title".into(),
        "Tutorial (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_usage".into(),
        "serve tutorial [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.tutorial_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.tutorial_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.tutorial_example".into(),
        "  serve tutorial  Read the lessons here, then run `tutorial <lesson>` to practise".into(),
    );
    m.insert("cmd.serve.tutorial_serving".into(), "Tutorial on {}".into());
    m.insert(
        "cmd.serve.tutorial_workspace_error".into(),
        "Could not prepare the tutorial workspace: {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_network".into(),
        "  network       HTTP, DNS, port and web scans, ping/trace, transfers, mail, external tools".into(),
    );
    m.insert(
        "cmd.serve.network_title".into(),
        "Network bench (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.network_usage".into(),
        "serve network [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.network_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.network_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.network_example".into(),
        "  serve network  Build requests, scan, probe, transfer and mail from the browser".into(),
    );
    m.insert(
        "cmd.serve.network_serving".into(),
        "Network toolkit on {}".into(),
    );
    m.insert(
        "cmd.serve.network_invalid_payload".into(),
        "The request body must be JSON".into(),
    );
    m.insert(
        "cmd.serve.network_bad_method".into(),
        "Unsupported method: {}".into(),
    );
    m.insert(
        "cmd.serve.network_url_required".into(),
        "A URL is required".into(),
    );
    m.insert(
        "cmd.serve.network_url_too_long".into(),
        "URL is too long (max {} bytes)".into(),
    );
    m.insert(
        "cmd.serve.network_url_scheme".into(),
        "Only http:// and https:// URLs are supported".into(),
    );
    m.insert(
        "cmd.serve.network_body_too_large".into(),
        "Body is too large (max {} bytes)".into(),
    );
    m.insert(
        "cmd.serve.network_headers_invalid".into(),
        "Headers must be plain name/value pairs (max 100, 8 KB each, no line breaks)".into(),
    );
    m.insert(
        "cmd.serve.network_token_required".into(),
        "A bearer token is required".into(),
    );
    m.insert(
        "cmd.serve.network_user_required".into(),
        "A user name is required for basic auth".into(),
    );
    m.insert(
        "cmd.serve.network_request_failed".into(),
        "Request failed: {}".into(),
    );
    m.insert(
        "cmd.serve.network_host_required".into(),
        "A host is required".into(),
    );
    m.insert(
        "cmd.serve.network_bad_record".into(),
        "Unsupported record type: {}".into(),
    );
    m.insert(
        "cmd.serve.network_bad_ports".into(),
        "Invalid port range: {}".into(),
    );
    m.insert(
        "cmd.serve.network_too_many_ports".into(),
        "Too many ports in one sweep (max {})".into(),
    );
    m.insert(
        "cmd.serve.network_resolve_failed".into(),
        "Could not resolve the host: {}".into(),
    );
    m.insert(
        "cmd.serve.network_local_only".into(),
        "This tool runs on this machine: start the service on a loopback address to use it".into(),
    );
    m.insert(
        "cmd.serve.network_local_off".into(),
        "Bound to a network address: the probes, the transfer tools and the external tools are off"
            .into(),
    );
    m.insert(
        "cmd.serve.network_target_required".into(),
        "A target is required".into(),
    );
    m.insert(
        "cmd.serve.network_bad_target".into(),
        "Invalid target: {}".into(),
    );
    m.insert(
        "cmd.serve.network_path_required".into(),
        "A destination path is required".into(),
    );
    m.insert(
        "cmd.serve.network_path_is_dir".into(),
        "{} is a folder: name a file".into(),
    );
    m.insert(
        "cmd.serve.network_file_required".into(),
        "Choose a file to upload".into(),
    );
    m.insert(
        "cmd.serve.network_file_missing".into(),
        "No such file: {}".into(),
    );
    m.insert(
        "cmd.serve.network_write_failed".into(),
        "Could not write {}: {}".into(),
    );
    m.insert(
        "cmd.serve.network_transfer_failed".into(),
        "Transfer failed: {}".into(),
    );
    m.insert(
        "cmd.serve.network_transfer_status".into(),
        "The server answered {} for {}".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_server".into(),
        "An SMTP server is required".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_user".into(),
        "A user name (the From address) is required".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_to".into(),
        "At least one recipient is required".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_subject".into(),
        "A subject is required".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_failed".into(),
        "Send failed: {}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_unknown".into(),
        "Unknown tool: {}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_args".into(),
        "Too many arguments (max {} bytes)".into(),
    );
    m.insert(
        "cmd.serve.network_tool_target".into(),
        "Give the tool a target or some arguments".into(),
    );
    m.insert(
        "cmd.serve.network_tool_missing".into(),
        "{} is not installed on this machine".into(),
    );
    m.insert(
        "cmd.serve.network_tool_failed".into(),
        "Could not run {}: {}".into(),
    );

    m.insert(
        "cmd.serve.tutorial_help_full".into(),
        "  --full                Run the step commands in the browser lab (loopback only)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_example_full".into(),
        "  serve tutorial --full  Practise the steps right in the page".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_on".into(),
        "Lab mode on: the page runs the step commands in the tutorial workspace".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_loopback".into(),
        "--full runs commands on this machine, so --bind must be loopback (127.0.0.1, localhost or ::1)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_off".into(),
        "The browser lab is off: restart the service with `serve tutorial --full`".into(),
    );
    m.insert(
        "cmd.serve.tutorial_unknown_lesson".into(),
        "Unknown lesson: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_line_required".into(),
        "Type a command first".into(),
    );
    m.insert(
        "cmd.serve.tutorial_line_too_long".into(),
        "That line is too long (max {} characters)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_no_lesson".into(),
        "Open a lesson in the lab first".into(),
    );
    m.insert(
        "cmd.serve.tutorial_lesson_done".into(),
        "This lesson is already complete".into(),
    );
    m.insert(
        "cmd.serve.tutorial_blocked".into(),
        "`{}` is not available in the tutorial lab".into(),
    );
    m.insert(
        "cmd.serve.tutorial_terminal_only".into(),
        "`{}` needs a terminal: run it in ntc itself".into(),
    );
    m.insert(
        "cmd.serve.tutorial_timeout".into(),
        "Timed out after {}s".into(),
    );
    m.insert("cmd.serve.tutorial_no_output".into(), "(no output)".into());
    m.insert(
        "cmd.serve.tutorial_reset_failed".into(),
        "Could not reset the lesson fixtures: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_no_dir".into(),
        "No such folder: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_outside".into(),
        "The lab stays inside the tutorial workspace".into(),
    );
    m.insert(
        "cmd.serve.tutorial_skipped".into(),
        "Skipped a step.".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_failed".into(),
        "Could not start the lab shell: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_gone".into(),
        "The lab shell is gone: restart the lesson".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_gone_err".into(),
        "The lab shell stopped reading: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_confused".into(),
        "The lab shell lost its lesson: restart the lesson".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_kept".into(),
        "`{}` would end the lab shell; open another lesson instead".into(),
    );
}

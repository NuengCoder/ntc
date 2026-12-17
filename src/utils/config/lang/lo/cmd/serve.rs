use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("cmd.serve.db_title".into(), "ຖານຂໍ້ມູນ:".into());

    m.insert(
        "cmd.serve.example_default".into(),
        "  serve files            HTTP ຢູ່ port ເລີ່ມຕົ້ນຂອງ files".into(),
    );

    m.insert(
        "cmd.serve.example_port".into(),
        "  serve files 3000       HTTP ຢູ່ port 3000".into(),
    );

    m.insert(
        "cmd.serve.example_spa".into(),
        "  serve files --spa      SPA fallback ສຳລັບ React Router".into(),
    );

    m.insert(
        "cmd.serve.example_tunnel".into(),
        "  serve files --tunnel   HTTP + cloudflared tunnel".into(),
    );

    m.insert("cmd.serve.examples_title".into(), "ຕົວຢ່າງ:".into());

    m.insert("cmd.serve.files_stored_title".into(), "ເກັບໄຟລ໌ໄວ້ທີ່:".into());

    m.insert(
        "cmd.serve.help_bind".into(),
        "  --bind, -b <addr>     ຜູກ bind address (ເລີ່ມຕົ້ນ: 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.help_help".into(),
        "  --help, -h            ສະແດງ help ນີ້".into(),
    );

    m.insert(
        "cmd.serve.help_port".into(),
        "  --port, -p <port>     Port ທີ່ຟັງ (ເລີ່ມຕົ້ນ: ຕາມບໍລິການ, ເບິ່ງ `serve config`)".into(),
    );

    m.insert(
        "cmd.serve.help_spa".into(),
        "  --spa                 SPA mode (fallback ໄປ index.html)".into(),
    );

    m.insert("cmd.serve.help_title".into(), "HTTP File Server".into());

    m.insert(
        "cmd.serve.help_tunnel".into(),
        "  --tunnel, -t          ເປີດເຜີຍຜ່ານ cloudflared tunnel".into(),
    );

    m.insert(
        "cmd.serve.help_share".into(),
        "  --share [path]        ກວດເນັດ ແລ້ວສະແດງ LAN URL + QR ສຳລັບມືຖື".into(),
    );

    m.insert(
        "cmd.serve.help_qr".into(),
        "  --qr                  ບັງຄັບສະແດງ QR (ລວມ --share)".into(),
    );

    m.insert(
        "cmd.serve.help_no_qr".into(),
        "  --no-qr               ບໍ່ສະແດງ QR".into(),
    );

    m.insert(
        "cmd.serve.help_quiet".into(),
        "  --quiet, --no-log     ປິດບັນທຶກການຖ່າຍໂອນ/ຈັດການໄຟລ໌".into(),
    );

    m.insert(
        "cmd.serve.example_share".into(),
        "  serve files 8080 --share  ກວດເນັດ ແລ້ວພິມ LAN URL + QR".into(),
    );

    m.insert(
        "cmd.serve.share_checking".into(),
        "ກຳລັງກວດການເຊື່ອມຕໍ່ອິນເຕີເນັດ...".into(),
    );

    m.insert(
        "cmd.serve.share_online".into(),
        "ອິນເຕີເນັດປົກກະຕິ — ໂຫມດແຊຣ໌".into(),
    );

    m.insert(
        "cmd.serve.share_offline".into(),
        "ບໍ່ມີອິນເຕີເນັດ — ສະແດງສະເພາະ localhost".into(),
    );

    m.insert("cmd.serve.share_lan_title".into(), "LAN:".into());

    m.insert("cmd.serve.share_path_title".into(), "ແຊຣ໌:".into());

    m.insert(
        "cmd.serve.share_no_lan".into(),
        "ບໍ່ພົບທີ່ຢູ່ LAN — ສະແດງສະເພາະ localhost".into(),
    );

    m.insert(
        "cmd.serve.share_bound_loopback".into(),
        "bind ຢູ່ loopback: ອຸປະກອນ LAN ເຂົ້າບໍ່ເຖິງ (ໃຊ້ຄ່າເລີ່ມຕົ້ນ 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.share_not_private".into(),
        "ທີ່ຢູ່ {} ບໍ່ແມ່ນຊ່ວງ LAN ສ່ວນຕົວ".into(),
    );

    m.insert(
        "cmd.serve.share_not_private_hint".into(),
        "ການແຊຣ໌ມືຖືຕ້ອງໃຊ້ 10.x.x.x, 172.16-31.x.x ຫຼື 192.168.x.x".into(),
    );

    m.insert(
        "cmd.serve.share_qr_fail".into(),
        "render QR ລົ້ມເຫຼວ: {}".into(),
    );

    m.insert(
        "cmd.serve.help_usage".into(),
        "serve files [port] [options]".into(),
    );

    m.insert(
        "cmd.serve.help_web_dir".into(),
        "  --web-dir, -w <dir>   ສົ່ງ frontend directory ທີ່ກຳນົດເອງ".into(),
    );

    m.insert(
        "cmd.serve.help_auth".into(),
        "  --auth <user:pass>     ຕ້ອງເຂົ້າສູ່ລະບົບສຳລັບ /api/* (ເຊັ່ນ --auth admin:secret)".into(),
    );

    m.insert(
        "cmd.serve.example_auth".into(),
        "  serve files 8080 --auth admin:secret   HTTP ຢູ່ 8080, API ຕ້ອງເຂົ້າສູ່ລະບົບ".into(),
    );

    m.insert(
        "cmd.serve.invalid_auth".into(),
        "--auth ບໍ່ຖືກຕ້ອງ (ໃຊ້ --auth <user:pass>)".into(),
    );

    m.insert("cmd.serve.missing_auth".into(), "ຂາດຄ່າຂອງ --auth".into());

    m.insert(
        "cmd.serve.auth_on".into(),
        "ເປີດການຢືນຢັນຕົວຕົນ API ສຳລັບຜູ້ໃຊ້ '{}' ແລ້ວ".into(),
    );

    m.insert(
        "cmd.serve.help_lock".into(),
        "  --lock                ອ່ານຢ່າງດຽວ: ດາວໂຫລດ/ເບິ່ງໄດ້ ຫ້າມອັບໂຫລດ/ແກ້ໄຂ/ສ້າງ/ລຶບ".into(),
    );

    m.insert(
        "cmd.serve.lock_on".into(),
        "ໂຫມດອ່ານຢ່າງດຽວ (--lock): ບລັອກອັບໂຫລດ ແກ້ໄຂ ສ້າງ ແລະ ລຶບແລ້ວ".into(),
    );
    m.insert(
        "cmd.serve.url_web".into(),
        "ໜ້າເວັບ:     {}  (ເບິ່ງ + ລາກໄຟລ໌ອັບໂຫຼດ)".into(),
    );

    m.insert(
        "cmd.serve.url_upload".into(),
        "ອັບໂຫຼດ:     {}  (POST multipart, ຊ່ອງ 'file')".into(),
    );

    m.insert(
        "cmd.serve.url_download".into(),
        "ດາວໂຫຼດ:     {}  (ຕໍ່ດ້ວຍເສັ້ນທາງໄຟລ໌)".into(),
    );

    m.insert(
        "cmd.serve.url_info".into(),
        "ຂໍ້ມູນ:      {}  (ນີ້ຄືຫຍັງ + ຕົວຢ່າງ curl/wget/ntc)".into(),
    );

    m.insert("cmd.serve.invalid_port".into(), "port ບໍ່ຖືກຕ້ອງ".into());

    m.insert("cmd.serve.missing_bind".into(), "ຂາດ bind".into());

    m.insert("cmd.serve.missing_dir".into(), "ຂາດ dir".into());

    m.insert("cmd.serve.missing_port".into(), "ຂາດ port".into());

    m.insert("cmd.serve.options_title".into(), "ຕົວເລືອກ:".into());

    m.insert("cmd.serve.stopped".into(), "ຢຸດ server ແລ້ວ.".into());

    m.insert("cmd.serve.unknown_option".into(), "ບໍ່ຮູ້ຈັກ: {}".into());

    m.insert("cmd.serve.usage_title".into(), "ວິທີໃຊ້:".into());

    m.insert(
        "cmd.serve.cloudflared_starting".into(),
        "ກຳລັງເລີ່ມ tunnel ຂອງ cloudflared (PID {})".into(),
    );

    m.insert(
        "cmd.serve.cloudflared_missing".into(),
        "ບໍ່ພົບ cloudflared: {}. ຕິດຕັ້ງ: {}".into(),
    );

    m.insert(
        "cmd.serve.chess_soon".into(),
        "`serve chess` ກຳລັງມາ (ຫຼິ້ນອອນລາຍຫຼາຍຄົນ)".into(),
    );

    m.insert(
        "cmd.serve.services_title".into(),
        "Serve — ເລືອກບໍລິການ".into(),
    );

    m.insert(
        "cmd.serve.services_usage".into(),
        "serve <ບໍລິການ> [ຕົວເລືອກ] (`serve` ເປົ່າບໍ່ຣັນຫຍັງ)".into(),
    );

    m.insert(
        "cmd.serve.services_help_usage".into(),
        "serve <ບໍລິການ> help  ສະແດງ flag ແລະ ຕົວຢ່າງທັງໝົດຂອງບໍລິການນັ້ນ".into(),
    );

    m.insert("cmd.serve.services_header".into(), "ບໍລິການ:".into());

    m.insert(
        "cmd.serve.services_row_files".into(),
        "  files         ເວັບ file-drive (ອັບໂຫຼດ/ດາວໂຫຼດໃນບຣາວເຊີ)".into(),
    );

    m.insert(
        "cmd.serve.services_row_http".into(),
        "  http-server   ເຊີເວີໄຟລ໌ສະຖິດຂອງໄດເຣັກທໍຣີປັດຈຸບັນ".into(),
    );

    m.insert(
        "cmd.serve.services_row_chess".into(),
        "  chess         ໝากรุก 2 ຄົນ hotseat ໃນບຣາວເຊີ".into(),
    );

    m.insert(
        "cmd.serve.services_row_git".into(),
        "  git           Git GUI: status, diff, stage, commit, branch, tag, stash, push/pull"
            .into(),
    );

    m.insert(
        "cmd.serve.services_row_arc".into(),
        "  arc           Archive GUI: ສ້າງ, ເບິ່ງ/ແຕກໄຟລ໌ບີບອັດ".into(),
    );

    m.insert(
        "cmd.serve.services_row_theme".into(),
        "  theme         Theme GUI: ແກ້ໄຂ, ເບິ່ງຕົວຢ່າງ, ບັນທຶກ ແລະ ນຳໃຊ້ທີມ".into(),
    );

    m.insert(
        "cmd.serve.services_row_config".into(),
        "  config        ເບິ່ງ/ຕັ້ງຄ່າເລີ່ມຕົ້ນລາຍບໍລິການ (ພອດ, bind)".into(),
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
        "ເຊີເວີໄຟລ໌ສະຖິດ HTTP (ໄດເຣັກທໍຣີປັດຈຸບັນ)".into(),
    );

    m.insert(
        "cmd.serve.http_usage".into(),
        "serve http-server [dir] [--port 8000] [options]".into(),
    );

    m.insert(
        "cmd.serve.example_http_default".into(),
        "  serve http-server            ສົ່ງ CWD ຢູ່ພອດເລີ່ມຕົ້ນຂອງ http-server".into(),
    );

    m.insert(
        "cmd.serve.example_http_dir".into(),
        "  serve http-server ./dist --port 8001   ສົ່ງ ./dist ຢູ່ພອດ 8001".into(),
    );

    m.insert(
        "cmd.serve.example_http_auth".into(),
        "  serve http-server --auth admin:secret  ຕ້ອງເຂົ້າສູ່ລະບົບ".into(),
    );

    m.insert(
        "cmd.serve.help_auth_http".into(),
        "  --auth <user:pass>     ທຸກເສັ້ນທາງຕ້ອງເຂົ້າສູ່ລະບົບ (ເຊັ່ນ --auth admin:secret)".into(),
    );

    m.insert("cmd.serve.http_serving".into(), "ກຳລັງສົ່ງ".into());

    m.insert("cmd.serve.http_no_dir".into(), "ບໍ່ພົບໄດເຣັກທໍຣີ '{}'".into());

    m.insert(
        "cmd.serve.current_defaults".into(),
        "ຄ່າເລີ່ມຕົ້ນທີ່ຕັ້ງໄວ້ (serve config): ພອດ {} bind {}".into(),
    );

    m.insert(
        "cmd.serve.chess_no_auth".into(),
        "`serve chess` ບໍ່ຮັບ --auth (hotseat ບໍ່ຕ້ອງເຂົ້າສູ່ລະບົບ)".into(),
    );

    m.insert("cmd.serve.chess_serving".into(), "ເຊີເວີໝากรຸກຢູ່".into());

    m.insert(
        "cmd.serve.chess_title".into(),
        "ໝากรุก (2 ຄົນ hotseat)".into(),
    );

    m.insert(
        "cmd.serve.chess_usage".into(),
        "serve chess [--port 8000] [options]".into(),
    );

    m.insert(
        "cmd.serve.example_chess_default".into(),
        "  serve chess              ໝากรຸກຢູ່ພອດເລີ່ມຕົ້ນຂອງ chess".into(),
    );

    m.insert(
        "cmd.serve.example_chess_port".into(),
        "  serve chess --port 9000  ໝากรຸກຢູ່ພອດ 9000".into(),
    );
    m.insert(
        "cmd.serve.help_online".into(),
        "  --online              ເປີດ lobby ແລະ ຫ້ອງອອນລາຍ (ແຂກ, ຈັບຄູ່ໄວ, ຫ້ອງ coach)".into(),
    );

    m.insert(
        "cmd.serve.example_chess_online".into(),
        "  serve chess --online -b 0.0.0.0 --share  ໝາກຮຸກອອນລາຍຜ່ານ LAN ພ້ອມ QR".into(),
    );

    m.insert(
        "cmd.serve.git_serving".into(),
        "ເຊີບເວີ Git ເຮັດວຽກຢູ່ {} ({})".into(),
    );

    m.insert("cmd.serve.git_title".into(), "Git (ອິນເຕີເຟສບຣາວເຊີ)".into());

    m.insert(
        "cmd.serve.git_usage".into(),
        "serve git [ໄດເຣກະທໍລີ] [--port 8000] [--bind ທີ່ຢູ່]".into(),
    );

    m.insert(
        "cmd.serve.git_help_port".into(),
        "  --port, -p <ພອດ>     ພອດທີ່ຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.git_help_bind".into(),
        "  --bind, -b <ທີ່ຢູ່>  ທີ່ຢູ່ທີ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.git_example".into(),
        "  serve git --port 9000  ໃຫ້ບໍລິການໂຄງການປັດຈຸບັນທີ່ພອດ 9000".into(),
    );

    m.insert("cmd.serve.git_no_repo".into(), "ບໍ່ແມ່ນໂຄງການ Git: {}".into());

    m.insert("cmd.serve.git_no_git".into(), "ບໍ່ພົບ git ຫຼືບໍ່ຢູ່ໃນ PATH".into());

    m.insert(
        "cmd.serve.git_local_warning".into(),
        "ຜູກກັບ loopback: ອຸປະກອນໃນ LAN ເຂົ້າເຖິງບໍ່ໄດ້ (ໃຊ້ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.arc_serving".into(),
        "ເຊີບເວີໄຟລ໌ບີບອັດເຮັດວຽກຢູ່ {} ({})".into(),
    );

    m.insert(
        "cmd.serve.arc_title".into(),
        "ໄຟລ໌ບີບອັດ (ອິນເຕີເຟສບຣາວເຊີ)".into(),
    );

    m.insert(
        "cmd.serve.arc_usage".into(),
        "serve arc [ໄດເຣກະທໍລີ] [--port 8000] [--bind ທີ່ຢູ່]".into(),
    );

    m.insert(
        "cmd.serve.arc_help_port".into(),
        "  --port, -p <ພອດ>     ພອດທີ່ຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.arc_help_bind".into(),
        "  --bind, -b <ທີ່ຢູ່>  ທີ່ຢູ່ທີ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.arc_example".into(),
        "  serve arc --port 9000  ໃຫ້ບໍລິການໄດເຣກະທໍລີປັດຈຸບັນທີ່ພອດ 9000".into(),
    );

    m.insert("cmd.serve.arc_no_dir".into(), "ບໍ່ພົບໄດເຣກະທໍລີ '{}'".into());

    m.insert(
        "cmd.serve.arc_local_warning".into(),
        "ຜູກກັບ loopback: ອຸປະກອນໃນ LAN ເຂົ້າເຖິງບໍ່ໄດ້ (ໃຊ້ --bind 0.0.0.0)".into(),
    );

    m.insert("cmd.serve.theme_title".into(), "ທີມ (ອິນເຕີເຟສເບົາເຊີ)".into());

    m.insert(
        "cmd.serve.theme_usage".into(),
        "serve theme [--port 8000] [--bind ທີ່ຢູ່]".into(),
    );

    m.insert(
        "cmd.serve.theme_help_port".into(),
        "  --port, -p <ພອດ>     ພອດທີ່ຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.theme_help_bind".into(),
        "  --bind, -b <ທີ່ຢູ່>  ທີ່ຢູ່ທີ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.theme_example".into(),
        "  serve theme --port 9000  ແກ້ໄຂທີມທີ່ພອດ 9000".into(),
    );

    m.insert("cmd.serve.theme_serving".into(), "ເຊີບເວີທີມຢູ່ {} ({})".into());

    m.insert(
        "cmd.serve.theme_local_warning".into(),
        "ຜູກກັບ loopback: ອຸປະກອນໃນ LAN ເຂົ້າເຖິງບໍ່ໄດ້ (ໃຊ້ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.services_row_ndb".into(),
        "  ndb           ເບິ່ງ SQLite: ເລືອກຖານຂໍ້ມູນໃນໂຟນເດີ, ເບິ່ງໂຄງສ້າງ, ເລືອກ --write".into(),
    );

    m.insert("cmd.serve.ndb_title".into(), "ເບິ່ງຖານຂໍ້ມູນ".into());

    m.insert(
        "cmd.serve.ndb_usage".into(),
        "serve ndb [--port 8000] [--bind ທີ່ຢູ່] [--auth user:pass] [--write]".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_port".into(),
        "  --port, -p <ພອດ>     ພອດທີ່ຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_bind".into(),
        "  --bind, -b <ທີ່ຢູ່>  ທີ່ຢູ່ທີ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_write".into(),
        "  --write               ອະນຸຍາດ INSERT/UPDATE/DELETE/REPLACE; ຈະສ້າງສຳເນົາ <ຊື່>.bak.<ເວລາ> ກ່ອນການຂຽນຄັ້ງທຳອິດ".into(),
    );

    m.insert(
        "cmd.serve.ndb_serving".into(),
        "ໃຫ້ບໍລິການຖານຂໍ້ມູນໃນ {} ທີ່ {}".into(),
    );

    m.insert(
        "cmd.serve.ndb_write_on".into(),
        "ເປີດການຂຽນແລ້ວ: ທີລະຫນຶ່ງຄຳສັ່ງ INSERT, UPDATE, DELETE ຫຼື REPLACE; ສຳເນົາ <ຊື່>.bak.<ເວລາ> ຈະຢູ່ຂ້າງຖານຂໍ້ມູນກ່ອນການຂຽນຄັ້ງທຳອິດ".into(),
    );

    m.insert(
        "cmd.serve.ndb_readonly".into(),
        "ອ່ານຢ່າງດຽວ: ອະນຸຍາດ SELECT, PRAGMA, EXPLAIN, WITH, VALUES ແລະ TABLE; ໃຊ້ --write ເພື່ອເປີດການຂຽນລະດັບແຖວ".into(),
    );

    m.insert(
        "cmd.serve.ndb_local_warning".into(),
        "Loopback ເທົ່ານັ້ນ: ອຸປະກອນໃນ LAN ເຂົ້າເຖິງບໍ່ໄດ້ (ໃຊ້ --bind 0.0.0.0 ພ້ອມ --auth ເພື່ອແບ່ງປັນ).".into(),
    );

    m.insert(
        "cmd.serve.ndb_no_db".into(),
        "ບໍ່ພົບຖານຂໍ້ມູນ SQLite ທີ່ອ່ານໄດ້ໃນ {} - ຄັດລອກໄຟລ໌ .db, .sqlite ຫຼື .sqlite3 ໄປໄວ້ທີ່ນັ້ນ".into(),
    );

    m.insert(
        "cmd.serve.ndb_flags_only".into(),
        "'{}' ບໍ່ແມ່ນຕົວເລືອກ: `serve ndb` ຮັບແຕ່ແຟລັກ - ເລືອກຖານຂໍ້ມູນໃນຫນ້າເວັບ".into(),
    );

    m.insert(
        "cmd.serve.ndb_requires_auth".into(),
        "ປະຕິເສດການເປີດຖານຂໍ້ມູນຢູ່ {} ໂດຍບໍ່ມີ --auth <user:pass>".into(),
    );

    m.insert(
        "cmd.serve.ndb_example".into(),
        "  serve ndb --port 9000  ສະແດງຖານຂໍ້ມູນໃນໂຟນເດີນີ້ທີ່ພອດ 9000".into(),
    );

    m.insert(
        "cmd.serve.services_row_fake".into(),
        "  fake          UI ຂໍ້ມູນຈຳລອງ: ເລືອກຊະນິດ ຫຼື ກຸ່ມ ແລ້ວເບິ່ງຕົວຢ່າງແຖວ".into(),
    );

    m.insert(
        "cmd.serve.services_row_config".into(),
        "  config        UI ການຕັ້ງຄ່າ: ແກ້ທຸກຄ່າ ແລະ ຄ່າເລີ່ມຕົ້ນຂອງ serve ໃນເບົາເຊີ".into(),
    );

    m.insert(
        "cmd.serve.services_example_fake".into(),
        "  serve fake --port 9000".into(),
    );

    m.insert(
        "cmd.serve.fake_title".into(),
        "ຂໍ້ມູນຈຳລອງ (ອິນເຕີເຟສເບົາເຊີ)".into(),
    );

    m.insert(
        "cmd.serve.fake_usage".into(),
        "serve fake [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.fake_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.fake_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.fake_example".into(),
        "  serve fake --port 9000  ເປີດ UI ຂໍ້ມູນຈຳລອງທີ່ພອດ 9000".into(),
    );

    m.insert("cmd.serve.fake_serving".into(), "ເຊີບເວີຂໍ້ມູນຈຳລອງຢູ່ {}".into());

    m.insert(
        "cmd.serve.fake_local_warning".into(),
        "ຜູກກັບ loopback: ອຸປະກອນໃນ LAN ເຂົ້າເຖິງບໍ່ໄດ້ (ໃຊ້ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.config_title".into(),
        "ການຕັ້ງຄ່າ NTC (ອິນເຕີເຟສເບົາເຊີ)".into(),
    );

    m.insert(
        "cmd.serve.config_usage".into(),
        "serve config [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.config_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.config_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.config_example".into(),
        "  serve config --port 9000  ເປີດ UI ການຕັ້ງຄ່າທີ່ພອດ 9000".into(),
    );

    m.insert("cmd.serve.config_serving".into(), "ເຊີບເວີການຕັ້ງຄ່າຢູ່ {}".into());

    m.insert(
        "cmd.serve.config_local_warning".into(),
        "ຜູກກັບ loopback: ອຸປະກອນໃນ LAN ເຂົ້າເຖິງບໍ່ໄດ້ (ໃຊ້ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.services_row_backup".into(),
        "  backup        UI ສຳຮອງຂໍ້ມູນ: ສ້າງ, diff, ກູ້ຄືນ, ຍ້ອນກັບ, ລຶບໂຟນເດີນີ້".into(),
    );

    m.insert(
        "cmd.serve.services_example_backup".into(),
        "  serve backup --port 9000".into(),
    );

    m.insert(
        "cmd.serve.backup_title".into(),
        "ສຳຮອງຂໍ້ມູນ (ອິນເຕີເຟສເບົາເຊີ)".into(),
    );

    m.insert(
        "cmd.serve.backup_usage".into(),
        "serve backup [path] [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.backup_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.backup_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.backup_example".into(),
        "  serve backup --port 9000  ຈັດການສຳຮອງຂໍ້ມູນຂອງໂຟນເດີນີ້ທີ່ພອດ 9000".into(),
    );

    m.insert(
        "cmd.serve.backup_serving".into(),
        "ເຊີບເວີສຳຮອງຂໍ້ມູນຢູ່ {} ({})".into(),
    );

    m.insert(
        "cmd.serve.backup_local_warning".into(),
        "ຜູກກັບ loopback: ອຸປະກອນໃນ LAN ເຂົ້າເຖິງບໍ່ໄດ້ (ໃຊ້ --bind 0.0.0.0)".into(),
    );

    m.insert("cmd.serve.backup_no_dir".into(), "ບໍ່ພົບໂຟນເດີ: {}".into());

    m.insert(
        "cmd.serve.services_row_mdview".into(),
        "  mdview        ໂປຣແກຣມແກ້ໄຂ Markdown ພ້ອມຕົວຢ່າງສົດ (ຂຽນໄຟລ໌ .md)".into(),
    );

    m.insert(
        "cmd.serve.mdview_title".into(),
        "ໂປຣແກຣມແກ້ໄຂ Markdown (ອິນເຕີເຟສເບົາເຊີ)".into(),
    );

    m.insert(
        "cmd.serve.mdview_usage".into(),
        "serve mdview [ໂຟນເດີ] [--port 8000] [--bind ທີ່ຢູ່]".into(),
    );

    m.insert(
        "cmd.serve.mdview_help_port".into(),
        "  --port, -p <ພອດ>     ພອດທີ່ຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.mdview_help_bind".into(),
        "  --bind, -b <ທີ່ຢູ່>     ທີ່ຢູ່ທີ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );

    m.insert(
        "cmd.serve.mdview_example".into(),
        "  serve mdview docs --port 9000  ແກ້ໄຂ markdown ໃນ docs/ ຢູ່ພອດ 9000".into(),
    );

    m.insert(
        "cmd.serve.mdview_serving".into(),
        "ໂປຣແກຣມແກ້ໄຂ Markdown ສຳລັບ {} ຢູ່ {}".into(),
    );

    m.insert("cmd.serve.mdview_no_dir".into(), "ບໍ່ແມ່ນໂຟນເດີ: {}".into());

    m.insert(
        "cmd.serve.mdview_local_warning".into(),
        "ຜູກກັບ loopback: ມີພຽງເຄື່ອງນີ້ທີ່ແກ້ໄຂໄຟລ໌ໄດ້ (ໃຊ້ --bind 0.0.0.0 ເພື່ອແບ່ງປັນ)".into(),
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
        "  --all                 ກວດຮາດແວ GPU ແລະ Wi-Fi ນຳ".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_allow_edit".into(),
        "  --allow-edit, -e      ເປີດໃຊ້ຕົວແກ້ໄຂ PATH ແລະ ລາຍການເລີ່ມຕົ້ນ".into(),
    );
    m.insert(
        "cmd.serve.mycom_edit_disabled".into(),
        "ປິດການແກ້ໄຂ: ເປີດແດັດບອດໃໝ່ດ້ວຍ --allow-edit".into(),
    );
    m.insert(
        "cmd.serve.mycom_edit_needs_admin".into(),
        "ການແກ້ໄຂ PATH ຕ້ອງການສິດຜູ້ດູແລລະບົບ (administrator ຫຼື root)".into(),
    );
    m.insert(
        "cmd.serve.mycom_bad_level".into(),
        "ລະດັບ PATH ທີ່ບໍ່ຮູ້ຈັກ: {}".into(),
    );
    m.insert(
        "cmd.serve.mycom_unknown_action".into(),
        "ການກະທຳທີ່ບໍ່ຮູ້ຈັກ: {}".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_entry_required".into(),
        "ຕ້ອງມີໂຟນເດີ".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_entry_invalid".into(),
        "ໂຟນເດີຍາວເກີນໄປ ຫຼື ມີຕົວຂຶ້ນແຖວໃໝ່".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_index_required".into(),
        "ຕ້ອງມີຕຳແໜ່ງຂອງ path".into(),
    );
    m.insert(
        "cmd.serve.mycom_startup_name_required".into(),
        "ຕ້ອງມີຊື່ລາຍການເລີ່ມຕົ້ນ (ສູງສຸດ 128 ຕົວອັກສອນ)".into(),
    );
    m.insert(
        "cmd.serve.mycom_startup_command_invalid".into(),
        "ຄຳສັ່ງເລີ່ມຕົ້ນຍາວເກີນໄປ ຫຼື ມີຕົວຂຶ້ນແຖວໃໝ່".into(),
    );

    m.insert(
        "cmd.serve.services_row_calmath".into(),
        "  calmath       Calculator: math, encode, decode and convert".into(),
    );
    m.insert("cmd.serve.calmath_title".into(), "ເຄື່ອງຄິດໄລ່ (ໜ້າເວັບ)".into());
    m.insert(
        "cmd.serve.calmath_usage".into(),
        "serve calmath [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.calmath_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຈະຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.calmath_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ທີ່ຈະຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.calmath_example".into(),
        "  serve calmath --port 9000  ເປີດເຄື່ອງຄິດໄລ່ຢູ່ພອດ 9000".into(),
    );
    m.insert("cmd.serve.calmath_serving".into(), "ເຄື່ອງຄິດໄລ່ຢູ່ທີ່ {}".into());
    m.insert(
        "cmd.serve.calmath_empty_expression".into(),
        "ຕ້ອງມີສຳນວນ".into(),
    );
    m.insert(
        "cmd.serve.calmath_expression_too_long".into(),
        "ສຳນວນຍາວເກີນໄປ (ສູງສຸດ {} ຕົວອັກສອນ)".into(),
    );
    m.insert(
        "cmd.serve.calmath_unknown_mode".into(),
        "ຮູບແບບທີ່ບໍ່ຮູ້ຈັກ: {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_igcare".into(),
        "  igcare        ລາຍການ ignore/care: ບ່ອນເກັບສ່ວນກາງ ແລະ ໃນໂປຣເຈັກ ແກ້ໄຂໄດ້ໃນເບົາຣ໌ເຊີ".into(),
    );
    m.insert(
        "cmd.serve.igcare_title".into(),
        "ລາຍການ ignore/care (ໜ້າເວັບ)".into(),
    );
    m.insert(
        "cmd.serve.igcare_usage".into(),
        "serve igcare [--port 8000] [--bind addr] [--allow-edit]".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຈະຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ທີ່ຈະຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_allow_edit".into(),
        "  --allow-edit, -e      ອະນຸຍາດໃຫ້ເພີ່ມ ແລະ ລຶບລາຍການ (loopback ເທົ່ານັ້ນ)".into(),
    );
    m.insert(
        "cmd.serve.igcare_example".into(),
        "  serve igcare --allow-edit  ເປີດແດັສບອດພ້ອມຕົວແກ້ໄຂລາຍການ".into(),
    );
    m.insert(
        "cmd.serve.igcare_serving".into(),
        "ແດັສບອດ ignore/care ຢູ່ທີ່ {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_loopback_warning".into(),
        "--allow-edit ຕ້ອງຜູກກັບ loopback: ທີ່ຢູ່ນີ້ຈະແກ້ໄຂລາຍການບໍ່ໄດ້".into(),
    );
    m.insert(
        "cmd.serve.igcare_edit_disabled".into(),
        "ປິດການແກ້ໄຂຢູ່: ເປີດແດັສບອດໃໝ່ດ້ວຍ --allow-edit ເທິງ loopback".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_store".into(),
        "ບ່ອນເກັບທີ່ບໍ່ຮູ້ຈັກ: {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_list".into(),
        "ລາຍການທີ່ບໍ່ຮູ້ຈັກ: {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_action".into(),
        "ຄຳສັ່ງທີ່ບໍ່ຮູ້ຈັກ: {}".into(),
    );
    m.insert("cmd.serve.igcare_value_required".into(), "ຕ້ອງໃສ່ຄ່າ".into());
    m.insert(
        "cmd.serve.igcare_value_invalid".into(),
        "ຄ່າຍາວເກີນໄປ (ສູງສຸດ {} ຕົວອັກສອນ) ຫຼື ມີການຂຶ້ນແຖວໃໝ່".into(),
    );
    m.insert(
        "cmd.serve.igcare_no_local_config".into(),
        "ໂຟນເດີນີ້ບໍ່ມີ ntconfig.toml: ຮັນ `local init` ເພື່ອສ້າງບ່ອນເກັບໃນໂປຣເຈັກ".into(),
    );
    m.insert("cmd.serve.igcare_import_empty".into(), "ໄຟລ໌ຫວ່າງເປົ່າ".into());
    m.insert(
        "cmd.serve.igcare_import_too_large".into(),
        "ໄຟລ໌ໃຫຍ່ເກີນໄປ (ສູງສຸດ {} KiB)".into(),
    );
    m.insert(
        "cmd.serve.igcare_import_failed".into(),
        "ອ່ານໄຟລ໌ .ntc.igcare ບໍ່ໄດ້: {}".into(),
    );
    m.insert(
        "cmd.serve.services_row_deadlock".into(),
        "  deadlock      ຕູ້ລະຫັດຜ່ານແບບເຂົ້າລະຫັດ ປົດລັອກດ້ວຍລະຫັດຫຼັກ".into(),
    );
    m.insert("cmd.serve.deadlock_title".into(), "ຕູ້ລະຫັດຜ່ານ (ໜ້າເວັບ)".into());
    m.insert(
        "cmd.serve.deadlock_usage".into(),
        "serve deadlock [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.deadlock_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຈະຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.deadlock_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ທີ່ຈະຜູກ; loopback ເທົ່ານັ້ນ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.deadlock_example".into(),
        "  serve deadlock  ເປີດຕູ້ລະຫັດຜ່ານແລ້ວປົດລັອກດ້ວຍລະຫັດຫຼັກ".into(),
    );
    m.insert("cmd.serve.deadlock_serving".into(), "ຕູ້ລະຫັດຜ່ານຢູ່ທີ່ {}".into());
    m.insert(
        "cmd.serve.deadlock_loopback_only".into(),
        "--bind ຕ້ອງເປັນທີ່ຢູ່ loopback (127.0.0.1, localhost ຫຼື ::1): API ຂອງຕູ້ມີຄວາມລັບ".into(),
    );
    m.insert(
        "cmd.serve.deadlock_master_required".into(),
        "ຕ້ອງໃສ່ລະຫັດຫຼັກ".into(),
    );
    m.insert("cmd.serve.deadlock_wrong_master".into(), "ລະຫັດຫຼັກບໍ່ຖືກ".into());
    m.insert(
        "cmd.serve.deadlock_no_vault".into(),
        "ຍັງບໍ່ມີຕູ້: ຮັນ `deadlock` ໃນເທີມິນັນເທື່ອໜຶ່ງເພື່ອສ້າງ".into(),
    );
    m.insert(
        "cmd.serve.deadlock_vault_error".into(),
        "ອ່ານຕູ້ບໍ່ໄດ້: {}".into(),
    );
    m.insert(
        "cmd.serve.deadlock_name_required".into(),
        "ຕ້ອງໃສ່ຊື່ pass-env".into(),
    );
    m.insert(
        "cmd.serve.deadlock_name_invalid".into(),
        "ຊື່ໃຊ້ໄດ້ພຽງ ຕົວອັກສອນ, ຕົວເລກ, `_`, `-` ແລະ `.` (ສູງສຸດ 64 ຕົວອັກສອນ)".into(),
    );
    m.insert(
        "cmd.serve.deadlock_password_required".into(),
        "ຕ້ອງໃສ່ລະຫັດຜ່ານ".into(),
    );
    m.insert(
        "cmd.serve.deadlock_password_invalid".into(),
        "ລະຫັດຜ່ານຍາວເກີນໄປ (ສູງສຸດ {} ຕົວອັກສອນ) ຫຼື ມີການຂຶ້ນແຖວໃໝ່".into(),
    );
    m.insert(
        "cmd.serve.deadlock_secret_missing".into(),
        "ບໍ່ມີຄວາມລັບຊື່ {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_tutorial".into(),
        "  tutorial      ບົດຮຽນແບບແນະນຳ: ອ່ານເປົ້າໝາຍ ຄຳແນະນຳ ແລະ ຄຳສັ່ງໄດ້ຢູ່ນີ້".into(),
    );
    m.insert("cmd.serve.tutorial_title".into(), "ບົດຮຽນ (ໜ້າເວັບ)".into());
    m.insert(
        "cmd.serve.tutorial_usage".into(),
        "serve tutorial [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.tutorial_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຈະຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.tutorial_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ທີ່ຈະຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.tutorial_example".into(),
        "  serve tutorial  ອ່ານບົດຮຽນຢູ່ນີ້ ແລ້ວລັນ `tutorial <lesson>` ເພື່ອຝຶກ".into(),
    );
    m.insert("cmd.serve.tutorial_serving".into(), "ບົດຮຽນຢູ່ທີ່ {}".into());
    m.insert(
        "cmd.serve.tutorial_workspace_error".into(),
        "ກະກຽມພື້ນທີ່ເຮັດວຽກຂອງບົດຮຽນບໍ່ສຳເລັດ: {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_network".into(),
        "  network       HTTP, DNS, ສະແກນພອດແລະເວັບ, ping/trace, ສົ່ງຕໍ່, ອີເມວ, ເຄື່ອງມືພາຍນອກ".into(),
    );
    m.insert(
        "cmd.serve.network_title".into(),
        "ແທ່ນທົດລອງເຄືອຂ່າຍ (ໜ້າເວັບ)".into(),
    );
    m.insert(
        "cmd.serve.network_usage".into(),
        "serve network [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.network_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຈະຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.network_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ທີ່ຈະຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.network_example".into(),
        "  serve network  ສ້າງຄຳຮ້ອງ, ສະແກນ, ກວດສອບ, ສົ່ງຕໍ່ ແລະ ສົ່ງອີເມວຈາກເບົາຣ໌ເຊີ".into(),
    );
    m.insert(
        "cmd.serve.network_serving".into(),
        "ແທ່ນທົດລອງເຄືອຂ່າຍຢູ່ທີ່ {}".into(),
    );
    m.insert(
        "cmd.serve.network_invalid_payload".into(),
        "ເນື້ອຫາຄຳຮ້ອງຕ້ອງເປັນ JSON".into(),
    );
    m.insert(
        "cmd.serve.network_bad_method".into(),
        "ບໍ່ຮອງຮັບເມທັດ: {}".into(),
    );
    m.insert("cmd.serve.network_url_required".into(), "ຕ້ອງລະບຸ URL".into());
    m.insert(
        "cmd.serve.network_url_too_long".into(),
        "URL ຍາວເກີນໄປ (ສູງສຸດ {} ໄບຕ໌)".into(),
    );
    m.insert(
        "cmd.serve.network_url_scheme".into(),
        "ຮອງຮັບສະເພາະ URL ແບບ http:// ແລະ https://".into(),
    );
    m.insert(
        "cmd.serve.network_body_too_large".into(),
        "ເນື້ອຫາຄຳຮ້ອງໃຫຍ່ເກີນໄປ (ສູງສຸດ {} ໄບຕ໌)".into(),
    );
    m.insert(
        "cmd.serve.network_headers_invalid".into(),
        "ເຮດເດີຕ້ອງເປັນຄູ່ຊື່/ຄ່າແບບທຳມະດາ (ບໍ່ເກີນ 100 ລາຍການ ລາຍການລະ 8 KB ແລະ ຫ້າມຂຶ້ນແຖວໃໝ່)".into(),
    );
    m.insert(
        "cmd.serve.network_token_required".into(),
        "ຕ້ອງລະບຸໂທເຄັນ Bearer".into(),
    );
    m.insert(
        "cmd.serve.network_user_required".into(),
        "ການຢືນຢັນຕົວຕົນແບບ Basic ຕ້ອງລະບຸຊື່ຜູ້ໃຊ້".into(),
    );
    m.insert(
        "cmd.serve.network_request_failed".into(),
        "ຄຳຮ້ອງລົ້ມເຫຼວ: {}".into(),
    );
    m.insert("cmd.serve.network_host_required".into(), "ຕ້ອງລະບຸໂຮສ".into());
    m.insert(
        "cmd.serve.network_bad_record".into(),
        "ບໍ່ຮອງຮັບຊະນິດເຣກອດ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_bad_ports".into(),
        "ຊ່ວງພອດບໍ່ຖືກຕ້ອງ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_too_many_ports".into(),
        "ພອດຫຼາຍເກີນໄປໃນການສະແກນຄັ້ງດຽວ (ສູງສຸດ {})".into(),
    );
    m.insert(
        "cmd.serve.network_resolve_failed".into(),
        "ແກ້ຊື່ໂຮສບໍ່ສຳເລັດ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_local_only".into(),
        "ເຄື່ອງມືນີ້ເຮັດວຽກໃນເຄື່ອງນີ້: ເລີ່ມບໍລິການດ້ວຍທີ່ຢູ່ loopback ກ່ອນ".into(),
    );
    m.insert(
        "cmd.serve.network_local_off".into(),
        "ຜູກກັບທີ່ຢູ່ເຄືອຂ່າຍ: ປິດການກວດສອບ, ເຄື່ອງມືສົ່ງຕໍ່ ແລະ ເຄື່ອງມືພາຍນອກ".into(),
    );
    m.insert(
        "cmd.serve.network_target_required".into(),
        "ຕ້ອງມີເປົ້າໝາຍ".into(),
    );
    m.insert(
        "cmd.serve.network_bad_target".into(),
        "ເປົ້າໝາຍບໍ່ຖືກຕ້ອງ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_path_required".into(),
        "ຕ້ອງມີເສັ້ນທາງປາຍທາງ".into(),
    );
    m.insert(
        "cmd.serve.network_path_is_dir".into(),
        "{} ເປັນໂຟນເດີ: ໃສ່ຊື່ໄຟລ໌".into(),
    );
    m.insert(
        "cmd.serve.network_file_required".into(),
        "ເລືອກໄຟລ໌ທີ່ຈະອັບໂຫຼດ".into(),
    );
    m.insert("cmd.serve.network_file_missing".into(), "ບໍ່ພົບໄຟລ໌: {}".into());
    m.insert(
        "cmd.serve.network_write_failed".into(),
        "ຂຽນ {} ບໍ່ໄດ້: {}".into(),
    );
    m.insert(
        "cmd.serve.network_transfer_failed".into(),
        "ການສົ່ງຕໍ່ລົ້ມເຫລວ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_transfer_status".into(),
        "ເຊີບເວີຕອບ {} ສຳລັບ {}".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_server".into(),
        "ຕ້ອງມີເຊີບເວີ SMTP".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_user".into(),
        "ຕ້ອງມີຊື່ຜູ້ໃຊ້ (ທີ່ຢູ່ຜູ້ສົ່ງ)".into(),
    );
    m.insert("cmd.serve.network_smtp_to".into(), "ຕ້ອງມີຜູ້ຮັບຢ່າງໜ້ອຍໜຶ່ງ".into());
    m.insert("cmd.serve.network_smtp_subject".into(), "ຕ້ອງມີຫົວຂໍ້".into());
    m.insert(
        "cmd.serve.network_smtp_failed".into(),
        "ສົ່ງບໍ່ສຳເລັດ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_unknown".into(),
        "ບໍ່ຮູ້ຈັກເຄື່ອງມື: {}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_args".into(),
        "ອາກິວເມັນຫຼາຍເກີນໄປ (ສູງສຸດ {} ໄບຕ໌)".into(),
    );
    m.insert(
        "cmd.serve.network_tool_target".into(),
        "ໃສ່ເປົ້າໝາຍ ຫຼື ອາກິວເມັນ".into(),
    );
    m.insert(
        "cmd.serve.network_tool_missing".into(),
        "ບໍ່ໄດ້ຕິດຕັ້ງ {} ໃນເຄື່ອງນີ້".into(),
    );
    m.insert(
        "cmd.serve.network_tool_failed".into(),
        "ເອີ້ນ {} ບໍ່ໄດ້: {}".into(),
    );

    m.insert(
        "cmd.serve.tutorial_help_full".into(),
        "  --full                ລັນຄຳສັ່ງຂອງແຕ່ລະຂັ້ນໃນ lab ເທິງເວັບ (loopback ເທົ່ານັ້ນ)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_example_full".into(),
        "  serve tutorial --full  ຝຶກແຕ່ລະຂັ້ນໄດ້ໃນໜ້າເວັບເລີຍ".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_on".into(),
        "ເປີດໂໝດ lab ແລ້ວ: ໜ້າເວັບຈະລັນຄຳສັ່ງຂອງແຕ່ລະຂັ້ນໃນພື້ນທີ່ເຮັດວຽກຂອງບົດຮຽນ".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_loopback".into(),
        "--full ລັນຄຳສັ່ງເທິງເຄື່ອງນີ້ ດັ່ງນັ້ນ --bind ຕ້ອງເປັນ loopback (127.0.0.1, localhost ຫຼື ::1)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_off".into(),
        "lab ເທິງເວັບປິດຢູ່: ເລີ່ມບໍລິການໃໝ່ດ້ວຍ `serve tutorial --full`".into(),
    );
    m.insert(
        "cmd.serve.tutorial_unknown_lesson".into(),
        "ບໍ່ພົບບົດຮຽນ: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_line_required".into(),
        "ພິມຄຳສັ່ງກ່ອນ".into(),
    );
    m.insert(
        "cmd.serve.tutorial_line_too_long".into(),
        "ແຖວນີ້ຍາວເກີນໄປ (ສູງສຸດ {} ຕົວອັກສອນ)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_no_lesson".into(),
        "ເປີດບົດຮຽນໃນ lab ກ່ອນ".into(),
    );
    m.insert(
        "cmd.serve.tutorial_lesson_done".into(),
        "ບົດຮຽນນີ້ສຳເລັດແລ້ວ".into(),
    );
    m.insert(
        "cmd.serve.tutorial_blocked".into(),
        "`{}` ໃຊ້ບໍ່ໄດ້ໃນ lab ຂອງບົດຮຽນ".into(),
    );
    m.insert(
        "cmd.serve.tutorial_terminal_only".into(),
        "`{}` ຕ້ອງໃຊ້ terminal: ໃຫ້ລັນໃນ ntc".into(),
    );
    m.insert("cmd.serve.tutorial_timeout".into(), "ໝົດເວລາ {} ວິນາທີ".into());
    m.insert("cmd.serve.tutorial_no_output".into(), "(ບໍ່ມີຜົນລັບ)".into());
    m.insert(
        "cmd.serve.tutorial_reset_failed".into(),
        "ຣີເຊັດໄຟລ໌ຂອງບົດຮຽນບໍ່ສຳເລັດ: {}".into(),
    );
    m.insert("cmd.serve.tutorial_no_dir".into(), "ບໍ່ພົບໂຟນເດີ: {}".into());
    m.insert(
        "cmd.serve.tutorial_outside".into(),
        "lab ຕ້ອງຢູ່ພາຍໃນພື້ນທີ່ເຮັດວຽກຂອງບົດຮຽນ".into(),
    );
    m.insert("cmd.serve.tutorial_skipped".into(), "ຂ້າມໄປໜຶ່ງຂັ້ນແລ້ວ".into());
    m.insert(
        "cmd.serve.tutorial_shell_failed".into(),
        "ບໍ່ສາມາດເປີດ shell ຂອງຫ້ອງທົດລອງ: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_gone".into(),
        "shell ຂອງຫ້ອງທົດລອງອອກແລ້ວ: ເລີ່ມບົດຮຽນໃໝ່".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_gone_err".into(),
        "shell ຂອງຫ້ອງທົດລອງຢຸດອ່ານຂໍ້ມູນ: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_confused".into(),
        "shell ຂອງຫ້ອງທົດລອງບໍ່ພົບບົດຮຽນ: ເລີ່ມບົດຮຽນໃໝ່".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_kept".into(),
        "`{}` ຈະປິດ shell ຂອງຫ້ອງທົດລອງ: ເປີດບົດຮຽນອື່ນແທນ".into(),
    );

    m.insert(
        "cmd.serve.help_title".into(),
        "ເຊີບເວີໄຟລ໌ HTTP".into(),
    );
    m.insert(
        "cmd.serve.example_tunnel".into(),
        "  serve files --tunnel   HTTP + ອຸໂມງ cloudflared".into(),
    );
    m.insert(
        "cmd.serve.mycom_example".into(),
        "  serve mycom --port 9000  ເປີດແດຊບອດເຄື່ອງທີ່ພອດ 9000".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ທີ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.mycom_local_warning".into(),
        "ຜູກກັບທີ່ຢູ່ທີ່ບໍ່ແມ່ນ loopback: ໃຜທີ່ເຂົ້າເຖິງໄດ້ຈະເຫັນໂປຣເຊສ ແລະ ສະພາບແວດລ້ອມຂອງເຄື່ອງນີ້".into(),
    );
    m.insert("cmd.serve.mycom_serving".into(), "ແດຊບອດເຄື່ອງທີ່ {}".into());
    m.insert(
        "cmd.serve.mycom_title".into(),
        "ແດຊບອດເຄື່ອງ (UI ໃນບຣາວເຊີ)".into(),
    );
    m.insert(
        "cmd.serve.ral_example".into(),
        "  serve ral --port 9000  ເປີດຕົວກວດສອບນາມແທນທີ່ພອດ 9000".into(),
    );
    m.insert(
        "cmd.serve.ral_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ທີ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.ral_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.ral_local_warning".into(),
        "ຜູກກັບ loopback: ສະເພາະເຄື່ອງນີ້ກວດສອບນາມແທນໄດ້ (ໃຊ້ --bind 0.0.0.0 ເພື່ອແບ່ງປັນ)".into(),
    );
    m.insert(
        "cmd.serve.ral_read_only_warning".into(),
        "ຜູກກັບ non-loopback: ປິດການແກ້ໄຂ; ເລີ່ມໃໝ່ເທິງ 127.0.0.1 ເພື່ອປ່ຽນນາມແທນ".into(),
    );
    m.insert(
        "cmd.serve.ral_serving".into(),
        "ຕົວກວດສອບນາມແທນທີ່ {}".into(),
    );
    m.insert(
        "cmd.serve.ral_title".into(),
        "ນາມແທນ run (UI ໃນບຣາວເຊີ)".into(),
    );
    m.insert(
        "cmd.serve.ran_example".into(),
        "  serve ran --port 9000  ເປີດແດຊບອດວຽກທີ່ພອດ 9000".into(),
    );
    m.insert(
        "cmd.serve.ran_example_run".into(),
        "  serve ran --allow-run  ເປີດແດຊບອດພ້ອມການລັນເປົ້າໝາຍ".into(),
    );
    m.insert(
        "cmd.serve.ran_help_allow_run".into(),
        "  --allow-run, -r       ເປີດໃຫ້ລັນເປົ້າໝາຍຈາກແດຊບອດ (ສະເພາະ loopback)".into(),
    );
    m.insert(
        "cmd.serve.ran_help_bind".into(),
        "  --bind, -b <addr>     ທີ່ຢູ່ທີ່ຜູກ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.ran_help_port".into(),
        "  --port, -p <port>     ພອດທີ່ຮັບຟັງ (ຄ່າເລີ່ມຕົ້ນ: {})".into(),
    );
    m.insert(
        "cmd.serve.ran_local_warning".into(),
        "ຜູກກັບ loopback: ສະເພາະເຄື່ອງນີ້ກວດສອບ ranfile ໄດ້ (ໃຊ້ --bind 0.0.0.0 ເພື່ອແບ່ງປັນ)".into(),
    );
    m.insert(
        "cmd.serve.ran_run_enabled".into(),
        "ເປີດການລັນເປົ້າໝາຍແລ້ວ (ສະເພາະ loopback); ການລັນບໍ່ມີການຢືນຢັນຕົວຕົນ — ເກັບແທັບໄວ້ເປັນສ່ວນຕົວ".into(),
    );
    m.insert(
        "cmd.serve.ran_run_loopback".into(),
        "--allow-run ຕ້ອງຜູກກັບ loopback (127.0.0.1, localhost ຫຼື ::1)".into(),
    );
    m.insert("cmd.serve.ran_serving".into(), "ແດຊບອດວຽກທີ່ {}".into());
    m.insert(
        "cmd.serve.ran_title".into(),
        "ແດຊບອດວຽກ (UI ໃນບຣາວເຊີ)".into(),
    );
    m.insert(
        "cmd.serve.services_row_calmath".into(),
        "  calmath       ເຄື່ອງຄິດເລກ: ຄະນິດ, ເຂົ້າລະຫັດ, ຖອດລະຫັດ ແລະ ແປງຫົວໜ່ວຍ".into(),
    );
    m.insert(
        "cmd.serve.services_row_mycom".into(),
        "  mycom         ແດຊບອດເຄື່ອງ: CPU, ຄວາມຈຳ, ດິສ, ໂປຣເຊສ, ສະເປັກ ແລະ env".into(),
    );
    m.insert(
        "cmd.serve.services_row_ral".into(),
        "  ral           ສະຕູດິໂອນາມແທນ: ສະແດງນາມແທນ, ເບິ່ງຄຳແນະນຳ, ເບິ່ງຕົວຢ່າງການຂະຫຍາຍ".into(),
    );
    m.insert(
        "cmd.serve.services_row_ran".into(),
        "  ran           ແດຊບອດວຽກ: ເບິ່ງເປົ້າໝາຍ NTCRANFILE, ການຂຶ້ນກັບ ແລະ ແຜນ dry-run".into(),
    );
}

use std::collections::HashMap;

pub(crate) mod arc;
pub(crate) mod autoup;
pub(crate) mod back;
pub(crate) mod backup;
pub(crate) mod betw;
pub(crate) mod care;
pub(crate) mod category;
pub(crate) mod cd;
pub(crate) mod clear;
pub(crate) mod clip;
pub(crate) mod compact;
pub(crate) mod config;
pub(crate) mod context;
pub(crate) mod count;
pub(crate) mod cp;
pub(crate) mod cvcode;
pub(crate) mod deadlock;
pub(crate) mod decode;
pub(crate) mod deinit;
pub(crate) mod dl;
pub(crate) mod dns;
pub(crate) mod doctor;
pub(crate) mod ds;
pub(crate) mod encode;
pub(crate) mod enhash;
pub(crate) mod exit;
pub(crate) mod explorer;
pub(crate) mod fake;
pub(crate) mod fgo;
pub(crate) mod fmt;
pub(crate) mod fs;
pub(crate) mod fsc;
pub(crate) mod git;
pub(crate) mod godrive;
pub(crate) mod gos;
pub(crate) mod gosc;
pub(crate) mod gs;
pub(crate) mod head;
#[allow(clippy::module_inception)]
pub(crate) mod help;
pub(crate) mod http;
pub(crate) mod igcare;
pub(crate) mod igcared;
pub(crate) mod ignore;
pub(crate) mod image;
pub(crate) mod init;
pub(crate) mod ipcfg;
pub(crate) mod line;
pub(crate) mod local;
pub(crate) mod locate;
pub(crate) mod math;
pub(crate) mod mkd;
pub(crate) mod mkf;
pub(crate) mod mode;
pub(crate) mod mv;
pub(crate) mod ndb;
pub(crate) mod ne;
pub(crate) mod nms;
pub(crate) mod nprintf;
pub(crate) mod nsheet;
pub(crate) mod nssh;
pub(crate) mod ntpkg;
pub(crate) mod ntpx;
pub(crate) mod open;
pub(crate) mod opencg;
pub(crate) mod pathcp;
pub(crate) mod ping;
pub(crate) mod pipe;
pub(crate) mod plugin;
pub(crate) mod py_venv;
pub(crate) mod py_devenv;
pub(crate) mod qel;
pub(crate) mod qr;
pub(crate) mod qsc;
pub(crate) mod qur;
pub(crate) mod ral;
pub(crate) mod ran;
pub(crate) mod report;
pub(crate) mod resetcg;
pub(crate) mod restorecg;
pub(crate) mod rev;
pub(crate) mod rmd;
pub(crate) mod rmf;
pub(crate) mod rnmd;
pub(crate) mod rnmf;
pub(crate) mod run;
pub(crate) mod say;
pub(crate) mod scan;
pub(crate) mod scr;
pub(crate) mod secops;
pub(crate) mod serve;
pub(crate) mod showcg;
pub(crate) mod showenv;
pub(crate) mod size;
pub(crate) mod skill;
pub(crate) mod skip;
pub(crate) mod smtp;
pub(crate) mod sort;
pub(crate) mod spec;
pub(crate) mod sys;
pub(crate) mod syspath;
pub(crate) mod tail;
pub(crate) mod theme;
pub(crate) mod time;
pub(crate) mod tl;
pub(crate) mod tmprt;
pub(crate) mod todo;
pub(crate) mod tp;
pub(crate) mod tpb;
pub(crate) mod trace;
pub(crate) mod trim;
pub(crate) mod tutorial;
pub(crate) mod txtc;
pub(crate) mod txtf;
pub(crate) mod ui;
pub(crate) mod up;
pub(crate) mod uptimi;
pub(crate) mod user;
pub(crate) mod usrpath;
pub(crate) mod version;
pub(crate) mod view;
pub(crate) mod viewd;
pub(crate) mod viewf;
pub(crate) mod views;
pub(crate) mod r#where;
pub(crate) mod wi;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.expansion.title".into(),
        "SHELL EXPANSIONS & SHORTCUTS [NON-COMMAND]:".into(),
    );
    m.insert(
        "help.expansion.history".into(),
        "!! ## Replace with the previous command".into(),
    );
    m.insert(
        "help.expansion.range".into(),
        "{1..5} ## 1 2 3 4 5 (numeric range)".into(),
    );
    m.insert(
        "help.expansion.step".into(),
        "{1..9..2} ## 1 3 5 7 9 (range with step)".into(),
    );
    m.insert(
        "help.expansion.chars".into(),
        "{a..e} / {A-Z} ## Character ranges".into(),
    );
    m.insert(
        "help.expansion.list".into(),
        "{png,jpg,ico} ## Comma-separated alternatives".into(),
    );
    m.insert(
        "help.expansion.lastarg".into(),
        "Alt+. ## Insert previous command's last argument".into(),
    );
    m.insert(
        "help.expansion.lastargref".into(),
        "!? ## ໃສ່ argument ສຸດທ້າຍຂອງຄຳສັ່ງກ່ອນໃນແຖວ".into(),
    );
    m.insert(
        "help.expansion.cdback".into(),
        "cd - ## Toggle between the last two directories".into(),
    );
    m.insert(
        "help.expansion.preview".into(),
        "Previews appear for !! and !? and for destructive brace-expanded commands".into(),
    );
    m.insert(
        "help.expansion.note".into(),
        "Each brace alternative becomes its own command, joined with ' ; '".into(),
    );
    m.insert(
        "help.expansion.example1".into(),
        "sudo !! ## Repeat the previous command with sudo".into(),
    );
    m.insert(
        "help.expansion.example2".into(),
        "mkd pdir/shiyan{1..3} ## Create pdir/shiyan1, shiyan2 and shiyan3".into(),
    );
    m.insert(
        "help.expansion.example3".into(),
        "cp report.{md,pdf} backup/ ## Two cp commands (one per file)".into(),
    );
    m.insert(
        "help.expansion.example4".into(),
        "cd src ; cd - ## Go to src, then back to the previous directory".into(),
    );
    m.insert(
        "help.expansion.example5".into(),
        "cd !? ## ໄປຫາ argument ສຸດທ້າຍຂອງຄຳສັ່ງກ່ອນ".into(),
    );

    m.insert("help.examples_header".into(), "ຕົວຢ່າງ:".into());

    m.insert(
        "help.unknown_topic".into(),
        "ບໍ່ພົບຫົວຂໍ້ຊ່ວຍເຫຼືອ: '{}'. ໃຊ້ 'help' ເພື່ອເບິ່ງທັງໝົດ".into(),
    );

    m.insert(
        "help.expansion.title".into(),
        "ການຂະຫຍາຍເຊລ ແລະ ທາງລັດ [ບໍ່ແມ່ນຄຳສັ່ງ]:".into(),
    );
    m.insert(
        "help.expansion.history".into(),
        "!! ## ແທນດ້ວຍຄຳສັ່ງກ່ອນໜ້າ".into(),
    );
    m.insert(
        "help.expansion.range".into(),
        "{1..5} ## 1 2 3 4 5 (ຊ່ວງເລກ)".into(),
    );
    m.insert(
        "help.expansion.step".into(),
        "{1..9..2} ## 1 3 5 7 9 (ຊ່ວງແບບມີຂັ້ນ)".into(),
    );
    m.insert(
        "help.expansion.chars".into(),
        "{a..e} / {A-Z} ## ຊ່ວງຕົວອັກສອນ".into(),
    );
    m.insert(
        "help.expansion.list".into(),
        "{png,jpg,ico} ## ທາງເລືອກຄັ່ນດ້ວຍຈຸນພາກ".into(),
    );
    m.insert(
        "help.expansion.lastarg".into(),
        "Alt+. ## ແຊກອາກິວເມັນສຸດທ້າຍຂອງຄຳສັ່ງກ່ອນໜ້າ".into(),
    );
    m.insert(
        "help.expansion.cdback".into(),
        "cd - ## ສະຫຼັບລະຫວ່າງສອງໂຟນເດີຫຼ້າສຸດ".into(),
    );
    m.insert(
        "help.expansion.preview".into(),
        "!! ແລະ !? ແລະ ຄຳສັ່ງທີ່ຂະຫຍາຍປີກກາຊຶ່ງອາດທຳລາຍຂໍ້ມູນ ຈະສະແດງຕົວຢ່າງ".into(),
    );
    m.insert(
        "help.expansion.note".into(),
        "ແຕ່ລະທາງເລືອກໃນປີກກາເປັນຄຳສັ່ງແຍກ ເຊື່ອມດ້ວຍ ' ; '".into(),
    );
    m.insert(
        "help.expansion.example1".into(),
        "sudo !! ## ເຮັດຄຳສັ່ງກ່ອນໜ້າຊ້ຳດ້ວຍ sudo".into(),
    );
    m.insert(
        "help.expansion.example2".into(),
        "mkd pdir/shiyan{1..3} ## ສ້າງ pdir/shiyan1, shiyan2 ແລະ shiyan3".into(),
    );
    m.insert(
        "help.expansion.example3".into(),
        "cp report.{md,pdf} backup/ ## ສອງຄຳສັ່ງ cp (ໜຶ່ງໄຟລ໌ຕໍ່ຄຳສັ່ງ)".into(),
    );
    m.insert(
        "help.expansion.example4".into(),
        "cd src ; cd - ## ໄປທີ່ src ແລ້ວກັບໄປໂຟນເດີເດີມ".into(),
    );
    m.insert(
        "help.expansion.example6".into(),
        "cd $(where) ## ໄປໂຟນເດີທີ່ມີໄຟລ໌ ntc".into(),
    );
    m.insert(
        "help.expansion.example7".into(),
        "say nice: $(spec | enhash sha256) ## nice: <ແຮັດຂອງຕາຕະລາງ spec>".into(),
    );
    m.insert(
        "help.expansion.substitution".into(),
        "$(cmd) ## ລັນຄຳສັ່ງ ແລະ ແຊກຜົນລັບເຂົ້າໃນແຖວ".into(),
    );
    m.insert("help.expansion.hints".into(), "ຢູ່ prompt ຫວ່າງ [TAB] ວົນໄປ ghost hint ຕໍ່ໄປ ແລະ [SHIFT+TAB] ກັບຄືນ; Right / End / Ctrl+E ຍອມຮັບ hint.".into());
}

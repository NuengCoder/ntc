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
        "การขยายเชลล์และทางลัด [ไม่ใช่คำสั่ง]:".into(),
    );
    m.insert(
        "help.expansion.history".into(),
        "!! ## แทนด้วยคำสั่งก่อนหน้า".into(),
    );
    m.insert(
        "help.expansion.range".into(),
        "{1..5} ## 1 2 3 4 5 (ช่วงตัวเลข)".into(),
    );
    m.insert(
        "help.expansion.step".into(),
        "{1..9..2} ## 1 3 5 7 9 (ช่วงแบบมีขั้น)".into(),
    );
    m.insert(
        "help.expansion.chars".into(),
        "{a..e} / {A-Z} ## ช่วงตัวอักษร".into(),
    );
    m.insert(
        "help.expansion.list".into(),
        "{png,jpg,ico} ## ตัวเลือกคั่นด้วยจุลภาค".into(),
    );
    m.insert(
        "help.expansion.lastarg".into(),
        "Alt+. ## แทรกอาร์กิวเมนต์สุดท้ายของคำสั่งก่อนหน้า".into(),
    );
    m.insert(
        "help.expansion.lastargref".into(),
        "!? ## แทรกอาร์กิวเมนต์สุดท้ายของคำสั่งก่อนหน้าในบรรทัด".into(),
    );
    m.insert(
        "help.expansion.cdback".into(),
        "cd - ## สลับระหว่างสองไดเรกทอรีล่าสุด".into(),
    );
    m.insert(
        "help.expansion.preview".into(),
        "ตัวอย่างจะแสดงสำหร้บ !! และ !? และคำสั่งที่ขยายปีกกาซึ่งอาจทำลายข้อมูล".into(),
    );
    m.insert(
        "help.expansion.note".into(),
        "ตัวเลือกในปีกกาแต่ละตัวเป็นคำสั่งแยก เชื่อมด้วย ' ; '".into(),
    );
    m.insert(
        "help.expansion.example1".into(),
        "sudo !! ## ทำคำสั่งก่อนหน้าซ้ำด้วย sudo".into(),
    );
    m.insert(
        "help.expansion.example2".into(),
        "mkd pdir/shiyan{1..3} ## สร้าง pdir/shiyan1, shiyan2 และ shiyan3".into(),
    );
    m.insert(
        "help.expansion.example3".into(),
        "cp report.{md,pdf} backup/ ## สองคำสั่ง cp (หนึ่งไฟล์ต่อคำสั่ง)".into(),
    );
    m.insert(
        "help.expansion.example4".into(),
        "cd src ; cd - ## ไปที่ src แล้วกลับไปไดเรกทอรีเดิม".into(),
    );
    m.insert(
        "help.expansion.example5".into(),
        "cd !? ## ไปยังอาร์กิวเมนต์สุดท้ายของคำสั่งก่อนหน้า".into(),
    );

    m.insert("help.examples_header".into(), "ตัวอย่าง:".into());

    m.insert(
        "help.unknown_topic".into(),
        "ไม่พบหัวข้อช่วยเหลือ: '{}' เรียก 'help' เพื่อดูทั้งหมด".into(),
    );

    m.insert(
        "help.expansion.substitution".into(),
        "$(cmd) ## รันคำสั่งและแทรกผลลัพธ์ลงในบรรทัด".into(),
    );

    m.insert(
        "help.expansion.example6".into(),
        "cd $(where) ## ไปยังไดเรกทอรีที่มีไฟล์ ntc".into(),
    );

    m.insert(
        "help.expansion.example7".into(),
        "say nice: $(spec | enhash sha256) ## nice: <แฮชของตาราง spec>".into(),
    );
    m.insert("help.expansion.hints".into(), "บนพรอมป์ว่าง [TAB] วนไป ghost hint ถัดไป และ [SHIFT+TAB] ย้อนกลับ; Right / End / Ctrl+E ยอมรับ hint".into());
}

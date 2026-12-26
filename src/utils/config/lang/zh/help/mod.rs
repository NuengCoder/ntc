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
        "外壳扩展与快捷方式 [非命令]：".into(),
    );
    m.insert(
        "help.expansion.history".into(),
        "!! ## 用上一条命令替换".into(),
    );
    m.insert(
        "help.expansion.range".into(),
        "{1..5} ## 1 2 3 4 5（数字范围）".into(),
    );
    m.insert(
        "help.expansion.step".into(),
        "{1..9..2} ## 1 3 5 7 9（带步长的范围）".into(),
    );
    m.insert(
        "help.expansion.chars".into(),
        "{a..e} / {A-Z} ## 字符范围".into(),
    );
    m.insert(
        "help.expansion.list".into(),
        "{png,jpg,ico} ## 逗号分隔的备选".into(),
    );
    m.insert(
        "help.expansion.lastarg".into(),
        "Alt+. ## 插入上一条命令的最后一个参数".into(),
    );
    m.insert(
        "help.expansion.lastargref".into(),
        "!? ## 插入上一条命令的最后一个参数（同 Alt+.）".into(),
    );
    m.insert(
        "help.expansion.cdback".into(),
        "cd - ## 在最近两个目录之间切换".into(),
    );
    m.insert(
        "help.expansion.preview".into(),
        "!! 和 !? 以及会破坏数据的展开命令会显示预览".into(),
    );
    m.insert(
        "help.expansion.note".into(),
        "每个花括号备选都会成为一条命令，用 ' ; ' 连接".into(),
    );
    m.insert(
        "help.expansion.example1".into(),
        "sudo !! ## 用 sudo 重做上一条命令".into(),
    );
    m.insert(
        "help.expansion.example2".into(),
        "mkd pdir/shiyan{1..3} ## 创建 pdir/shiyan1、shiyan2 和 shiyan3".into(),
    );
    m.insert(
        "help.expansion.example3".into(),
        "cp report.{md,pdf} backup/ ## 两条 cp 命令（每个文件一条）".into(),
    );
    m.insert(
        "help.expansion.example4".into(),
        "cd src ; cd - ## 先进入 src，再回到上一个目录".into(),
    );
    m.insert(
        "help.expansion.example5".into(),
        "cd !? ## 跳转到上一条命令的最后一个参数".into(),
    );

    m.insert("help.examples_header".into(), "示例：".into());

    m.insert(
        "help.unknown_topic".into(),
        "未知帮助主题：'{}'。运行 'help' 查看全部。".into(),
    );

    m.insert(
        "help.expansion.substitution".into(),
        "$(cmd) ## 运行命令并把输出插入该行".into(),
    );

    m.insert(
        "help.expansion.example6".into(),
        "cd $(where) ## 进入存放 ntc 程序的目录".into(),
    );

    m.insert(
        "help.expansion.example7".into(),
        "say nice: $(spec | enhash sha256) ## nice: <spec 表的哈希>".into(),
    );
    m.insert("help.expansion.hints".into(), "空提示符下，[TAB] 切换到下一个幽灵提示，[SHIFT+TAB] 切换到上一个提示；Right / End / Ctrl+E 接受提示。".into());
}

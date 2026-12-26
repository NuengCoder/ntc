use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.ndb.db_backup".into(),
        "backup ## ຄັດລອກໄຟລ .db ໄວ້ຂ້າງໆ (ຢູ່ນ ndb)".into(),
    );

    m.insert(
        "help.ndb.db_edit".into(),
        "edit on|off ## ອະນຸຍາດຫຼືບລັອກການຂຽນ (ຢູ່ນ ndb)".into(),
    );

    m.insert(
        "help.ndb.db_exit".into(),
        "exit ## ປິດຖານຂ້ມນ ແະ ກັບປ ndb [cwd]>".into(),
    );

    m.insert(
        "help.ndb.db_schema".into(),
        "schema <table> ## ສະແດງ CREATE TABLE SQL ແລະ ລາລະອຽດຖັນ".into(),
    );

    m.insert(
        "help.ndb.db_er".into(),
        "er ## ສ້າງແຜນພາບ ER ເປັນໄຟລ HTML ແບບຄົບຖ້ວນຂອງຖານຂໍ້ມູນທີ່ເປີດ".into(),
    );

    m.insert(
        "help.ndb.db_tablef".into(),
        "tablef <table> ## ະແງແຖວອງາຕະາງ (ື txtf)".into(),
    );

    m.insert(
        "help.ndb.db_tables".into(),
        "tables | t ## ສະແດງຊືຕາຕລາງ ແລ ວິວ".into(),
    );

    m.insert(
        "help.ndb.db_viewf".into(),
        "viewf | v ## ສະແດງຄງສາງຕາະລາງ ແະ ຖັນ".into(),
    );

    m.insert(
        "help.ndb.db_write".into(),
        "write YES <stmt> ## ເຮັດການຂຽນໜຶ່ງຄຳສັງ ຕ້ອງ edit on ກ່ອນ (ຢູ່ນ ndb)".into(),
    );

    m.insert(
        "help.ndb.dbal".into(),
        "dbal ## ຈັດການຄິຣີອ່ານເທົ່ານັ້ນທີ່ບັນທຶກໄວ້: add|run|list|rm (ຢູ່ນ ndb)".into(),
    );

    m.insert(
        "help.ndb.example1".into(),
        "ndb ## ຈາກນັ້ນ: interface users.db".into(),
    );

    m.insert(
        "help.ndb.example2".into(),
        "ndb ## ຈາກນັນ: tablef users --all".into(),
    );

    m.insert(
        "help.ndb.example3".into(),
        "ntc ndb mysql://user:pass@localhost:3306/ ## ເປີດຖານຂໍ້ມູນ MySQL ເທິງ localhost ແບບອ່ານເທົ່ານັ້ນ".into(),
    );

    m.insert(
        "help.ndb.example4".into(),
        "ndb ## ຈາກນັ້ນ: connect postgres://user:pass@localhost:5432/".into(),
    );

    m.insert(
        "help.ndb.indexes".into(),
        "indexes [table] ## ສະດງດັດຊະນີ (ຢູ່ນ ndb)".into(),
    );

    m.insert(
        "help.ndb.info".into(),
        "info ## ສະດງໄຟລ ເນຈິນ ແລະ ຈຳນວນວັດຖຸ (ຢູ່ນ ndb)".into(),
    );

    m.insert(
        "help.ndb.launch".into(),
        "ndb [spec] ## ເປີດ ndb shell; spec ແມ່ນໄຟລ໌ .db ຫຼື URL ເທິງ localhost (mysql://user:pass@localhost:3306/)".into(),
    );

    m.insert(
        "help.ndb.more".into(),
        "more ## ສະດງຫາຖັດໄປອງຄິຣີລ່າຸດ (ຢູ່ນ ndb)".into(),
    );

    m.insert("help.ndb.readonly".into(), "່ານທົານັນ ## ບລັອກກາຂຽນ".into());

    m.insert(
        "help.ndb.root_exit".into(),
        "exit ## ປິດຖານຂໍ້ມູນ ແລວອກຈາກ ndb".into(),
    );

    m.insert(
        "help.ndb.root_help".into(),
        "help ## ສະແດງທຸກຄຳສັງ ndb (ຢູ່ນ ndb)".into(),
    );

    m.insert(
        "help.ndb.root_interface".into(),
        "interface <file.db | url> ## ເປີດໄຟລ໌ .db ຫຼືເຊີບເວີ localhost: prompt ກາຍເປັນ ndb [ຊື່]>".into(),
    );

    m.insert(
        "help.ndb.connect".into(),
        "connect <url> ## ເປີດ MySQL (3306), SQL Server (1433), Oracle (1521), PostgreSQL (5432) ຫຼື Db2 (50000) ເທິງ localhost ແບບອ່ານເທົ່ານັ້ນ; ຊື່ຖານຂໍ້ມູນ/ບໍລິການບໍ່ບັງຄັບ (ເຊັ່ນ postgres://user:pass@localhost:5432/)".into(),
    );

    m.insert(
        "help.ndb.root_sql".into(),
        "sql <query> ## ເຮັດຄິວຣີແບບອ່ານເທົ່ານັ້ນຫຼັງເປີດຖານຂໍ້ມູນ (-l N ແຖວ, --all)".into(),
    );

    m.insert(
        "help.ndb.root_view".into(),
        "view | ls ## ສະແງໄຟ໌ .db ທີ່ໃຊ້ໄດ້ (ູ່ນ ndb)".into(),
    );

    m.insert("help.ndb.title".into(), "ຄຳສັ່ງ NDB (ຖານຂໍູ້ນ):".into());
    m.insert("help.ndb.example5".into(), "ntc ndb users.db ## ເປີດໄຟລ໌ SQLite ໂດຍກົງ".into());
    m.insert("help.ndb.example6".into(), "tables ## ລາຍຊື່ຕາຕະລາງແລະມຸມເບິ່ງ".into());
    m.insert("help.ndb.example7".into(), "schema users ## ສະແດງ CREATE TABLE SQL ແລະຖັນ".into());
    m.insert("help.ndb.example8".into(), "tablef users --all ## ສະແດງທຸກແຖວ".into());
    m.insert("help.ndb.example9".into(), "sql \"SELECT * FROM users\" -l 20 ## ຈຳກັດແຖວ".into());
    m.insert("help.ndb.example10".into(), "indexes users ## ລາຍຊື່ດັດສະນີໃນຕາຕະລາງຫນຶ່ງ".into());
    m.insert("help.ndb.example11".into(), "edit on ## ອະນຸຍາດໃຫ້ຂຽນສໍາລັບຊ່ວງເວລານີ້".into());
    m.insert("help.ndb.example12".into(), "write YES \"UPDATE users SET active=1 WHERE id=5\" ## ແລ່ນຫນຶ່ງຂຽນ".into());
    m.insert("help.ndb.example13".into(), "dbal add recent \"SELECT * FROM users LIMIT 5\" ## ບັນທຶກການສອບຖາມ".into());
    m.insert("help.ndb.example14".into(), "dbal run recent ## ດໍາເນີນການສອບຖາມທີ່ບັນທຶກໄວ້".into());
}

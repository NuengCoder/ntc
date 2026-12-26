use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.smtp.title".into(), "SMTP ຄຳສັ່ງ:".into());

    m.insert(
        "help.smtp.usage".into(),
        "smtp ## ໂປຣແກຣມສົ່ງອີເມວ SMTP (--id, -i, -u, -pwd, -s, -b, -f, --to)".into(),
    );

    m.insert(
        "help.smtp.example1".into(),
        "smtp --id 1 ## ເປີດໂປຣໄຟລ໌ SMTP 1".into(),
    );
    m.insert("help.smtp.usage_init".into(), "smtp -i ## ສ້າງໂປຣໄຟລ໌ແບບໂຕ້ຕອບ".into());
    m.insert("help.smtp.usage_profile".into(), "smtp -i <server> -p <port> -u <user> -pwd <password> ## ສ້າງໂປຣໄຟລ໌ໂດຍກົງ".into());
    m.insert("help.smtp.usage_ls".into(), "smtp --id-ls ## ລາຍຊື່ໂປຣໄຟລ໌ທີ່ບັນທຶກໄວ້".into());
    m.insert("help.smtp.usage_send".into(), "smtp --id <id> --to <email> -s <subject> -b <body> ## ສົ່ງອີເມວ".into());
    m.insert("help.smtp.usage_attach".into(), "smtp --id <id> --to <email> -f report.pdf,images/ ## ສົ່ງພ້ອມໄຟລ໌ແນບ".into());
    m.insert("help.smtp.usage_info".into(), "smtp --id-info <id> [--deadlock] ## ສະແດງລາຍລະອຽດໂປຣໄຟລ໌ ຫຼືເປີດເຜີຍລະຫັດຜ່ານ".into());
    m.insert("help.smtp.usage_rm".into(), "smtp --id-rm <id> ## ລຶບໂປຣໄຟລ໌".into());
    m.insert("help.smtp.usage_template".into(), "smtp init [file] ## ສ້າງແມ່ແບບການຕັ້ງຄ່າ SMTP".into());
    m.insert("help.smtp.note".into(), "smtp --help ສະແດງລາຍການແຟລັກທັງໝົດ; --deadlock ສາມາດສະແດງ ຫຼື ໃຊ້ລະຫັດຜ່ານທີ່ບັນທຶກໄວ້ໄດ້.".into());
    m.insert("help.smtp.example2".into(), "smtp -i ## ສ້າງໂປຣໄຟລ໌ແບບໂຕ້ຕອບ".into());
    m.insert("help.smtp.example3".into(), "smtp --id-ls ## ລາຍຊື່ໂປຣໄຟລ໌".into());
    m.insert("help.smtp.example4".into(), "smtp --id 1 --to someone@example.com -s \"Hello\" -b \"Body text\" ## ສົ່ງຂໍ້ຄວາມ".into());
    m.insert("help.smtp.example5".into(), "smtp --id 1 --to a@b.c -f report.pdf -s \"Report\" -b \"See attached\" ## ສົ່ງດ້ວຍໄຟລ໌ແນບ".into());
    m.insert("help.smtp.example6".into(), "smtp --id-info 1 ## ສະແດງລາຍລະອຽດໂປຣໄຟລ໌".into());
    m.insert("help.smtp.example7".into(), "smtp --id-rm 1 ## ລຶບໂປຣໄຟລ໌ 1".into());
}

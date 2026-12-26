use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.line.title".into(), "LINE ຄຳສັ່ງ:".into());

    m.insert(
        "help.line.usage".into(),
        "line [-A <ຄຳນຳໜ້າ>] [-B <ຕົວຄັ່ນ>] [file] ## ໃສ່ເລກແຕ່ລະແຖວ (ຄ່າເລີ່ມຕົ້ນ '1: ແຖວ')".into(),
    );

    m.insert(
        "help.line.example1".into(),
        "gs main | line -A 'line' -B ':' ## ເຕີມ line1: ... ໜ້າທຸກແຖວ".into(),
    );
    m.insert("help.line.example2".into(), "line notes.txt ## ຕົວເລກທີ່ມີຄ່າເລີ່ມຕົ້ນ '1: line'".into());
    m.insert("help.line.example3".into(), "line -A \"line\" -B \":\" notes.txt ## 'ແຖວທີ 1: ແຖວທຳອິດ'".into());
    m.insert("help.line.example4".into(), "gs main | line -A \"L\" -B \")\" ## ນຳໜ້າແຕ່ລະທໍ່ທີ່ກົງກັນ".into());
}

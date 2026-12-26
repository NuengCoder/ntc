use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.say.title".into(), "SAY ຄຳສັ່ງ:".into());

    m.insert(
        "help.say.usage".into(),
        "say <text> [--loop N] [-n|-t] ## ພິມຂໍ້ຄວາມ (ບໍ່ redirect ໄຟລ໌)".into(),
    );

    m.insert(
        "help.say.example1".into(),
        "say \"hello\" ## ພິມຂໍ້ຄວາມ".into(),
    );
    m.insert("help.say.note".into(), "ຄ່າເລີ່ມຕົ້ນຈະຊ້ຳໃສ່ແຕ່ລະແຖວ; -t ຊ້ຳໃນແຖວດຽວ; --loop ສູງສຸດແມ່ນ 10000.".into());
    m.insert("help.say.example2".into(), "say warning --loop 3 ## ພິມເສັ້ນສາມເທື່ອ".into());
    m.insert("help.say.example3".into(), "say ready --loop 3 -t ## ເຮັດເລື້ມຄືນໃນຫນຶ່ງແຖວ: ພ້ອມທີ່ຈະກຽມພ້ອມ".into());
    m.insert("help.say.example4".into(), "gs TODO | say ## ການປ້ອນຂໍ້ມູນດ້ວຍທໍ່ແອັກໂກ້".into());
}

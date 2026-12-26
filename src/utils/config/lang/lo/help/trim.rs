use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.trim.title".into(), "TRIM ຄຳສັ່ງ:".into());

    m.insert(
        "help.trim.usage".into(),
        "trim <pattern> [ຂໍ້ຄວາມ] ## ລຶບທຸກຄັ້ງທີ່ພົບ <pattern> (ຈາກຂໍ້ຄວາມ ຫຼື ອິນພຸດ pipe)".into(),
    );

    m.insert(
        "help.trim.example1".into(),
        "echo nice ... bro ... | trim \" ...\" ## ຕັດ pattern ອອກຈາກຂໍ້ຄວາມທີ່ສົ່ງຜ່ານ pipe (ແບບ inline: trim \" ...\" \"nice ... bro ...\")".into(),
    );
    m.insert("help.trim.note".into(), "ແບບຟອມໃນແຖວ: ຕັດ <pattern> <text>. ຮູບແບບທໍ່: ທຸກໆການໂຕ້ຖຽງແມ່ນຮູບແບບ. ການຈັບຄູ່ແມ່ນສາຍຍ່ອຍທຳມະດາ ແລະຕົວພິມນ້ອຍໃຫຍ່; ການຫລົບໜີ ANSI ຖືກຖອດອອກກ່ອນ.".into());
    m.insert("help.trim.example2".into(), "trim \" (copy)\" \"report (copy).pdf\" ## ເອົາຂໍ້ຄວາມໃນແຖວອອກ".into());
    m.insert("help.trim.example3".into(), "gs TODO | trim \"- \" \"[ ]\" ## ໂໝດທໍ່: ການໂຕ້ຖຽງທັງໝົດແມ່ນຮູບແບບ".into());
    m.insert("help.trim.example4".into(), "echo \"[info] ready\" | trim \"[info] \" ## ຖອດຄຳນຳໜ້າຈາກຂໍ້ຄວາມທີ່ເປັນທໍ່".into());
}

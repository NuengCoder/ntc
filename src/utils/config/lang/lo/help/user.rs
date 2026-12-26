use std::collections::HashMap;

pub(crate) fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.user.create".into(),
        "user create <username> [password] ## ສ້າງບັນຊີຂອງລະບົບປະຕິບັດການ ຖ້າບໍ່ລະບຸລະຫັດຜ່ານຈະຖາມ ແລະ ຈະຢືນຢັນກ່ອນສ້າງບັນຊີທີ່ບໍ່ມີລະຫັດຜ່ານ (ລົ້ມເຫຼວຖ້າມີຢູ່ແລ້ວ)".into(),
    );
    m.insert(
        "help.user.delete".into(),
        "user delete|rm|remove <username> [--purge] ## ລຶບບັນຊີ OS ຫຼັງຢືນຢັນ [y/N] ແລະ --purge ຈະລຶບໂຮມໄດເຣກະທໍລີນຳ".into(),
    );
    m.insert(
        "help.user.example1".into(),
        "user create alice ## ສ້າງ alice ແລ້ວປ້ອນລະຫັດຜ່ານຕາມທີ່ລະບົບຖາມ".into(),
    );
    m.insert(
        "help.user.example2".into(),
        "user ls ## ສະແດງບັນຊີທັງໝົດພ້ອມ UID ການເຂົ້າລະບົບລ່າສຸດ ສິດຜູ້ດູແລ ແລະ ສະຖານະລັອກ".into(),
    );
    m.insert(
        "help.user.help".into(),
        "user help ## ສະແດງຄວາມຊ່ວຍເຫຼືອນີ້".into(),
    );
    m.insert(
        "help.user.list".into(),
        "user ls | list [--all] ## ສະແດງຊື່ຜູ້ໃຊ້ UID ເຂົ້າລະບົບລ່າສຸດ sudo ການລັອກ ແລະ ໂຮມ (--all ລວມບັນຊີລະບົບ)".into(),
    );
    m.insert(
        "help.user.lock".into(),
        "user lock <username> on|off ## ປິດ ຫຼື ເປີດການເຂົ້າລະບົບຂອງບັນຊີ".into(),
    );
    m.insert(
        "help.user.login".into(),
        "user login <username> ## ກວດສອບລະຫັດຜ່ານກັບລະບົບປະຕິບັດການ (ລະຫັດຜ່ານຂອງບັນຊີອື່ນຕ້ອງໃຊ້ສິດ root)".into(),
    );
    m.insert(
        "help.user.migrate".into(),
        "user migrate [--dry-run] ## ສ້າງບັນຊີ OS ຈາກ users.toml ເດີມ ແລ້ວເກັບໄຟລ໌ເດີມ".into(),
    );
    m.insert(
        "help.user.note".into(),
        "ບັນຊີຂອງລະບົບປະຕິບັດການຈິງ - ການຈັດການຕ້ອງການສິດ root/Administrator ສ່ວນ login ບໍ່ຕ້ອງຍົກສິດ.".into(),
    );
    m.insert(
        "help.user.supow".into(),
        "user supow <username> on|off ## ເພີ່ມ ຫຼື ຖອດສະມາຊິກກຸ່ມຜູ້ດູແລລະບົບ".into(),
    );
    m.insert("help.user.title".into(), "USER:".into());
    m.insert("help.user.example3".into(), "user login alice ## ຢືນຢັນລະຫັດຜ່ານດ້ວຍ OS".into());
    m.insert("help.user.example4".into(), "user delete alice --purge ## ລຶບບັນຊີ ແລະໂຟນເດີຫຼັກ".into());
    m.insert("help.user.example5".into(), "user supow alice on ## ເພີ່ມ alice ກັບຜູ້ບໍລິຫານ".into());
    m.insert("help.user.example6".into(), "user lock alice on ## ປິດການເຂົ້າສູ່ລະບົບສໍາລັບ alice".into());
    m.insert("help.user.example7".into(), "user migrate --dry-run ## ເບິ່ງຕົວຢ່າງການເຄື່ອນຍ້າຍຈາກ users.toml".into());
}

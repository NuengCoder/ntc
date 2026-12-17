use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.open.usage".into(),
        "ວິທີໃຊ້: open [-e|--edit] <path>".into(),
    );

    m.insert(
        "cmd.open.not_found".into(),
        "ບໍ່ມີໄຟລ໌ ຫຼື ໂຟນເດີນີ້: {}".into(),
    );

    m.insert(
        "cmd.open.opened_folder".into(),
        "ເປີດ {} ໃນຕົວຈັດການໄຟລ໌ແລ້ວ".into(),
    );

    m.insert(
        "cmd.open.opened_external".into(),
        "ເປີດ {} ດ້ວຍໂປຣແກຣມເລີ່ມຕົ້ນແລ້ວ".into(),
    );

    m.insert(
        "cmd.open.launch_failed".into(),
        "ເລີ່ມ {} ສຳລັບໄຟລ໌ນີ້ບໍ່ໄດ້: {}".into(),
    );
}

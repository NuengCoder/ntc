use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mkf.title".into(), "MKF ຄຳສັ່ງ:".into());

    m.insert(
        "help.mkf.usage".into(),
        "mkf <file>[, ...] ## ສ້າງໄຟລ໌ໃໝ່".into(),
    );

    m.insert(
        "help.mkf.example1".into(),
        "mkf index.html ## ສ້າງໄຟລ໌ໃໝ່".into(),
    );
    m.insert("help.mkf.note".into(), "ລາຍການສາມາດຖືກແຍກອອກດ້ວຍເຄື່ອງໝາຍຈຸດ ຫຼື ຍະຫວ່າງ; ໄຟລ໌ທີ່ມີຢູ່ແລ້ວພຽງແຕ່ພິມຄໍາເຕືອນ.".into());
    m.insert("help.mkf.example2".into(), "mkf src/main.rs src/lib.rs ## ສ້າງຫຼາຍໄຟລ໌".into());
    m.insert("help.mkf.example3".into(), "mkf docs/notes/todo.md ## ສ້າງໂຟນເດີຫຼັກທີ່ຂາດຫາຍໄປຄືກັນ".into());
    m.insert("help.mkf.example4".into(), "mkf @web/todo.txt ## ສ້າງໄຟລ໌ໃນຈຸດບັນທຶກ".into());
    m.insert("help.mkf.example5".into(), "mkf \"my notes.txt\" ## ສ້າງໄຟລ໌ທີ່ມີຊ່ອງຫວ່າງໃນຊື່ຂອງມັນ".into());
}

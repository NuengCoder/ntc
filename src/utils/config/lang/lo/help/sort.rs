use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.sort.title".into(), "SORT ຄຳສັ່ງ:".into());

    m.insert(
        "help.sort.usage".into(),
        "sort [-r] [-n] [-u] [-f] [file] ## ຈັດລຳດັບແຖວ (ຍ້ອນກັບ/ຕົວເລກ/ບໍ່ຊ້ຳ/ບໍ່ສົນຕົວພິມ)".into(),
    );

    m.insert(
        "help.sort.example1".into(),
        "gs error | sort -u | head 10 ## ຈັດລຳດັບຜົນທີ່ບໍ່ຊ້ຳ ແລ້ວເອົາ 10 ແຖວທຳອິດ".into(),
    );
    m.insert("help.sort.note".into(), "ອ່ານໄຟລ໌ທີ່ຊັດເຈນ ຫຼືການປ້ອນຂໍ້ມູນແບບທໍ່/ປ່ຽນເສັ້ນທາງ.".into());
    m.insert("help.sort.example2".into(), "sort names.txt ## ຮຽງແຖວຕາມຕົວອັກສອນ".into());
    m.insert("help.sort.example3".into(), "sort -r names.txt ## ການຈັດຮຽງແບບປີ້ນກັບກັນ".into());
    m.insert("help.sort.example4".into(), "sort -n numbers.txt ## ການຈັດລຽງຕົວເລກ".into());
    m.insert("help.sort.example5".into(), "sort -u names.txt ## ເອົາສາຍທີ່ຊໍ້າກັນອອກ".into());
    m.insert("help.sort.example6".into(), "sort -f names.txt ## ບໍ່ສົນໃຈກໍລະນີຈົດໝາຍ".into());
}

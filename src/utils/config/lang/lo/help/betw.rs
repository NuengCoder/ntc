use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.betw.title".into(), "BETW ຄຳສັ່ງ:".into());

    m.insert(
        "help.betw.usage".into(),
        "betw A[:B] [file] ## ສະແດງແຖວ A ຫຼື A ຫາ B (ເລີ່ມທີ່ 1 ລວມປາຍ) ປາຍທາງ: f|s|h ທຳອິດ, l|g|e ສຸດທ້າຍ, m ກາງ, fm|mf 25%, ml|lm 75%, ffm/llm/fml/lmf ໜຶ່ງໃນແປດ, Np ເປີເຊັນ".into(),
    );

    m.insert(
        "help.betw.example1".into(),
        "betw 10:20 app.log ## ສະແດງແຖວ 10-20 ຂອງ app.log".into(),
    );

    m.insert(
        "help.betw.example2".into(),
        "betw f:10p app.log ## ແຖວທຳອິດຫາ 10% ຂອງໄຟລ໌".into(),
    );
    m.insert("help.betw.example3".into(), "betw 10 app.log ## ພິມພຽງແຕ່ເສັ້ນ 10".into());
    m.insert("help.betw.example4".into(), "betw 25p:75p app.log ## ເຄິ່ງກາງຂອງໄຟລ໌".into());
    m.insert("help.betw.example5".into(), "betw m:l app.log ## ຈຸດກາງຜ່ານເສັ້ນສຸດທ້າຍ".into());
    m.insert("help.betw.example6".into(), "gs error | betw 1:5 ## 5 ສາຍທໍາອິດຂອງທໍ່".into());
}

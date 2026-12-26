use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.back.title".into(), "BACK ຄຳສັ່ງ:".into());

    m.insert(
        "help.back.usage".into(),
        "back [n] ## ກັບໄປໄດເຣັກທໍຣີແມ່ (ຫຼື n ລະດັບ)".into(),
    );

    m.insert("help.back.example1".into(), "back ## ກັບໄປໄດເຣັກທໍຣີແມ່".into());
    m.insert("help.back.usage_n".into(), "back <n> ## ໄປເຖິງລະດັບໄດເຣັກທໍຣີ".into());
    m.insert("help.back.note".into(), "back ຍ້າຍໄປຫາໄດເຣັກທໍຣີພໍ່ແມ່ຂອງລະບົບໄຟລ໌; tpb ກັບຄືນໄປຫາສະຖານທີ່ teleport ກ່ອນໜ້າ.".into());
    m.insert("help.back.example2".into(), "back 2 ## ຂຶ້ນໄປສອງລະດັບໄດເຣັກທໍຣີ".into());
}

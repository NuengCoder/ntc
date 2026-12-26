use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rmd.title".into(), "RMD ຄຳສັ່ງ:".into());

    m.insert(
        "help.rmd.usage".into(),
        "rmd <dir>[, ...] ## ລຶບໄດເຣັກທໍຣີ; wildcard ລຶບທຸກລາຍການທີ່ກົງກັນຫຼັງຢືນຢັນ".into(),
    );

    m.insert(
        "help.rmd.example1".into(),
        "rmd build ## ລຶບໄດເຣັກທໍຣີ build".into(),
    );
    m.insert("help.rmd.note".into(), "ກົງກັບໄດເຣັກທໍຣີເທົ່ານັ້ນ; ຕົວແທນຖາມກ່ອນທີ່ຈະລຶບສິ່ງໃດ.".into());
    m.insert("help.rmd.example2".into(), "rmd dist coverage ## ລຶບຫຼາຍໂຟນເດີ".into());
    m.insert("help.rmd.example3".into(), "rmd old_* ## ລາຍຊື່ໂຟນເດີທີ່ກົງກັນ, ຈາກນັ້ນຂໍໃຫ້ມີການຢືນຢັນ".into());
    m.insert("help.rmd.example4".into(), "rmd @web/cache ## ລຶບໂຟນເດີໃນຈຸດບັນທຶກ".into());
}

use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rmf.title".into(), "RMF ຄຳສັ່ງ:".into());

    m.insert(
        "help.rmf.usage".into(),
        "rmf <file|pattern>[, ...] ## ລຶບໄຟລ໌ ('*' ຢືນຢັນສອງເທື່ອ)".into(),
    );

    m.insert("help.rmf.example1".into(), "rmf old.log ## ລຶບໄຟລ໌".into());
    m.insert("help.rmf.note".into(), "ກົງກັບໄຟລ໌ເທົ່ານັ້ນ; ໃຊ້ rmd ສຳລັບໄດເຣັກທໍຣີ. ຕົວແທນຈະຖາມສອງຄັ້ງກ່ອນລຶບ.".into());
    m.insert("help.rmf.example2".into(), "rmf temp.csv notes.md ## ລຶບຫຼາຍໄຟລ໌".into());
    m.insert("help.rmf.example3".into(), "rmf *.log ## ລາຍຊື່ທີ່ກົງກັນ, ຈາກນັ້ນຖາມສອງຄັ້ງກ່ອນທີ່ຈະລຶບ".into());
    m.insert("help.rmf.example4".into(), "rmf \"my notes.txt\" ## ລຶບໄຟລ໌ທີ່ມີຍະຫວ່າງຢູ່ໃນຊື່ຂອງມັນ".into());
    m.insert("help.rmf.example5".into(), "rmf @web/tmp.txt ## ລຶບໄຟລ໌ພາຍໃນຈຸດບັນທຶກ".into());
}

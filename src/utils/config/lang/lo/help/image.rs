use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.image.add".into(),
        "image add <ຮູບພາບ|@tp/ຮູບພາບ> [...] ## ສຳເນົາຮູບພາບໄປຍັງໄດເຣັກທໍຣີປັດຈຸບັນ; ແຍກດ້ວຍຊ່ອງຫວ່າງ ຈຸລະພາກ ຫຼື glob (ບໍ່ເຮັດຫຍັງຖ້າຢູ່ນີ້ແລ້ວ)".into(),
    );

    m.insert(
        "help.image.pipe".into(),
        "cat list.txt | image add ## ເພີ່ມເສັ້ນທາງຮູບພາບຈາກ piped input (ແຍກດ້ວຍຊ່ອງຫວ່າງ ຈຸລະພາກ ຫຼື ຂຶ້ນແຖວໃໝ່)".into(),
    );

    m.insert(
        "help.image.display".into(),
        "image display <path> ## ສະແດງຮູບໃນ terminal ໂດຍກົງ".into(),
    );

    m.insert(
        "help.image.example1".into(),
        "image screenshot.png ## ສະແດງຮູບໃນ terminal".into(),
    );

    m.insert(
        "help.image.example2".into(),
        "image display photo.jpg --sixel ## ບັງຄັບ render ແບບ sixel".into(),
    );

    m.insert(
        "help.image.interactive".into(),
        "image ## ເລືອກຮູບຈາກໄດເຣັກທໍຣີປັດຈຸບັນແລ້ວສະແດງໃນ terminal".into(),
    );

    m.insert(
        "help.image.open".into(),
        "image <path> ## ສະແດງຮູບໃນ terminal (ເໝືອນ display)".into(),
    );

    m.insert(
        "help.image.show".into(),
        "image show <path> ## ສະແດງຮູບໃນ terminal ໂດຍກົງ".into(),
    );

    m.insert(
        "help.image.sixel".into(),
        "image display <path> --sixel ## ບັງຄັບ render ແບບ sixel".into(),
    );

    m.insert("help.image.title".into(), "ຄຳສັ່ງ IMAGE:".into());
    m.insert("help.image.example3".into(), "image ## ເລືອກຮູບໃນໂຟນເດີປັດຈຸບັນແລະສະແດງມັນ".into());
    m.insert("help.image.example4".into(), "image add *.png ## ສຳເນົາຮູບພາບທີ່ກົງກັນຢູ່ທີ່ນີ້".into());
    m.insert("help.image.example5".into(), "image add @web/logo.png ## ສຳເນົາຈາກຈຸດບັນທຶກ".into());
}

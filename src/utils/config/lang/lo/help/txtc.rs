use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.txtc.title".into(), "TXTC ຄຳສັ່ງ:".into());

    m.insert(
        "help.txtc.usage".into(),
        "txtc [--head N|--tail N|--betw A[:B]] [--line|--no-line] <ຟາຍ> ## ສຳເນົາເນື້ອໃນໃສ່ clipboard (--betw ໃຊ້ຮູບແບບດຽວກັບ betw; ເປີດ/ປິດເລກແຖວ)".into(),
    );

    m.insert(
        "help.txtc.example1".into(),
        "txtc main.rs ## ສຳເນົາ main.rs ໄປ clipboard".into(),
    );
    m.insert("help.txtc.example2".into(), "txtc main.rs --head 30 ## ຄັດລອກ 30 ແຖວທໍາອິດ".into());
    m.insert("help.txtc.example3".into(), "txtc --betw 10:20 main.rs ## ຄັດລອກເສັ້ນ 10-20".into());
    m.insert("help.txtc.example4".into(), "txtc main.rs --no-line ## ສຳເນົາໂດຍບໍ່ມີຕົວເລກແຖວ".into());
}

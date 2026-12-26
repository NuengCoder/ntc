use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cvcode.title".into(), "CVCODE ຄຳສັ່ງ:".into());

    m.insert(
        "help.cvcode.usage".into(),
        "cvcode <from> <data> to <to> ## ແປງລະຫວ່າງຮູບແບບ".into(),
    );

    m.insert(
        "help.cvcode.example1".into(),
        "cvcode b64 \"aGVsbG8=\" to hex ## ແປງລະຫວ່າງຮູບແບບ".into(),
    );

    m.insert(
        "help.cvcode.example2".into(),
        "cvcode b64 \"aGVsbG8=\" to plaintext ## ຖອດລະຫັດເປັນຂໍ້ຄວາມ".into(),
    );
    m.insert("help.cvcode.note".into(), "ຮູບແບບ: b64, hex, url, b2, b10, utf8, utf16, plaintext. -o ຂຽນຜົນໄດ້ຮັບໃສ່ໄຟລ໌.".into());
    m.insert("help.cvcode.example3".into(), "cvcode plaintext \"hello\" to b64 ## ສົ່ງຂໍ້ຄວາມຫາ Base64".into());
    m.insert("help.cvcode.example4".into(), "cvcode hex \"68656c6c6f\" to b64 ## Hex ຫາ Base64".into());
    m.insert("help.cvcode.example5".into(), "cvcode url \"hello+world\" to b2 ## ແບບຟອມ URL ເປັນຖານສອງ".into());
    m.insert("help.cvcode.example6".into(), "cvcode b2 \"00101100\" to b10 ## ເລກຖານສອງຫາທົດສະນິຍົມ".into());
    m.insert("help.cvcode.example7".into(), "cvcode utf16 \"\\u0068\\u0069\" to utf8 ## Unicode ໜີໄປ UTF-8".into());
}

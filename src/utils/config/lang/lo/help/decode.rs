use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.decode.title".into(), "DECODE ຄຳສັ່ງ:".into());

    m.insert(
        "help.decode.b2".into(),
        "decode b2 <target> [-o <file>] ## ຖອດລະຫັດ binary".into(),
    );

    m.insert(
        "help.decode.b10".into(),
        "decode b10 <target> [-o <file>] ## ຖອດລະຫັດທົດສະນິຍົມ".into(),
    );

    m.insert(
        "help.decode.b64".into(),
        "decode b64 <target> [-o <file>] ## ຖອດລະຫັດ Base64".into(),
    );

    m.insert(
        "help.decode.hex".into(),
        "decode hex <target> [-o <file>] ## ຖອດລະຫັດ hex".into(),
    );

    m.insert(
        "help.decode.url".into(),
        "decode url <target> [-o <file>] ## ຖອດລະຫັດເປີເຊັນ URL".into(),
    );

    m.insert(
        "help.decode.example1".into(),
        "decode b64 aGVsbG8= ## ຖອດລະຫັດ Base64".into(),
    );

    m.insert(
        "help.decode.utf8".into(),
        "decode utf8 <target> [-o <file>] ## byte escape ເປັນ UTF-8".into(),
    );

    m.insert(
        "help.decode.utf16".into(),
        "decode utf16 <target> [-o <file>] ## escape \\uNNNN ເປັນຂໍ້ຄວາມ".into(),
    );

    m.insert(
        "help.decode.ascii".into(),
        "decode ascii <target> [-o <file>] ## ຂໍ້ຄວາມ escape ເປັນ byte ASCII".into(),
    );
    m.insert("help.decode.note".into(), "ເປົ້າໝາຍທີ່ຕັ້ງຊື່ໄຟລ໌ທີ່ມີຢູ່ແລ້ວຖືກອ່ານເປັນໄຟລ໌; ຖ້າບໍ່ດັ່ງນັ້ນມັນເປັນຂໍ້ຄວາມດິບ. -o ຂຽນຜົນຜະລິດ; '-' ຫຼືບໍ່ມີເປົ້າຫມາຍອ່ານທໍ່.".into());
    m.insert("help.decode.example2".into(), "echo aGVsbG8= | decode b64 ## ຖອດລະຫັດ Base64 ຈາກທໍ່".into());
    m.insert("help.decode.example3".into(), "decode hex 68656c6c6f ## ຖອດລະຫັດ hex ເປັນຂໍ້ຄວາມ".into());
    m.insert("help.decode.example4".into(), "decode url \"hello%20world\" ## URL ເປີເຊັນຖອດລະຫັດ".into());
    m.insert("help.decode.example5".into(), "decode b2 01001000 ## ໄບນາຣີບິດຕໍ່ໄບຕ໌".into());
    m.insert("help.decode.example6".into(), "decode b10 \"65 66\" ## ອັດສະລິຍະໄບຕ໌ໄປຫາຂໍ້ຄວາມ".into());
    m.insert("help.decode.example7".into(), "decode utf8 \"\\xc3\\xa9\" ## ຫນີ UTF-8 bytes ເປັນຕົວອັກສອນ".into());
    m.insert("help.decode.example8".into(), "decode utf16 \"\\u00e9\" ## Unicode ຫນີໄປຫາຂໍ້ຄວາມ".into());
    m.insert("help.decode.example9".into(), "decode ascii \"\\x41\\x42\" ## ຂໍ້ຄວາມ Escape ໄປ ASCII bytes".into());
    m.insert("help.decode.example10".into(), "decode b64 aGVsbG8= -o hello.txt ## ບັນທຶກ bytes ຖອດລະຫັດໃສ່ໄຟລ໌".into());
}

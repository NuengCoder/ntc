use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.py_venv.title".into(), "ຄຳສັ່ງ PYTHON:".into());

    m.insert(
        "help.py_venv.activate".into(),
        "py_venv ## ເປີດໃຊ້ Python virtual environment (auto-detect)".into(),
    );

    m.insert(
        "help.py_venv.activate_path".into(),
        "py_venv <path> ## ເປີດໃຊ້ venv path ສະເພາະ".into(),
    );

    m.insert(
        "help.py_venv.example1".into(),
        "py_venv ## ເປີດໃຊ້ Python venv ອັດຕະໂນມັດ".into(),
    );

    m.insert(
        "help.py_venv.example2".into(),
        "py_venv .venv ## ເປີດໃຊ້ venv ສະເພາະ".into(),
    );
    m.insert("help.py_venv.note".into(), "ການກວດຫາອັດຕະໂນມັດຊອກຫາສະພາບແວດລ້ອມ virtual ໃນໂຟນເດີປະຈຸບັນ; <path> ເລືອກອັນທີ່ກຳນົດ.".into());
}

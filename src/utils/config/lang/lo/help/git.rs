use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.git.branch".into(),
        "git branch | b ## ລາຍຊື່ branch (ໄຮໄລ້ທີ່ກຳລັງໃຊ້)".into(),
    );

    m.insert(
        "help.git.diff".into(),
        "git diff ## ສະແດງ diff ໃນ working tree".into(),
    );

    m.insert(
        "help.git.example1".into(),
        "git status ## ສະແດງ branch + staged/unstaged/untracked".into(),
    );

    m.insert(
        "help.git.example2".into(),
        "git branch -a ## ລາຍຊື່ branch ທັງໝົດ (passthrough)".into(),
    );

    m.insert(
        "help.git.example3".into(),
        "git commit -am \"msg\" ## ໃຊ້ git ປົກກະຕິ (passthrough)".into(),
    );

    m.insert(
        "help.git.log".into(),
        "git log | l ## ບັນທຶກ commit ຫຼ້າສຸດແບບມີສີ".into(),
    );

    m.insert(
        "help.git.passthrough".into(),
        "git <ໃດກໍໄດ້> ## ຄຳສັ່ງຍ່ອຍອື່ນສົ່ງຕໍ່ໄປ git ແທ້".into(),
    );

    m.insert(
        "help.git.status".into(),
        "git status | st ## ສະແດງສະຖານະ repo ແບບອ່ານງ່າຍ".into(),
    );

    m.insert("help.git.title".into(), "ຄຳສັ່ງ GIT INTEGRATION:".into());
    m.insert("help.git.note".into(), "git status, git branch ແລະ git log ແບບບໍ່ມີອາກິວເມັນໃຊ້ຮູບແບບທີ່ອ່ານງ່າຍ; ແຟລັກຈະຖືກສົ່ງຕໍ່ໄປຫາ git ຕົວຈິງ.".into());
    m.insert("help.git.example4".into(), "git diff ## ສະແດງໃຫ້ເຫັນຄວາມແຕກຕ່າງຂອງຕົ້ນໄມ້ທີ່ເຮັດວຽກ".into());
    m.insert("help.git.example5".into(), "git log --oneline -5 ## ຜ່ານທຸງຜ່ານໄປຫາ git".into());
    m.insert("help.git.example6".into(), "git stash ## ຄໍາສັ່ງຍ່ອຍ git ອື່ນແລ່ນເປັນ git ປົກກະຕິ".into());
}

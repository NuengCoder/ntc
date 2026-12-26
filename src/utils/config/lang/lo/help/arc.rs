use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    

    m.insert(
        "help.arc.example1".into(),
        "arc create backup.zip src Cargo.toml ## ສ້າງ zip".into(),
    );

    m.insert(
        "help.arc.example2".into(),
        "arc list backup.zip ## ສະແດງເນື້ອໃນ".into(),
    );

    m.insert(
        "help.arc.example3".into(),
        "arc extract backup.zip restored ## ແຕກໄຟລ໌".into(),
    );

    

    m.insert(
        "help.arc.list".into(),
        "arc list <ໄຟລ໌> ## ສະແດງເນື້ອໃນ".into(),
    );

    m.insert("help.arc.title".into(), "ຄຳສັ່ງ ARCHIVE:".into());
    m.insert("help.arc.create".into(), "arc create|zip <out.zip|tar.gz|tgz|tar> <files...> ## ສ້າງແຟ້ມຈັດເກັບ (ນາມແຝງ: zip)".into());
    m.insert("help.arc.extract".into(), "arc extract|unzip <archive> [dest] ## ສະກັດແຟ້ມຈັດເກັບ (ນາມແຝງ: unzip)".into());
    m.insert("help.arc.note".into(), "ຮູບແບບມາຈາກສ່ວນຂະຫຍາຍຜົນຜະລິດ (.zip, .tar.gz/.tgz, .tar).".into());
    m.insert("help.arc.example4".into(), "arc create release.tar.gz dist/ README.md ## ສ້າງ tar.gz".into());
    m.insert("help.arc.example5".into(), "arc list release.tar.gz ## ລາຍຊື່ເນື້ອໃນ".into());
    m.insert("help.arc.example6".into(), "arc extract release.tar.gz out/ ## ສະກັດເຂົ້າໄປໃນ out/".into());
    m.insert("help.arc.example7".into(), "arc zip backup.zip src ## ນາມແຝງຂອງ create".into());
    m.insert("help.arc.example8".into(), "arc unzip backup.zip ## ນາມແຝງຂອງ extract".into());
}

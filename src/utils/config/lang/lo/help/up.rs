use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.up.title".into(), "UP ຄຳສັ່ງ:".into());

    m.insert(
        "help.up.usage".into(),
        "up <file> <url> ## ອັບໂຫຼດໄຟລ໌ (multipart POST ເລີ່ມຕົ້ນ; --put, --raw, -a, --bearer, -F, -H, -d)".into(),
    );

    m.insert(
        "help.up.example1".into(),
        "up ./file.zip https://example.com/upload ## ອັບໂຫຼດໄຟລ໌".into(),
    );
    m.insert("help.up.example2".into(), "up ./file.zip https://example.com/upload --put ## ໃຊ້ PUT".into());
    m.insert("help.up.example3".into(), "up ./file.zip https://example.com/upload --raw ## ສົ່ງໄຟລ໌ໄບຕ໌ດິບ".into());
    m.insert("help.up.example4".into(), "up ./file.zip https://example.com/upload -a user:pass ## ການກວດສອບພື້ນຖານ".into());
    m.insert("help.up.example5".into(), "up ./file.zip https://example.com/upload --bearer TOKEN ## ເຄື່ອງໝາຍຜູ້ຖື".into());
    m.insert("help.up.example6".into(), "up ./file.zip https://example.com/upload -F key=value ## ເພີ່ມຊ່ອງໃສ່ແບບຟອມ".into());
}

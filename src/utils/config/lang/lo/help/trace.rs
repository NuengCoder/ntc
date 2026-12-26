use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.trace.title".into(), "TRACE ຄຳສັ່ງ:".into());

    m.insert(
        "help.trace.usage".into(),
        "trace <ໂຮສ> [-m N] [-w MS] ## ຕິດຕາມເສັ້ນທາງແຕ່ລະ hop (tracert/traceroute ຫຼື TTL)".into(),
    );

    m.insert(
        "help.trace.example1".into(),
        "trace example.com ## ຕິດຕາມເສັ້ນທາງໄປຫາ example.com".into(),
    );
    m.insert("help.trace.note".into(), "ໃຊ້ tracert ເທິງ Windows ແລະ traceroute/tracepath ເທິງ Unix; ຖ້າບໍ່ມີ --no-fallback ຈະຖອຍໄປໃຊ້ວິທີເດີນ TTL.".into());
    m.insert("help.trace.example2".into(), "trace 8.8.8.8 -m 15 ## ຈໍາກັດ 15 hops".into());
    m.insert("help.trace.example3".into(), "trace example.com -n ## ບໍ່ແກ້ໄຂຊື່ເຈົ້າພາບ".into());
    m.insert("help.trace.example4".into(), "trace example.com --no-fallback ## ລົ້ມເຫລວຖ້າບໍ່ມີເຄື່ອງມື traceroute".into());
}

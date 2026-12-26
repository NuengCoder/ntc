use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ds.title".into(), "DS คำสั่ง:".into());

    m.insert(
        "help.ds.usage".into(),
        "ds <pattern> [-d <n>] [--no-fuzzy] ## ค้นหาไดเรกทอรีตามชื่อ (--no-fuzzy ปิดการค้นหาแบบ fuzzy)"
            .into(),
    );

    m.insert(
        "help.ds.example1".into(),
        "ds src ## ค้นหาไดเรกทอรีชื่อ 'src'".into(),
    );
    m.insert("help.ds.example2".into(), "ds src -d 3 ## ค้นหาได้ลึกถึง 3 ระดับ".into());
    m.insert("help.ds.example3".into(), "ds test ## การจับคู่บางส่วน: test_utils ฯลฯ".into());
    m.insert("help.ds.example4".into(), "ds test --no-fuzzy ## แน่นอน/บางส่วนเท่านั้น".into());
}

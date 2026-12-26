use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fgo.title".into(), "FGO คำสั่ง:".into());

    m.insert(
        "help.fgo.usage".into(),
        "fgo <pattern> [-d <n>] [-c|--care] [--no-fuzzy] ## ค้นหาไฟล์ นำทางไปยังไดเรกทอรีหลักของไฟล์ที่เลือก".into(),
    );

    m.insert(
        "help.fgo.example1".into(),
        "fgo *.rs ## ค้นหาไฟล์ Rust แล้วกระโดดไปที่ไฟล์นั้น".into(),
    );
    m.insert("help.fgo.example2".into(), "fgo notes.md -c ## รวมรายการที่ละเว้น".into());
    m.insert("help.fgo.example3".into(), "fgo notes --no-fuzzy ## แน่นอน/บางส่วนเท่านั้น".into());
}

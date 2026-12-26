use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.trace.title".into(), "TRACE คำสั่ง:".into());

    m.insert(
        "help.trace.usage".into(),
        "trace <โฮสต์> [-m N] [-w MS] ## ติดตามเส้นทางทีละฮอป (tracert/traceroute หรือ TTL)".into(),
    );

    m.insert(
        "help.trace.example1".into(),
        "trace example.com ## ตามเส้นทางไปยัง example.com".into(),
    );
    m.insert("help.trace.note".into(), "ใช้ tracert บน Windows และ traceroute/tracepath บน Unix; ถ้าไม่ระบุ --no-fallback จะถอยไปใช้วิธีเดิน TTL".into());
    m.insert("help.trace.example2".into(), "trace 8.8.8.8 -m 15 ## จำกัดที่ 15 ฮ็อป".into());
    m.insert("help.trace.example3".into(), "trace example.com -n ## ห้ามแก้ไขชื่อโฮสต์".into());
    m.insert("help.trace.example4".into(), "trace example.com --no-fallback ## ล้มเหลวหากไม่มีเครื่องมือ Traceroute".into());
}

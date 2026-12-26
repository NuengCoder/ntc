use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.dns.title".into(), "DNS คำสั่ง:".into());

    m.insert(
        "help.dns.usage".into(),
        "dns <host> ## ค้นหา DNS (-t A, AAAA, MX, NS, CNAME, TXT, PTR, SOA, ALL)".into(),
    );

    m.insert(
        "help.dns.example1".into(),
        "dns example.com -t MX ## ค้นหา DNS MX record".into(),
    );
    m.insert("help.dns.example2".into(), "dns example.com ## บันทึก (ค่าเริ่มต้น)".into());
    m.insert("help.dns.example3".into(), "dns example.com -t AAAA ## ที่อยู่ IPv6".into());
    m.insert("help.dns.example4".into(), "dns example.com -t TXT ## บันทึก TXT".into());
    m.insert("help.dns.example5".into(), "dns example.com -t ALL ## ทุกประเภทบันทึกที่รองรับ".into());
    m.insert("help.dns.example6".into(), "dns example.com --json ## เอาต์พุต JSON ที่เครื่องอ่านได้".into());
}

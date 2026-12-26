use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ping.title".into(), "PING คำสั่ง:".into());

    m.insert(
        "help.ping.usage".into(),
        "ping <host> ## ICMP ping (-c จำนวนครั้ง)".into(),
    );

    m.insert(
        "help.ping.flags".into(),
        "ping <โฮสต์> [-c N] [--forever] [-w MS] [-s ไบต์] [-t TTL] [-4|-6] ## ping พร้อมตัวเลือก"
            .into(),
    );

    m.insert(
        "help.ping.example1".into(),
        "ping google.com ## ping ไปยัง google.com".into(),
    );
    m.insert("help.ping.note".into(), "เครื่องมือ Ping ของแพลตฟอร์มอาจเพิกเฉยต่อแฟล็กที่ไม่รองรับและพิมพ์คำเตือน".into());
    m.insert("help.ping.example2".into(), "ping 127.0.0.1 -c 4 ## ส่งคำขอเสียงก้อง 4 รายการ".into());
    m.insert("help.ping.example3".into(), "ping example.com --forever ## ปิงจนหยุด.".into());
    m.insert("help.ping.example4".into(), "ping example.com -6 -c 3 ## บังคับใช้ IPv6".into());
    m.insert("help.ping.example5".into(), "ping example.com -s 64 -w 2000 ## เพย์โหลด 64 ไบต์, หมดเวลา 2,000 มิลลิวินาที".into());
    m.insert("help.ping.example6".into(), "ping example.com -q -c 2 ## สรุปเงียบๆ.".into());
}

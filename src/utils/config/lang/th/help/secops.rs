use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.secops.title".into(),
        "SECOPS - เชลล์งานความปลอดภัย:".into(),
    );

    m.insert(
        "help.secops.launch".into(),
        "secops ## เปิดเชลล์งานความปลอดภัย".into(),
    );

    m.insert(
        "help.secops.overview".into(),
        "overview ## ภาพรวมความปลอดภัยของระบบ (หรือ status)".into(),
    );

    m.insert(
        "help.secops.firewall".into(),
        "firewall [คำสั่งย่อย] ## จัดการไฟร์วอลล์ (status, rules, on/off (enable/disable), policy, add, remove, block, unblock, program, log, profile, reset, export, import; ลินุกซ์: Ubuntu ใช้ ufw ก่อน ดิสโทรอื่นใช้ firewalld ก่อน)".into(),
    );

    m.insert(
        "help.secops.hardening".into(),
        "hardening ## ตรวจการเสริมความปลอดภัยระบบปฏิบัติการ (หรือ seos)".into(),
    );

    m.insert(
        "help.secops.ports".into(),
        "ports ## ตรวจสอบและวิเคราะห์พอร์ตในเครื่อง".into(),
    );

    m.insert(
        "help.secops.users".into(),
        "users ## ตรวจสอบผู้ใช้และสิทธิ์".into(),
    );

    m.insert(
        "help.secops.scan".into(),
        "scan <host> [--top N] ## สแกนโฮสต์/พอร์ต (ใช้ nmap ถ้ามี ไม่มีก็ใช้ตัวสแกนในตัว)".into(),
    );

    m.insert(
        "help.secops.audit".into(),
        "audit [n] ## ค้นหาบันทึกความปลอดภัย/การตรวจสอบ".into(),
    );

    m.insert(
        "help.secops.report".into(),
        "report [markdown|json|csv|both|all] ## เขียนรายงานความปลอดภัยที่นี่ (ค่าเริ่มต้น Markdown)".into(),
    );

    m.insert(
        "help.secops.clear".into(),
        "clear / cls ## ล้างหน้าจอ".into(),
    );

    m.insert(
        "help.secops.exit".into(),
        "exit ## ปิด secops และกลับไปยังเชลล์ ntc".into(),
    );

    m.insert(
        "help.secops.note".into(),
        "การเปลี่ยนไฟร์วอลล์ต้องใช้สิทธิ์ผู้ดูแลระบบ/root ลินุกซ์เลือก ufw ก่อนบน Ubuntu และเลือก firewalld ก่อนบน Fedora/CentOS/Rocky/RHEL โดยมี iptables/nftables เป็นตัวสำรอง nmap ไม่บังคับ: ติดตั้งด้วย ntpkg install nmap".into(),
    );

    m.insert("help.secops.example1".into(), "secops".into());

    m.insert(
        "help.secops.example2".into(),
        "secops > scan 192.168.1.1 --top 100".into(),
    );

    m.insert(
        "help.secops.example3".into(),
        "secops > firewall add 8080 tcp allow".into(),
    );

    m.insert(
        "help.compact.secops".into(),
        "เชลล์งานความปลอดภัย: ไฟร์วอลล์, ฮาร์ดเดนนิ่ง, พอร์ต, ผู้ใช้, สแกน, รายงาน".into(),
    );
}

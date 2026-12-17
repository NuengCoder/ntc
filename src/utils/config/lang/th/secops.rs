use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "secops.no_args".into(),
        "secops เปิดเชลล์ของตัวเองและไม่รับอาร์กิวเมนต์ (ใช้ --help เพื่อดูคำสั่ง)".into(),
    );

    m.insert(
        "secops.editor_fail".into(),
        "ไม่สามารถเริ่มตัวแก้ไขบรรทัด: {}".into(),
    );

    m.insert(
        "secops.unknown_cmd".into(),
        "ไม่รู้จักคำสั่ง secops '{}'".into(),
    );

    m.insert(
        "secops.hint_help".into(),
        "พิมพ์ 'help' เพื่อดูรายการคำสั่ง secops".into(),
    );

    m.insert("secops.bye".into(), "ปิด secops แล้ว".into());

    m.insert(
        "secops.scan_usage".into(),
        "วิธีใช้: scan <host> [--top N]".into(),
    );

    m.insert(
        "secops.report_written".into(),
        "เขียนรายงานแล้ว: {}".into(),
    );

    m.insert(
        "secops.report_usage".into(),
        "วิธีใช้: report [markdown | json | csv | both | all]".into(),
    );

    m.insert(
        "secops.firewall_usage".into(),
        "วิธีใช้: firewall [status | rules | on | off | enable | disable | policy allow|block | add <พอร์ต|ช่วง> [tcp|udp|any] [allow|block] [in|out] [--name|--remote|--program|--profile|--desc] | remove <พอร์ต|ชื่อกฎ> [tcp|udp] | block <ที่อยู่|พอร์ต> [in|out] | unblock <ที่อยู่> | program <พาธ> [allow|block] | log on|off | profile <domain|private|public> on|off | reset | export <ไฟล์> | import <ไฟล์>]".into(),
    );

    m.insert(
        "secops.firewall_block_usage".into(),
        "วิธีใช้: firewall block <ที่อยู่> [in|out] — หรือ firewall block <พอร์ต> [tcp|udp]; firewall unblock <ที่อยู่> ลบกฎของที่อยู่นั้น".into(),
    );

    m.insert(
        "secops.firewall_program_usage".into(),
        "วิธีใช้: firewall program <พาธ> [allow|block]".into(),
    );

    m.insert(
        "secops.firewall_log_usage".into(),
        "วิธีใช้: firewall log on|off".into(),
    );

    m.insert(
        "secops.firewall_profile_usage".into(),
        "วิธีใช้: firewall profile <domain|private|public> on|off (ได้รับ '{}')".into(),
    );

    m.insert(
        "secops.firewall_reset_confirm".into(),
        "ต้องการรีเซ็ตกฎไฟร์วอลล์ทั้งหมดกลับเป็นค่าเริ่มต้นของระบบหรือไม่?".into(),
    );

    m.insert(
        "secops.firewall_reset_cancelled".into(),
        "ยกเลิกการรีเซ็ตไฟร์วอลล์แล้ว".into(),
    );

    m.insert(
        "secops.firewall_export_usage".into(),
        "วิธีใช้: firewall export <ไฟล์>".into(),
    );

    m.insert(
        "secops.firewall_import_usage".into(),
        "วิธีใช้: firewall import <ไฟล์>".into(),
    );

    m.insert(
        "secops.firewall_no_profiles".into(),
        "การแยกสถานะตามโปรไฟล์ (domain/private/public) เป็นฟีเจอร์ของ Windows; แพลตฟอร์มนี้มีสถานะเดียว".into(),
    );

    m.insert(
        "secops.firewall_ufw_program".into(),
        "แบ็กเอนด์ไฟร์วอลล์นี้ไม่มีกฎรายโปรแกรม: ให้กรองตามพอร์ตหรือที่อยู่แทน".into(),
    );

    m.insert(
        "secops.firewall_ufw_hint".into(),
        "ใช้ firewall add <พอร์ต> [tcp|udp] หรือ firewall block <ที่อยู่>".into(),
    );

    m.insert(
        "secops.firewall_linux_remove_hint".into(),
        "บน Linux ลบกฎตามพอร์ต: firewall remove <พอร์ต> [tcp|udp]".into(),
    );

    m.insert(
        "secops.firewall_linux_import_hint".into(),
        "ไม่สามารถนำเข้ารายการที่ส่งออกได้โดยตรง; ให้เพิ่มกฎใหม่ด้วย firewall add".into(),
    );

    m.insert(
        "secops.firewall_missing_value".into(),
        "ตัวเลือก '{}' ไม่มีค่า".into(),
    );

    m.insert(
        "secops.firewall_unknown_flag".into(),
        "ตัวเลือกไฟร์วอลล์ที่ไม่รู้จัก '{}'".into(),
    );


    m.insert(
        "secops.firewall_policy_usage".into(),
        "วิธีใช้: firewall policy allow | firewall policy block".into(),
    );

    m.insert(
        "secops.firewall_add_usage".into(),
        "วิธีใช้: firewall add <port> [tcp|udp] [allow|block]".into(),
    );

    m.insert(
        "secops.firewall_remove_usage".into(),
        "วิธีใช้: firewall remove <port> [tcp|udp]".into(),
    );

    m.insert(
        "secops.admin_required".into(),
        "การกระทำนี้ต้องใช้สิทธิ์ผู้ดูแลระบบหรือ root เรียก ntc แบบยกระดับสิทธิ์ (Run as administrator / sudo) แล้วลองใหม่".into(),
    );

    m.insert(
        "secops.linux_ufw_missing".into(),
        "ไม่พบเครื่องมือไฟร์วอลล์ที่รองรับ: ติดตั้ง ufw, firewalld, nftables หรือ iptables".into(),
    );

    m.insert(
        "secops.firewall_linux_service_unavailable".into(),
        "การกระทำไฟร์วอลล์นี้ต้องใช้ firewalld หรือ ufw บนลินุกซ์".into(),
    );

    m.insert(
        "secops.not_supported".into(),
        "แพลตฟอร์มนี้ไม่รองรับการกระทำนี้".into(),
    );

    m.insert(
        "secops.macos_rules".into(),
        "กฎพอร์ตของ macOS จัดการโดย pf ที่นี่ secops จัดการเฉพาะไฟร์วอลล์แอปพลิเคชัน".into(),
    );

    m.insert(
        "secops.audit_admin_hint".into(),
        "เรียก ntc ในฐานะผู้ดูแลระบบเพื่ออ่านบันทึกความปลอดภัยของ Windows".into(),
    );

    m.insert(
        "secops.audit_unavailable".into(),
        "ไม่พบบันทึกการตรวจสอบที่อ่านได้ ลอง journalctl (systemd) หรือเรียกด้วย root".into(),
    );

    m.insert(
        "secops.admin_hint_users".into(),
        "เรียก ntc แบบยกระดับสิทธิ์เพื่อดูรายชื่อบัญชีทั้งหมดและประวัติการเข้าสู่ระบบ".into(),
    );
}

use std::collections::HashMap;

pub(crate) fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.user.admin_only".into(),
        "คำสั่ง user จัดการบัญชีผู้ใช้ของระบบปฏิบัติการ และต้องรันด้วยสิทธิ์ root หรือ Administrator".into(),
    );
    m.insert(
        "cmd.user.cancel_create".into(),
        "ยกเลิก - ผู้ใช้ '{}' ไม่ถูกสร้าง".into(),
    );
    m.insert(
        "cmd.user.cancel_delete".into(),
        "ยกเลิก - ผู้ใช้ '{}' ไม่ถูกลบ".into(),
    );
    m.insert("cmd.user.col_home".into(), "โฮม".into());
    m.insert("cmd.user.col_last_login".into(), "เข้าสู่ระบบล่าสุด".into());
    m.insert("cmd.user.col_locked".into(), "ล็อก".into());
    m.insert("cmd.user.col_sudo".into(), "SUDO".into());
    m.insert("cmd.user.col_uid".into(), "UID".into());
    m.insert("cmd.user.col_user".into(), "ชื่อผู้ใช้".into());
    m.insert(
        "cmd.user.confirm_no_password".into(),
        "ยืนยันสร้างผู้ใช้ '{}' โดยไม่มีรหัสผ่านหรือไม่?".into(),
    );
    m.insert("cmd.user.confirm_delete".into(), "ลบผู้ใช้ '{}' หรือไม่?".into());
    m.insert("cmd.user.created_named".into(), "สร้างผู้ใช้ '{}' แล้ว".into());
    m.insert("cmd.user.deleted".into(), "ลบผู้ใช้ '{}' แล้ว".into());
    m.insert(
        "cmd.user.exists".into(),
        "มีผู้ใช้ '{}' อยู่แล้ว - ไม่ได้สร้างใหม่".into(),
    );
    m.insert(
        "cmd.user.invalid_name".into(),
        "'{}' ไม่ใช่ชื่อผู้ใช้ที่ระบบนี้ยอมรับ".into(),
    );
    m.insert(
        "cmd.user.invalid_password".into(),
        "รหัสผ่านต้องมี 1-128 ตัวอักษรและไม่มีอักขระควบคุม - ผู้ใช้ '{}' ไม่ถูกสร้าง".into(),
    );
    m.insert("cmd.user.io".into(), "เกิดข้อผิดพลาดกับที่เก็บผู้ใช้: {}".into());
    m.insert(
        "cmd.user.legacy_notice".into(),
        "พบบัญชี ntc แบบเก่า - รัน 'user migrate' เพื่อสร้างเป็นบัญชี OS".into(),
    );
    m.insert("cmd.user.list_empty".into(), "ไม่พบบัญชีผู้ใช้".into());
    m.insert(
        "cmd.user.locked".into(),
        "ผู้ใช้ '{}' ถูกล็อก - ปลดล็อกด้วย 'user lock {} off'".into(),
    );
    m.insert(
        "cmd.user.login_cancelled".into(),
        "ยกเลิกการเข้าสู่ระบบ - ไม่ได้อ่านรหัสผ่านของ '{}'".into(),
    );
    m.insert(
        "cmd.user.login_needs_root".into(),
        "เฉพาะ root เท่านั้นที่ตรวจรหัสผ่านของบัญชีอื่นได้ - รัน ntc ด้วยสิทธิ์ root หรือเข้าสู่ระบบด้วยบัญชีนั้นเอง".into(),
    );
    m.insert(
        "cmd.user.logged_in".into(),
        "ตรวจสอบรหัสผ่านของผู้ใช้ '{}' ถูกต้องแล้ว".into(),
    );
    m.insert("cmd.user.lock_off".into(), "ปลดล็อกผู้ใช้ '{}' แล้ว".into());
    m.insert("cmd.user.lock_on".into(), "ล็อกผู้ใช้ '{}' แล้ว".into());
    m.insert(
        "cmd.user.migrate_archived".into(),
        "ย้ายไฟล์บัญชีเก่าไปที่ {} แล้ว".into(),
    );
    m.insert("cmd.user.migrate_created".into(), "ย้ายผู้ใช้ '{}' แล้ว".into());
    m.insert(
        "cmd.user.migrate_empty".into(),
        "ไม่มีบัญชี ntc แบบเก่าที่ต้องย้าย".into(),
    );
    m.insert(
        "cmd.user.migrate_exists".into(),
        "มีผู้ใช้ '{}' อยู่แล้ว - ข้าม".into(),
    );
    m.insert(
        "cmd.user.migrate_local".into(),
        "การย้ายบัญชีต้องใช้แบ็กเอนด์บัญชี OS (ปิด NTC_USER_BACKEND=local)".into(),
    );
    m.insert(
        "cmd.user.migrate_summary".into(),
        "การย้ายเสร็จสิ้น: สร้าง {} รายการ, ล้มเหลว {} รายการ".into(),
    );
    m.insert("cmd.user.migrate_would".into(), "จะสร้างผู้ใช้ '{}'".into());
    m.insert(
        "cmd.user.name_required".into(),
        "ไม่ได้ระบุชื่อผู้ใช้ - วิธีใช้: user {}".into(),
    );
    m.insert("cmd.user.never".into(), "ไม่เคย".into());
    m.insert(
        "cmd.user.no_password_account".into(),
        "ผู้ใช้ '{}' ไม่มีรหัสผ่าน - ตั้งรหัสผ่านก่อนเข้าสู่ระบบ".into(),
    );
    m.insert(
        "cmd.user.no_password_hint".into(),
        "ยังไม่มีรหัสผ่านสำหรับ '{}' - การเข้าสู่ระบบและการปลดล็อกจะถูกบล็อกจนกว่าจะตั้งรหัสผ่าน".into(),
    );
    m.insert(
        "cmd.user.no_password_warning".into(),
        "ไม่ได้ระบุรหัสผ่าน - บัญชี '{}' จะไม่มีรหัสผ่านและเข้าสู่ระบบไม่ได้จนกว่าจะตั้งรหัสผ่าน".into(),
    );

    m.insert("cmd.user.not_found".into(), "ไม่พบผู้ใช้ '{}'".into());
    m.insert("cmd.user.off".into(), "ปิด".into());
    m.insert("cmd.user.on".into(), "เปิด".into());
    m.insert(
        "cmd.user.password_empty".into(),
        "รหัสผ่านว่างไม่ได้ - ผู้ใช้ '{}' ไม่ถูกสร้าง".into(),
    );
    m.insert(
        "cmd.user.password_mismatch".into(),
        "รหัสผ่านไม่ตรงกัน - ผู้ใช้ '{}' ไม่ถูกสร้าง".into(),
    );
    m.insert("cmd.user.password_prompt".into(), "รหัสผ่าน: ".into());
    m.insert(
        "cmd.user.permission_denied".into(),
        "สิทธิ์ไม่เพียงพอ - รัน ntc ด้วยสิทธิ์ root หรือ Administrator".into(),
    );
    m.insert(
        "cmd.user.purge_warning".into(),
        "การดำเนินการนี้จะลบโฮมไดเรกทอรีของ '{}' ด้วย".into(),
    );
    m.insert("cmd.user.retype_prompt".into(), "รหัสผ่านอีกครั้ง: ".into());
    m.insert(
        "cmd.user.state_invalid".into(),
        "'{}' ไม่ใช่สถานะ - ใช้ on หรือ off".into(),
    );
    m.insert(
        "cmd.user.state_required".into(),
        "ไม่ได้ระบุ on|off - วิธีใช้: user {}".into(),
    );
    m.insert(
        "cmd.user.sudo_off".into(),
        "ปิดสิทธิ์ sudo ของผู้ใช้ '{}' แล้ว".into(),
    );
    m.insert(
        "cmd.user.sudo_on".into(),
        "เปิดสิทธิ์ sudo ของผู้ใช้ '{}' แล้ว".into(),
    );
    m.insert(
        "cmd.user.unknown_subcommand".into(),
        "ไม่รู้จักคำสั่งย่อย '{}' ของ user".into(),
    );
    m.insert(
        "cmd.user.unsupported".into(),
        "ระบบนี้ไม่สามารถจัดการบัญชี OS ได้: {}".into(),
    );
    m.insert(
        "cmd.user.backend_error".into(),
        "ดำเนินการกับบัญชีล้มเหลว: {}".into(),
    );
    m.insert(
        "cmd.user.wrong_password".into(),
        "รหัสผ่านไม่ถูกต้องสำหรับผู้ใช้ '{}'".into(),
    );
}

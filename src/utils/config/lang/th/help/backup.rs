use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.backup.clear".into(),
        "backup clear ## ลบข้อมูลสำรองทั้งหมด (ถามยืนยัน)".into(),
    );

    m.insert(
        "help.backup.clear_force".into(),
        "backup clear --force ## ลบข้อมูลสำรองทั้งหมด (ไม่ถาม)".into(),
    );

    m.insert(
        "help.backup.create".into(),
        "backup create ## สร้างข้อมูลสำรองของโปรเจกต์ปัจจุบัน".into(),
    );

    m.insert(
        "help.backup.diff".into(),
        "backup diff [num] ## เปรียบเทียบโปรเจกต์ปัจจุบันกับข้อมูลสำรอง".into(),
    );

    m.insert(
        "help.backup.example1".into(),
        "backup create ## สร้างข้อมูลสำรองใหม่".into(),
    );

    m.insert(
        "help.backup.example2".into(),
        "backup list ## แสดงข้อมูลสำรองทั้งหมด".into(),
    );

    m.insert(
        "help.backup.example3".into(),
        "backup restore 1 ## คืนค่าข้อมูลสำรอง #1".into(),
    );

    m.insert(
        "help.backup.example4".into(),
        "backup diff 1 ## เปรียบเทียบกับข้อมูลสำรอง #1".into(),
    );

    m.insert(
        "help.backup.list".into(),
        "backup list ## แสดงข้อมูลสำรองทั้งหมด".into(),
    );

    m.insert(
        "help.backup.recreate".into(),
        "backup recreate ## ล้างทั้งหมด + เลิกทำ + สร้างข้อมูลสำรองใหม่".into(),
    );

    m.insert(
        "help.backup.restore".into(),
        "backup restore [num] ## คืนค่าข้อมูลสำรอง (แบบโต้ตอบถ้าไม่มี num)".into(),
    );

    m.insert(
        "help.backup.restore_choose".into(),
        "backup restore --choose ## เลือกข้อมูลสำรองจากเมนูแบบโต้ตอบ".into(),
    );

    m.insert(
        "help.backup.restore_deleted".into(),
        "backup restore --deleted ## คืนค่าเฉพาะไฟล์ที่ถูกลบ".into(),
    );

    m.insert("help.backup.title".into(), "คำสั่ง BACKUP:".into());

    m.insert(
        "help.backup.undo".into(),
        "backup undo ## เลิกทำการคืนค่าครั้งล่าสุด".into(),
    );

    m.insert(
        "help.backup.undo_cls".into(),
        "backup undo --cls ## ล้างประวัติการเลิกทำ (ถามยืนยัน)".into(),
    );

    m.insert(
        "help.backup.undo_force".into(),
        "backup undo --force ## ล้างประวัติการเลิกทำ (ไม่ถาม)".into(),
    );
    m.insert("help.backup.note".into(), "restore [num] ใช้การสำรองข้อมูลล่าสุดเมื่อไม่ระบุหมายเลข; undo ย้อนกลับผ่านการกู้คืน; --force ข้ามการยืนยัน; recreate เริ่มต้นใหม่แบบสะอาด.".into());
    m.insert("help.backup.example5".into(), "backup restore --choose ## เลือกข้อมูลสำรองจากเมนู".into());
    m.insert("help.backup.example6".into(), "backup restore --deleted ## กู้คืนเฉพาะไฟล์ที่ถูกลบ".into());
    m.insert("help.backup.example7".into(), "backup undo ## เลิกทำการคืนค่าครั้งล่าสุด".into());
    m.insert("help.backup.example8".into(), "backup undo --cls ## ล้างประวัติการเลิกทำ (ขอการยืนยัน)".into());
    m.insert("help.backup.example9".into(), "backup clear --force ## ลบข้อมูลสำรองทั้งหมดโดยไม่ต้องถาม".into());
    m.insert("help.backup.example10".into(), "backup recreate ## ล้างข้อมูลสำรอง ล้างข้อมูลเลิกทำ สร้างข้อมูลสำรองใหม่".into());
}

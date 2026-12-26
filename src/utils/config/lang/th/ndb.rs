use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("ndb.banner".into(), "ndb {} - ฐานข้อมูล NTC shell".into());

    m.insert("ndb.cwd_line".into(), "ไดเรกทอรีปัจจุบัน: {}".into());

    m.insert(
        "ndb.no_db_files".into(),
        "ไม่พบไฟล์ .db ในไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "ndb.no_db_files_hint".into(),
        "วางไฟล์ฐานข้อมูลที่นี่ หรือ cd ไปยังโฟลเดอร์ที่มีไฟล์ฐานข้อมูล".into(),
    );

    m.insert("ndb.db_files_header".into(), "ฐานข้อมูลที่ใช้ได้ ({}):".into());

    m.insert("ndb.tables_count".into(), "{} ตาราง".into());

    m.insert("ndb.not_a_db".into(), "ไม่ใช่ฐานข้อมูล".into());

    m.insert("ndb.pick_db".into(), "เลือกฐานข้อมูลที่จะเปิด".into());

    m.insert("ndb.pick_table".into(), "เลือกตารางที่จะแสดง".into());

    m.insert("ndb.pick_prompt".into(), "ป้อนหมายเลข (1-{}) หรือ 0: ".into());

    m.insert("ndb.open_failed".into(), "เปิด '{}' ไม่สำเร็จ: {}".into());

    m.insert(
        "ndb.opened".into(),
        "เปิดฐานข้อมูลแล้ว: {} (อ่านอย่างเดียว)".into(),
    );

    m.insert(
        "ndb.hint_next".into(),
        "ใช้ 'tables', 'viewf', 'tablef <ตาราง>', 'schema <ตาราง>', 'sql <คิวรี>', 'exit'".into(),
    );

    m.insert("ndb.no_tables".into(), "ฐานข้อมูลนี้ไม่มีตาราง".into());

    m.insert("ndb.query_failed".into(), "คิวรีล้มเหลว: {}".into());

    m.insert("ndb.unknown_cmd".into(), "ไม่รู้จักคำสั่ง ndb: '{}'".into());

    m.insert(
        "ndb.hint_help".into(),
        "พิมพ์ 'help' เพื่อดูคำสั่ง ndb ทั้งหมด".into(),
    );

    m.insert(
        "ndb.interface_usage".into(),
        "การใช้งาน: interface <file.db | url>  (หรือ 'view' เพื่อแสดงฐานข้อมูล)".into(),
    );

    m.insert(
        "ndb.sql_needs_db".into(),
        "เปิดฐานข้อมูลก่อน: interface <file.db>".into(),
    );

    m.insert(
        "ndb.sql_usage".into(),
        "การใช้งาน: sql <คิวรี>   เช่น sql SELECT * FROM users".into(),
    );

    m.insert(
        "ndb.sql_blocked".into(),
        "ndb เป็นแบบอ่านอย่างเดียว: อนุญาตเฉพาะ SELECT, PRAGMA, EXPLAIN, WITH และ VALUES".into(),
    );

    m.insert("ndb.sql_error".into(), "ข้อผิดพลาด SQL: {}".into());

    m.insert("ndb.table_not_found".into(), "ไม่พบตาราง: {}".into());

    m.insert("ndb.schema_header".into(), "โครงสร้างของ '{}':".into());

    m.insert("ndb.schema_usage".into(), "การใช้งาน: schema <ตาราง>".into());

    m.insert("ndb.showing_table".into(), "ตาราง: {} (อ่านอย่างเดียว)".into());

    m.insert(
        "ndb.editor_fail".into(),
        "สร้างตัวแก้ไขบรรทัดไม่สำเร็จ: {}".into(),
    );

    m.insert(
        "ndb.start_hint".into(),
        "พิมพ์ 'help' เพื่อดูคำสั่ง, 'exit' เพื่อกลับไปยัง ntc shell".into(),
    );

    m.insert("ndb.closed_db".into(), "ปิดฐานข้อมูลแล้ว".into());

    m.insert("ndb.bye".into(), "ออกจาก ndb shell แล้ว".into());

    m.insert(
        "ndb.no_args".into(),
        "การใช้งาน: ndb [spec]   (spec: ไฟล์ .db หรือ URL บน localhost; เปิด ndb shell)".into(),
    );

    m.insert("ndb.null".into(), "NULL".into());

    m.insert("ndb.kind_view".into(), "วิว".into());

    m.insert("ndb.kind_table".into(), "ตาราง".into());

    m.insert("ndb.columns_count".into(), "{} คอลัมน์".into());

    m.insert("ndb.rows_count".into(), "{} แถว".into());

    m.insert("ndb.rows_empty".into(), "0 แถว".into());

    m.insert("ndb.rows_shown".into(), "แสดง {} แถว".into());

    m.insert(
        "ndb.rows_truncated".into(),
        "แสดงเฉพาะ {} แถวแรก - ใช้ --all หรือ -l <n> เพื่อดูเพิ่ม".into(),
    );

    m.insert("ndb.no_columns".into(), "คำสั่งนี้ไม่คืนค่าคอลัมน์".into());

    m.insert("ndb.col_name".into(), "ชื่อ".into());

    m.insert("ndb.col_kind".into(), "ชนิด".into());

    m.insert("ndb.col_columns".into(), "คอลัมน์".into());

    m.insert("ndb.col_rows".into(), "แถว".into());

    m.insert("ndb.col_type".into(), "ประเภท".into());

    m.insert("ndb.col_constraints".into(), "ข้อกำหนด".into());

    m.insert(
        "ndb.help_root_title".into(),
        "NDB - DATABASE SHELL (ยังไม่เปิดฐานข้อมูล):".into(),
    );

    m.insert(
        "ndb.help_root_help".into(),
        "help | h | ?               แสดงรายการคำสั่งนี้".into(),
    );

    m.insert(
        "ndb.help_root_view".into(),
        "view | ls                  แสดงไฟล์ .db ในไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "ndb.help_root_interface".into(),
        "interface <file.db | url> เปิดไฟล์ .db หรือเซิร์ฟเวอร์ localhost (อ่านอย่างเดียว; พรอมป์กลายเป็น ndb [ชื่อ]>)".into(),
    );

    m.insert(
        "ndb.help_root_sql".into(),
        "sql                        ใช้ได้หลังเปิดฐานข้อมูล (interface ก่อน)".into(),
    );

    m.insert(
        "ndb.help_root_er".into(),
        "er | gener                 สร้างแผนภาพ ER เป็น HTML (interface ก่อน)".into(),
    );

    m.insert(
        "ndb.help_root_clear".into(),
        "clear | cls                ล้างจอและแสดงฐานข้อมูลอีกครั้ง".into(),
    );

    m.insert(
        "ndb.help_root_exit".into(),
        "exit | q                   กลับไปยัง ntc shell".into(),
    );

    m.insert(
        "ndb.help_db_title".into(),
        "NDB - DATABASE SHELL (อ่านอย่างเดียว):".into(),
    );

    m.insert(
        "ndb.help_db_help".into(),
        "help | h | ?               แสดงรายการคำสั่งนี้".into(),
    );

    m.insert(
        "ndb.help_db_viewf".into(),
        "viewf | v                  แสดงโครงสร้าง (ตาราง + คอลัมน์)".into(),
    );

    m.insert(
        "ndb.help_db_tables".into(),
        "tables [pattern]          แสดงชื่อตารางและวิว (กรองได้)".into(),
    );

    m.insert(
        "ndb.help_db_tablef".into(),
        "tablef <table>             แสดงแถวของตาราง (เหมือน txtf)".into(),
    );

    m.insert(
        "ndb.help_db_schema".into(),
        "schema <table>             แสดง CREATE SQL, คอลัมน์, ดัชนี, คีย์".into(),
    );

    m.insert(
        "ndb.help_db_sql".into(),
        "sql <query>                ทำคิวรีแบบอ่านอย่างเดียว (-l N, --all)".into(),
    );

    m.insert(
        "ndb.help_db_write".into(),
        "write YES <stmt>           ทำการเขียนหนึ่งคำสั่ง (INSERT/UPDATE/DELETE, ต้อง edit on)".into(),
    );

    m.insert(
        "ndb.help_db_edit".into(),
        "edit on|off               อนุญาตหรือบล็อกการเขียนฐานข้อมูลนี้".into(),
    );

    m.insert(
        "ndb.help_db_backup".into(),
        "backup                     คัดลอกไฟล์ .db ไว้ข้างๆ".into(),
    );

    m.insert(
        "ndb.help_db_more".into(),
        "more | next              แสดงหน้าถัดไปของคิวรีล่าสุด".into(),
    );

    m.insert(
        "ndb.help_db_indexes".into(),
        "indexes [table]          แสดงดัชนี (ทั้งหมดหรือเฉพาะตาราง)".into(),
    );

    m.insert(
        "ndb.help_db_info".into(),
        "info                     แสดงไฟล์ เอนจิน และจำนวนออบเจกต์".into(),
    );

    m.insert(
        "ndb.help_db_er".into(),
        "er | gener | generate     สร้างแผนภาพ ER ของฐานข้อมูลนี้เป็น HTML".into(),
    );

    m.insert(
        "ndb.help_db_interface".into(),
        "interface <file.db | url> เปลี่ยนไปไฟล์ .db หรือเซิร์ฟเวอร์ localhost อื่น".into(),
    );

    m.insert("ndb.info_title".into(), "ข้อมูลฐานข้อมูล: {}".into());

    m.insert("ndb.col_property".into(), "คุณสมบัติ".into());

    m.insert("ndb.col_value".into(), "ค่า".into());

    m.insert("ndb.info_file".into(), "ไฟล์".into());

    m.insert("ndb.info_size".into(), "ขนาด".into());

    m.insert("ndb.info_sqlite".into(), "SQLite".into());

    m.insert("ndb.info_engine".into(), "เอนจิน".into());

    m.insert(
        "ndb.help_connect".into(),
        "connect <url>             เปิด MySQL (3306), SQL Server (1433), Oracle (1521), PostgreSQL (5432) หรือ Db2 (50000) บน localhost; ชื่อฐานข้อมูล/บริการไม่บังคับ".into(),
    );

    m.insert("ndb.info_page".into(), "ขนาดหน้า".into());

    m.insert("ndb.info_pages".into(), "จำนวนหน้า".into());

    m.insert("ndb.info_tables".into(), "ตาราง".into());

    m.insert("ndb.info_views".into(), "วิว".into());

    m.insert("ndb.info_indexes".into(), "ดัชนี".into());

    m.insert("ndb.info_triggers".into(), "ทริกเกอร์".into());

    m.insert("ndb.indexes_title".into(), "ดัชนี ({}):".into());

    m.insert("ndb.no_indexes".into(), "ไม่พบดัชนี".into());

    m.insert("ndb.col_table".into(), "ตาราง".into());

    m.insert("ndb.col_unique".into(), "ยูนีก".into());

    m.insert("ndb.col_from".into(), "จาก".into());

    m.insert("ndb.col_to".into(), "อ้างถึง".into());

    m.insert("ndb.fkeys_title".into(), "คีย์นอก:".into());

    m.insert("ndb.triggers_title".into(), "ทริกเกอร์:".into());

    m.insert("ndb.query_time".into(), "คิวรีใช้เวลา {} ms".into());

    m.insert("ndb.more_empty".into(), "ไม่มีแถวเพิ่มเติม".into());

    m.insert(
        "ndb.no_query_yet".into(),
        "ทำ 'sql <query>' หรือ 'tablef <table>' ก่อน แล้วค่อย 'more'".into(),
    );

    m.insert(
        "ndb.multiline_hint".into(),
        "ป้อน SQL ลงท้ายด้วย ';' (Ctrl-C เพื่อยกเลิก):".into(),
    );

    m.insert("ndb.yes".into(), "ใช่".into());

    m.insert("ndb.no".into(), "ไม่".into());

    m.insert(
        "ndb.help_db_clear".into(),
        "clear | cls                ล้างจอและแสดงตารางอีกครั้ง".into(),
    );

    m.insert(
        "ndb.help_db_exit".into(),
        "exit | q                   ปิดฐานข้อมูล กลับไป ndb [cwd]>".into(),
    );

    m.insert(
        "ndb.help_dbal".into(),
        "dbal                        จัดการคิวรีที่บันทึกไว้ (db alias)".into(),
    );

    m.insert(
        "ndb.dbal_title".into(),
        "DBAL - นามแฝงฐานข้อมูล (คิวรีอ่านอย่างเดียวที่บันทึกไว้):".into(),
    );

    m.insert(
        "ndb.dbal_add".into(),
        "dbal add <ชื่อ> \"<SELECT ...>\"   บันทึกคิวรี".into(),
    );

    m.insert(
        "ndb.dbal_edit".into(),
        "dbal edit <ชื่อ> \"<SELECT ...>\"  อัปเดตคิวรีที่บันทึกไว้".into(),
    );

    m.insert(
        "ndb.dbal_rnm".into(),
        "dbal rnm <เก่า> to <ใหม่>        เปลี่ยนชื่อ alias".into(),
    );

    m.insert(
        "ndb.dbal_rm".into(),
        "dbal rm <ชื่อ>                ลบ alias".into(),
    );

    m.insert(
        "ndb.dbal_info".into(),
        "dbal info <ชื่อ>              แสดงเนื้อหา alias".into(),
    );

    m.insert(
        "ndb.dbal_list".into(),
        "dbal list                   แสดงคิวรีที่บันทึกไว้".into(),
    );

    m.insert(
        "ndb.dbal_run".into(),
        "dbal run <ชื่อ> [args] [-l N|--all]  ทำคิวรีที่บันทึกไว้ ($params)".into(),
    );

    m.insert(
        "ndb.dbal_cls".into(),
        "dbal cls --force             ลบ alias ทั้งหมด".into(),
    );

    m.insert(
        "ndb.dbal_exec".into(),
        "<ชื่อ>                        ทำคิวรีที่บันทึกไว้โดยตรง".into(),
    );

    m.insert("ndb.dbal_note".into(), "alias เก็บเฉพาะคิวรีอ่านอย่างเดียว; การเขียนถูกปฏิเสธ พิมพ์ชื่อ alias เพื่อทำ ค่าแทนที่ตามตัวอักษร — ใส่เครื่องหมายคำพูดสำหรับสตริงเอง: dbal run q \"'2026-01-01'\"".into());

    m.insert("ndb.dbal_hint_note".into(), "การเติมข้อความ: dbal add q \"SELECT * FROM $t WHERE id = $id\" #t --hint-table #id --hint-table-col-name [table] ใช้ได้เฉพาะ --hint-table และ --hint-table-col-name ที่นี่ ซึ่ง hinter ของ ndb จะแก้ไขโดยอิงจากฐานข้อมูลที่เปิดอยู่".into());

    m.insert("ndb.dbal_hints".into(), "คำใบ้: {}".into());

    m.insert(
        "ndb.dbal_bad_hint".into(),
        "คำใบ้พารามิเตอร์ไม่ถูกต้อง ({}) ใช้ #param --hint-table หรือ #param --hint-table-col-name [table]"
            .into(),
    );

    m.insert("ndb.dbal_params".into(), "พารามิเตอร์: {}".into());

    m.insert("ndb.dbal_missing_args".into(), "ขาดค่าพารามิเตอร์: {}".into());

    m.insert(
        "ndb.dbal_single_only".into(),
        "dbal alias เก็บได้ทีละคำสั่ง — ใช้ && เพื่อทำหลายคำสั่ง".into(),
    );

    m.insert(
        "ndb.dbal_add_usage".into(),
        "วิธีใช้: dbal add <ชื่อ> \"<SELECT ...>\"".into(),
    );

    m.insert(
        "ndb.dbal_edit_usage".into(),
        "วิธีใช้: dbal edit <ชื่อ> \"<SELECT ...>\"".into(),
    );

    m.insert(
        "ndb.dbal_rnm_usage".into(),
        "วิธีใช้: dbal rnm <เก่า> to <ใหม่>".into(),
    );

    m.insert("ndb.dbal_rm_usage".into(), "วิธีใช้: dbal rm <ชื่อ>".into());

    m.insert("ndb.dbal_info_usage".into(), "วิธีใช้: dbal info <ชื่อ>".into());

    m.insert(
        "ndb.dbal_run_usage".into(),
        "วิธีใช้: dbal run <ชื่อ> [-l N | --all]".into(),
    );

    m.insert(
        "ndb.dbal_cls_usage".into(),
        "วิธีใช้: dbal cls --force (ลบ db alias ทั้งหมด)".into(),
    );

    m.insert("ndb.dbal_added".into(), "เพิ่ม alias '{}' แล้ว ({})".into());

    m.insert("ndb.dbal_updated".into(), "อัปเดต alias '{}' แล้ว".into());

    m.insert("ndb.dbal_removed".into(), "ลบ alias '{}' แล้ว".into());

    m.insert(
        "ndb.dbal_renamed".into(),
        "เปลี่ยนชื่อ '{}' เป็น '{}' แล้ว".into(),
    );

    m.insert(
        "ndb.dbal_cleared".into(),
        "ล้าง db alias {} รายการแล้ว ({})".into(),
    );

    m.insert("ndb.dbal_not_found".into(), "ไม่พบ alias '{}'".into());

    m.insert(
        "ndb.dbal_invalid_name".into(),
        "ชื่อ alias ไม่ถูกต้อง: '{}'".into(),
    );

    m.insert(
        "ndb.dbal_name_rules".into(),
        "ชื่อต้องไม่ใช่คำสั่ง ndb และต้องไม่มีช่องว่างหรือเครื่องหมายคำพูด".into(),
    );

    m.insert(
        "ndb.dbal_blocked".into(),
        "dbal เก็บเฉพาะคิวรีอ่านอย่างเดียว: อนุญาตเฉพาะ SELECT, PRAGMA, EXPLAIN, WITH และ VALUES".into(),
    );

    m.insert(
        "ndb.dbal_unknown_sub".into(),
        "คำสั่ง dbal ไม่รู้จัก: '{}'".into(),
    );

    m.insert(
        "ndb.dbal_no_aliases".into(),
        "ยังไม่มี db alias เพิ่มเลย: dbal add <ชื่อ> \"<SELECT ...>\"".into(),
    );

    m.insert("ndb.dbal_scope_local".into(), "โลคัล".into());

    m.insert("ndb.dbal_scope_global".into(), "โกลบอล".into());

    m.insert("ndb.col_sql".into(), "SQL".into());

    m.insert(
        "ndb.help_note".into(),
        "ฐานข้อมูลในเครื่องเปิดแบบอ่านอย่างเดียว (edit on เปิดการเขียน); การเชื่อมต่อระยะไกลเป็นอ่านอย่างเดียวเสมอ".into(),
    );

    m.insert(
        "ndb.help_readonly".into(),
        "อ่านอย่างเดียว: ทำเฉพาะ SELECT, PRAGMA, EXPLAIN, WITH และ VALUES".into(),
    );

    m.insert(
        "ndb.help_limit".into(),
        "จำกัดแถว: ค่าเริ่มต้น 50 (-l <n> เพื่อเปลี่ยน, --all สำหรับทุกแถว)".into(),
    );

    m.insert(
        "ndb.edit_on".into(),
        "เปิดโหมดแก้ไขสำหรับ {} แล้ว (เขียนได้)".into(),
    );

    m.insert(
        "ndb.edit_warn".into(),
        "การเขียนต้องยืนยันชัดเจน: write YES <INSERT|UPDATE|DELETE|REPLACE ...>".into(),
    );

    m.insert("ndb.edit_failed".into(), "เปิดโหมดแก้ไขไม่สำเร็จ: {}".into());

    m.insert("ndb.edit_off".into(), "ปิดโหมดแก้ไขแล้ว (อ่านอย่างเดียว)".into());

    m.insert("ndb.edit_status".into(), "โหมดแก้ไข: {}".into());

    m.insert("ndb.edit_state_on".into(), "เปิด".into());

    m.insert("ndb.edit_state_off".into(), "ปิด".into());

    m.insert("ndb.edit_usage".into(), "วิธีใช้: edit on|off".into());

    m.insert(
        "ndb.write_needs_edit".into(),
        "การเขียนถูกปิดอยู่: ทำ `edit on` ก่อน".into(),
    );

    m.insert(
        "ndb.write_usage".into(),
        "วิธีใช้: write YES <INSERT|UPDATE|DELETE|REPLACE ...>".into(),
    );

    m.insert(
        "ndb.write_blocked".into(),
        "`write` อนุญาตเฉพาะ INSERT, UPDATE, DELETE และ REPLACE".into(),
    );

    m.insert("ndb.write_confirm".into(), "กำลังจะทำ: {}".into());

    m.insert(
        "ndb.write_confirm_hint".into(),
        "ทำซ้ำพร้อม YES เพื่อยืนยัน: write YES <คำสั่ง>".into(),
    );

    m.insert("ndb.write_done".into(), "เขียนสำเร็จ: กระทบ {} แถว".into());

    m.insert("ndb.write_failed".into(), "เขียนไม่สำเร็จ: {}".into());

    m.insert("ndb.backup_done".into(), "บันทึกสำรองแล้ว: {}".into());

    m.insert("ndb.backup_failed".into(), "สำรองไม่สำเร็จ: {}".into());

    m.insert("ndb.er_saved".into(), "บันทึกแผนภาพ ER แล้ว: {}".into());

    m.insert("ndb.er_failed".into(), "สร้างแผนภาพ ER ไม่สำเร็จ: {}".into());

    m.insert(
        "ndb.er_needs_db".into(),
        "เปิดฐานข้อมูลก่อน: interface <file.db>".into(),
    );
}

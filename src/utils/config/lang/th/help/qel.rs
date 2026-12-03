use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qel.title".into(), "คำสั่ง QEL:".into());

    m.insert(
        "help.qel.usage".into(),
        "qel 'PATTERN { ACTION }' [ไฟล์...] ## Query Eco Line: ประมวลผลบันทึกและฟิลด์แบบ awk".into(),
    );

    m.insert(
        "help.qel.section.syntax".into(),
        "ไวยากรณ์: pattern { action }; BEGIN/END; $0, $1..$NF; FS, OFS, ORS, RS; next, nextfile, exit".into(),
    );
    m.insert(
        "help.qel.section.fields".into(),
        "เชื่อมสตริงด้วย .. อาร์เรย์เรียงตามลำดับการเพิ่ม; --hash-order ใช้ลำดับแฮช".into(),
    );
    m.insert(
        "help.qel.section.flags".into(),
        "อินพุต: --csv, --tsv, --json, --json-lines, --header. โหมด: --awk, --allow-system, --hash-order.".into(),
    );
    m.insert(
        "help.qel.section.functions".into(),
        "ฟังก์ชัน: length substr index split match sub gsub sprintf int sqrt exp log sin cos atan2"
            .into(),
    );

    m.insert(
        "help.qel.example1".into(),
        "qel '{ print $1, $3 }' data.txt ## พิมพ์ฟิลด์ที่เลือก".into(),
    );
    m.insert(
        "help.qel.example2".into(),
        "gs TODO | qel '/urgent/ { count++ } END { print count }' ## นับในไปป์ไลน์".into(),
    );
    m.insert(
        "help.qel.example3".into(),
        "qel --csv --header '{ total += $price } END { print total }' sales.csv ## รวมตามชื่อคอลัมน์"
            .into(),
    );
    m.insert(
        "help.qel.example4".into(),
        "qel --json-lines '{ print $name }' events.jsonl ## JSON หนึ่งอ็อบเจ็กต์ต่อบรรทัด".into(),
    );

    m.insert(
        "help.context.qel.program".into(),
        "qel: ระบุโปรแกรม เช่น '{ print $1 }' หรือใช้ -f <ไฟล์>.".into(),
    );
    m.insert(
        "help.context.qel.separator".into(),
        "qel: ตัวคั่นฟิลด์ถัดไป เช่น -F ,.".into(),
    );
    m.insert(
        "help.context.qel.variable".into(),
        "qel: การกำหนดค่าถัดไปในรูปแบบ name=value เช่น -v limit=10.".into(),
    );
    m.insert(
        "help.context.qel.program_file".into(),
        "qel: เส้นทางไฟล์โปรแกรมถัดไป.".into(),
    );
    m.insert(
        "help.context.qel.program_value".into(),
        "qel: ข้อความโปรแกรมถัดไป.".into(),
    );
    m.insert(
        "help.context.qel.run".into(),
        "qel: เพิ่มไฟล์อินพุตหรือส่งข้อความผ่านไปป์; ใช้ --help สำหรับคู่มือเต็ม.".into(),
    );
}

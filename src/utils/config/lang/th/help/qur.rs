use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qur.title".into(), "QUR คำสั่ง:".into());

    m.insert(
        "help.qur.usage".into(),
        "qur [glob] [-s \"pattern\"] [-rp \"new\"] [-dp] [-d <n>] [-x] [-z] [-h|-g|-w] ## ค้นหาไฟล์ (glob เริ่มต้น *.*) เลือกเนื้อหา แทนที่".into(),
    );

    m.insert(
        "help.qur.example1".into(),
        "qur *.rs -sxzg \"TODO|FIXME\" -dp ## ตรงตัว แยกตัวพิมพ์ ลงท้าย (รวมแฟล็ก)".into(),
    );

    m.insert(
        "help.context.qur.ignore_value".into(),
        "-if/-ie/-id/-i ต้องมีรายการชื่อหรือไวลด์การ์ด (เช่น \"*.log,Makefile\", \"node_modules/\")".into(),
    );

}

use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.wi.title".into(), "WI คำสั่ง:".into());

    

    
    m.insert("help.wi.usage".into(), "wi [พาธ] [-c|--cmd <คำสั่ง>] [-d|--delay <วินาที>] [-l|--log] ## ฟีดการเปลี่ยนแปลงไฟล์สด; เมื่อมี -c จะเหมือน watch: รันคำสั่งทุก N วินาที (ค่าเริ่มต้น 2), -l เขียน wi.log".into());
    m.insert("help.wi.example1".into(), "wi -c df -h -d 2 ## เหมือน `watch -n 2 df -h`: รีเฟรชเอาต์พุตทุก 2 วินาที".into());
    m.insert("help.wi.note".into(), "wi เป็นแบบสังเกตอย่างเดียว; -c รันคำสั่งในแต่ละชุดการเปลี่ยนแปลงหลังจากการหน่วงเวลา; -l ต่อท้ายเอาต์พุตไปที่ wi.log.".into());
    m.insert("help.wi.example2".into(), "wi src ## ดูโฟลเดอร์ src".into());
    m.insert("help.wi.example3".into(), "wi -c \"cargo test\" -d 2 -l ## รันการทดสอบหลังการเปลี่ยนแปลงและบันทึกเอาต์พุต".into());
    m.insert("help.wi.example4".into(), "wi -c \"df -h\" -d 2 ## รีเฟรชคำสั่งสไตล์นาฬิกา".into());
}

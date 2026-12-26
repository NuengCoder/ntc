use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qel.title".into(), "คำสั่ง QEL:".into());

    m.insert(
        "help.qel.usage".into(),
        "qel 'PATTERN { ACTION }' [ไฟล์...] ## Query Eco Line: ประมวลผลบันทึกและฟิลด์แบบ awk".into(),
    );

    m.insert(
        "help.qel.section.syntax".into(),
        "ไวยากรณ์\nqel [ตัวเลือก] 'โปรแกรม' [ไฟล์...]\nกฎ = รูปแบบ การกระทำ หรือ รูปแบบ { การกระทำ }\nบล็อก BEGIN และ END ทำงานครั้งเดียว".into(),
    );
    m.insert(
        "help.qel.section.model".into(),
        "การทำงาน\nBEGIN ทำงานก่อนอินพุตทั้งหมด\nแต่ละกฎทดสอบรูปแบบกับทุกเรกคอร์ดตามลำดับ\nEND ทำงานครั้งเดียวหลังทุกไฟล์\nไม่มีการกระทำจะพิมพ์ $0; ไม่มีรูปแบบจะทำงานกับทุกเรกคอร์ด".into(),
    );
    m.insert(
        "help.qel.section.rules".into(),
        "รูปแบบ\n/regex/ ตรงกับหนึ่งเรกคอร์ด; /start/, /end/ ตรงกับช่วง\n$1 == \"x\" และ NR > 1 เป็นนิพจน์\nnext ข้ามหนึ่งเรกคอร์ด, nextfile ข้ามหนึ่งไฟล์, exit N หยุด".into(),
    );
    m.insert(
        "help.qel.section.fields".into(),
        "ฟิลด์\n$0 คือทั้งเรกคอร์ด; $1..$NF คือฟิลด์ของมัน\nFS แยกฟิลด์ (-F , สำหรับ CSV); การตั้ง $n หรือ NF สร้าง $0 ใหม่ด้วย OFS\nเชื่อมสตริงด้วย .. ไม่ใช่ +".into(),
    );
    m.insert(
        "help.qel.section.vars".into(),
        "ตัวแปร\nNR FNR NF FILENAME: หมายเลขเรกคอร์ด, เรกคอร์ดในไฟล์, จำนวนฟิลด์, ไฟล์\nFS OFS ORS: ตัวแยกการอ่านและการแสดงผล\na[key] = v: แมปมีลำดับ, key in a, for (k in a), delete a[key]".into(),
    );
    m.insert(
        "help.qel.section.flags".into(),
        "อินพุตและโหมด\n--csv --tsv --json --json-lines: อ่านเรกคอร์ดแบบมีโครงสร้าง\n--header: แถวแรกให้ชื่อคอลัมน์ อ่านเป็น $name หรือ col(\"name\")\n--awk --hash-order --allow-system: การแปลงชนิด ลำดับ และ system()".into(),
    );
    m.insert(
        "help.qel.section.control".into(),
        "การควบคุมและเอาต์พุต\nif/else, while, do/while, for (init; test; step), break, continue\nfunction name(args) { return value }\nprint, printf, print > file, print >> file".into(),
    );
    m.insert(
        "help.qel.section.functions".into(),
        "ฟังก์ชันในตัว\nสตริง: length substr index split match sub gsub sprintf\nตัวพิมพ์และตัดช่องว่าง: tolower toupper trim ltrim rtrim\nทดสอบ: starts ends contains replace\nตัวเลข: int sqrt exp log sin cos tan atan2 rand srand\nคอลเลกชัน: keys values join sum min max\nเส้นทางและระบบ: basename dirname ext col system fflush".into(),
    );
    m.insert(
        "help.qel.section.walkthrough".into(),
        "ตัวอย่างจริง\nรันตัวอย่างที่ 3 เพื่อนับแถวและรวมไบต์ตามสถานะ\n--header เปลี่ยน $price เป็นคอลัมน์มีชื่อ\nกฎทำงานครั้งต่อแถว; END ทำงานครั้งเดียวหลังไฟล์\nn และ total คงค่าระหว่างเรกคอร์ด".into(),
    );

    m.insert(
        "help.qel.example1".into(),
        "qel '{ print $1, $3 }' data.txt ## พิมพ์ฟิลด์ที่หนึ่งและที่สามของทุกเรกคอร์ด".into(),
    );
    m.insert(
        "help.qel.example2".into(),
        "qel '/ERROR/ { print NR .. \":\" .. $0 }' app.log ## พิมพ์บรรทัดที่ตรงพร้อมหมายเลขเรกคอร์ด".into(),
    );
    m.insert(
        "help.qel.example3".into(),
        "qel --csv --header '{ count[$status]++; total_bytes[$status] += $bytes } END { for (s in count) print s, count[s], total_bytes[s] }' access.csv ## จัดกลุ่มแถวตามสถานะและรวมไบต์".into(),
    );
    m.insert(
        "help.qel.example4".into(),
        "qel --json-lines --header '$level == \"error\" { print $time, $message }' events.jsonl ## กรองอ็อบเจ็กต์ JSON; --header เปิดคีย์ของอ็อบเจ็กต์".into(),
    );
    m.insert(
        "help.qel.example5".into(),
        "gs TODO | qel '/urgent/ { count++ } END { print count + 0 }' ## นับอินพุตจากไปป์; + 0 พิมพ์ 0 แทนบรรทัดว่าง".into(),
    );
    m.insert(
        "help.qel.example6".into(),
        "qel '/BEGIN SERVICE/, /END SERVICE/ { print }' app.log ## พิมพ์ช่วงรวมระหว่างสองเครื่องหมาย".into(),
    );
    m.insert(
        "help.qel.example7".into(),
        "qel -v limit=500 '$2 > limit { slow++ } END { print slow, \"requests over\", limit, \"ms\" }' metrics.log ## ส่งค่าเกณฑ์ด้วย -v".into(),
    );
    m.insert(
        "help.qel.example8".into(),
        "qel -f report.qel sales.csv ## เก็บโปรแกรมที่ใหญ่ขึ้นในไฟล์ที่ใช้ซ้ำได้ (BEGIN, กฎ, ฟังก์ชัน และ END)".into(),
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
    m.insert("help.qel.example9".into(), "qel -F , '{ print $2 }' data.csv ## ตัวคั่นฟิลด์แบบกำหนดเอง".into());
}

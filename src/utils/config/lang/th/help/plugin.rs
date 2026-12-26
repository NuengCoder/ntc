use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.plugin.title".into(), "คำสั่ง PLUGIN:".into());

    m.insert(
        "help.plugin.usage1".into(),
        "plugin list ## แสดงปลั๊กอินที่ติดตั้ง เวอร์ชัน และสถานะ".into(),
    );
    m.insert(
        "help.plugin.usage2".into(),
        "plugin info <id> ## แสดงไฟล์แมนิเฟสต์ พาธ และสถานะความไว้ใจ".into(),
    );
    m.insert(
        "help.plugin.usage3".into(),
        "plugin install <dir|git-url> [--sha256 <hash>] ## ติดตั้งและตรวจสอบแฮชของแมนิเฟสต์ได้".into(),
    );
    m.insert(
        "help.plugin.usage4".into(),
        "plugin trust <id> ## บันทึกแฮชของแมนิเฟสต์และเปิดใช้ปลั๊กอิน".into(),
    );
    m.insert(
        "help.plugin.usage5".into(),
        "plugin untrust <id> ## ลบข้อมูลความไว้ใจและปิดใช้ปลั๊กอิน".into(),
    );
    m.insert(
        "help.plugin.usage6".into(),
        "plugin enable|disable <id> ## เปิดหรือปิดปลั๊กอินที่ไว้ใจแล้วโดยไม่ลบข้อมูล".into(),
    );
    m.insert(
        "help.plugin.usage7".into(),
        "plugin remove <id> ## ลบไดเรกทอรีปลั๊กอินและข้อมูลความไว้ใจ".into(),
    );
    m.insert(
        "help.plugin.usage8".into(),
        "plugin run <id> <command> [args...] ## รันคำสั่งของปลั๊กอิน".into(),
    );
    m.insert(
        "help.plugin.usage9".into(),
        "plugin <id> <command> [args...] ## รูปแบบสั้นของ plugin run".into(),
    );

    m.insert(
        "help.plugin.note1".into(),
        "ปลั๊กอินเป็นโปรเซสแยก พูด JSON-RPC 2.0 ผ่าน stdio และรันด้วยสิทธิ์ระบบของคุณ; .ntc/plugins ของโปรเจกต์จะโหลดหลังไว้ใจชัดเจนเท่านั้น".into(),
    );
    m.insert(
        "help.plugin.note2".into(),
        "ปลั๊กอินจะโหลดเมื่อแฮชของแมนิเฟสต์ตรงกับแฮชที่ไว้ใจ; ถ้าแก้ไขจะถูกทำเครื่องหมายว่าถูกแก้".into(),
    );

    m.insert(
        "help.plugin.example1".into(),
        "plugin install ./hello-plugin ## คัดลอกเข้าไปในที่เก็บ".into(),
    );
    m.insert(
        "help.plugin.example2".into(),
        "plugin trust com.example.hello ## ตรวจสอบแล้วไว้ใจและเปิดใช้".into(),
    );
    m.insert(
        "help.plugin.example3".into(),
        "plugin com.example.hello greet World ## รันคำสั่ง".into(),
    );
    m.insert(
        "help.plugin.example4".into(),
        "gs TODO | plugin com.example.hello filter ## คำสั่งปลั๊กอินอ่านข้อความจากท่อได้".into(),
    );
    m.insert("help.plugin.example5".into(), "plugin list ## แสดงปลั๊กอินและสถานะที่ติดตั้ง".into());
    m.insert("help.plugin.example6".into(), "plugin info com.example.hello ## แสดงสถานะรายการ เส้นทาง และความน่าเชื่อถือ".into());
    m.insert("help.plugin.example7".into(), "plugin install https://example.com/plugin.git --sha256 <hash> ## ตรวจสอบแฮช".into());
    m.insert("help.plugin.example8".into(), "plugin enable com.example.hello ## เปิดใช้งานปลั๊กอินที่เชื่อถือได้".into());
    m.insert("help.plugin.example9".into(), "plugin disable com.example.hello ## ปิดการใช้งานโดยไม่ลืมความไว้วางใจ".into());
    m.insert("help.plugin.example10".into(), "plugin untrust com.example.hello ## ลืมความไว้วางใจและปิดการใช้งาน".into());
    m.insert("help.plugin.example11".into(), "plugin remove com.example.hello ## ลบปลั๊กอินและบันทึกความน่าเชื่อถือ".into());
}

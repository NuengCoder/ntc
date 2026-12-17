use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.run.title".into(), "RUN คำสั่ง:".into());

    m.insert(
        "help.run.usage".into(),
        "run <alias> ## เรียก alias ด้วย 'run'".into(),
    );

    m.insert(
        "help.run.direct".into(),
        "<alias> ## เรียก alias ตรง ๆ".into(),
    );

    m.insert(
        "help.run.param".into(),
        "<alias>(<arg>) ## เรียก alias แบบมีพารามิเตอร์".into(),
    );

    m.insert(
        "help.run.example1".into(),
        "build ## เรียก alias ตรง ๆ".into(),
    );

    m.insert(
        "help.run.note1".into(),
        "คำสั่งเดียวที่โปรแกรมอยู่ใน PATH จะถูกส่งให้เชลล์ของระบบ (cmd/sh) ตามที่พิมพ์ ทุกอย่างอื่นทำงานผ่านเอนจินของ `ntc -c`: นามแฝง ral สคริปต์ `.ntc` คำสั่งในตัว `|`, `&&`, `||`, `;`, การเปลียนทิศทาง และ teleport ชื่อที่ไม่รู้จักทั้งสองฝั่งจะถูกส่งให้เชลล์ของระบบ ซึ่งจะพิมพ์ข้อความไม่พบคำสั่งเอง".into(),
    );

    m.insert(
        "help.run.note2".into(),
        "อาร์กิวเมนต์เป็นหนึ่งบรรทัดคำสั่ง ใส่เครื่องหมายคำพูดครอบทั้งบรรทัดเมื่อมีตัวดำเนินการของเชลล์ เช่น run 'gs TODO | count' เครื่องหมายคำพูดคู่ที่ตรงกันจะถูกนำออก".into(),
    );

    m.insert(
        "help.run.example2".into(),
        "run \"gs TODO | qel '/urgent/ { n++ } END { print n + 0 }'\" ## ส่งคำสั่งในตัวเข้า qel".into(),
    );

    m.insert(
        "help.run.example3".into(),
        "run 'cd src && git status' ## คำสั่งในตัวและคำสั่ง OS ในบรรทัดเดียว".into(),
    );

    m.insert(
        "help.run.example4".into(),
        "run deploy.ntc prod ## รันสคริปต์ ntc โดยตรง".into(),
    );
}

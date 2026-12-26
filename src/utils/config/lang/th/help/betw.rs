use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.betw.title".into(), "BETW คำสั่ง:".into());

    m.insert(
        "help.betw.usage".into(),
        "betw A[:B] [file] ## แสดงบรรทัด A หรือ A ถึง B (เริ่มที่ 1 รวมปลาย) ปลายทาง: f|s|h แรก, l|g|e สุดท้าย, m กลาง, fm|mf 25%, ml|lm 75%, ffm/llm/fml/lmf หนึ่งในแปด, Np เปอร์เซ็นต์".into(),
    );

    m.insert(
        "help.betw.example1".into(),
        "betw 10:20 app.log ## แสดงบรรทัด 10-20 ของ app.log".into(),
    );

    m.insert(
        "help.betw.example2".into(),
        "betw f:10p app.log ## บรรทัดแรกถึง 10% ของไฟล์".into(),
    );
    m.insert("help.betw.example3".into(), "betw 10 app.log ## พิมพ์เฉพาะบรรทัดที่ 10".into());
    m.insert("help.betw.example4".into(), "betw 25p:75p app.log ## ครึ่งกลางของไฟล์".into());
    m.insert("help.betw.example5".into(), "betw m:l app.log ## จุดกึ่งกลางถึงบรรทัดสุดท้าย".into());
    m.insert("help.betw.example6".into(), "gs error | betw 1:5 ## ท่อ 5 เส้นแรก".into());
}

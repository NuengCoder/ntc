use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.image.add".into(),
        "image add <ภาพ|@tp/ภาพ> [...] ## คัดลอกภาพไปยังไดเรกทอรีปัจจุบัน; คั่นด้วยช่องว่าง จุลภาค หรือ glob (ไม่ทำอะไรถ้าอยู่ที่นี่แล้ว)".into(),
    );

    m.insert(
        "help.image.pipe".into(),
        "cat list.txt | image add ## เพิ่มเส้นทางภาพจาก piped input (คั่นด้วยช่องว่าง จุลภาค หรือขึ้นบรรทัดใหม่)"
            .into(),
    );

    m.insert(
        "help.image.display".into(),
        "image display <เส้นทาง> ## แสดงภาพในเทอร์มินัลโดยตรง".into(),
    );

    m.insert(
        "help.image.example1".into(),
        "image screenshot.png ## แสดงภาพในเทอร์มินัล".into(),
    );

    m.insert(
        "help.image.example2".into(),
        "image display photo.jpg --sixel ## บังคับเรนเดอร์แบบ sixel".into(),
    );

    m.insert(
        "help.image.interactive".into(),
        "image ## เลือกภาพจากไดเรกทอรีปัจจุบันแล้วแสดงในเทอร์มินัล".into(),
    );

    m.insert(
        "help.image.open".into(),
        "image <เส้นทาง> ## แสดงภาพในเทอร์มินัล (เหมือน display)".into(),
    );

    m.insert(
        "help.image.show".into(),
        "image show <เส้นทาง> ## แสดงภาพในเทอร์มินัลโดยตรง".into(),
    );

    m.insert(
        "help.image.sixel".into(),
        "image display <เส้นทาง> --sixel ## บังคับเรนเดอร์แบบ sixel".into(),
    );

    m.insert("help.image.title".into(), "คำสั่งภาพ (IMAGE):".into());
}

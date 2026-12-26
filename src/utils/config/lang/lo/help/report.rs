use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.report.title".into(), "ຄຳສັ່ງ REPORT:".into());

    m.insert(
        "help.report.project".into(),
        "report project <fmt> [path] --name <file> ## ບັນທຶກລາຍງານໂຄງການໄວ້ທີ <file>".into(),
    );

    m.insert(
        "help.report.clip".into(),
        "report clip <n> ## ສະແດງບັນທຶກປະຫວາດ clipboard ເຕັມ".into(),
    );

    m.insert(
        "help.report.example1".into(),
        "report project html . --name docs/project ## ລາຍງານ HTML ມີຕົ້ນໄມ້ພັບໄດ້ ບັນທຶກເປັນ docs/project.html".into(),
    );

    m.insert("help.report.example2".into(), "report clip 1".into());
    m.insert("help.report.note".into(), "ຮູບແບບ: txt, json, md, html, pdf, docx, xlsx; ຮອງຮັບການບໍ່ສົນໃຈທຸງ (-if/-ie/-id/-i).".into());
    m.insert("help.report.example3".into(), "report project json . --name docs/project ## ບົດລາຍງານ JSON".into());
    m.insert("help.report.example4".into(), "report project md src --name reports/src ## ບົດລາຍງານ Markdown".into());
    m.insert("help.report.example5".into(), "report clip 2 ## ສະແດງລາຍການ clipboard 2 ເຕັມ".into());
}

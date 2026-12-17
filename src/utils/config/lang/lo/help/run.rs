use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.run.title".into(), "RUN ຄຳສັ່ງ:".into());

    m.insert(
        "help.run.usage".into(),
        "run <alias> ## ເຮັດວຽກ alias ດ້ວຍ 'run'".into(),
    );

    m.insert(
        "help.run.direct".into(),
        "<alias> ## ເຮັດວຽກ alias ໂດຍກົງ".into(),
    );

    m.insert(
        "help.run.param".into(),
        "<alias>(<arg>) ## ເຮັດວຽກ parameterised alias".into(),
    );

    m.insert(
        "help.run.example1".into(),
        "build ## ເຮັດວຽກ alias ໂດຍກົງ".into(),
    );

    m.insert(
        "help.run.example2".into(),
        "run \"gs TODO | qel '/urgent/ { n++ } END { print n + 0 }'\" ## ສົ່ງຄຳສັ່ງໃນຕົວເຂົ້າ qel".into(),
    );

    m.insert(
        "help.run.example3".into(),
        "run 'cd src && git status' ## ຄຳສັ່ງໃນຕົວ ແລະ ຄຳສັ່ງ OS ໃນແຖວດຽວ".into(),
    );

    m.insert(
        "help.run.example4".into(),
        "run deploy.ntc prod ## ລັນສະຄຣິບ ntc ໂດຍກົງ".into(),
    );

    m.insert(
        "help.run.note1".into(),
        "ຄຳສັ່ງດຽວທີ່ໂປຣແກຣມຢູ່ໃນ PATH ຈະຖືກສົ່ງໃຫ້ shell ຂອງ OS (cmd/sh) ຕາມທີ່ພິມ, ດັ່ງນັ້ນກົດການ quote ແລະ argument ຂອງມັນຈະໃຊ້. ອື່ນໆຈະແລ່ນຜ່ານ engine ຂອງ `ntc -c`: ral alias, script `.ntc`, builtin, `|`, `&&`, `||`, `;`, redirect ແລະ teleport. ຊື່ທີ່ທັງສອງຝ່າຍບໍ່ຮູ້ຈັກຈະຖືກປ່ອຍໃຫ້ shell ຂອງ OS ພິມ command-not-found ເອງ.".into(),
    );

    m.insert(
        "help.run.note2".into(),
        "argument ແມ່ນ command line ດຽວ. ໃຫ້ quote ທັງແຖວເມື່ອມີ operator ຂອງ shell, ເຊັ່ນ run 'gs TODO | count'; quote ຊັ້ນນອກທີ່ຈັບຄູ່ກັນຈະຖືກຕັດອອກ.".into(),
    );

}

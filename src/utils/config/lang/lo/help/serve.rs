use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.serve.title".into(), "SERVE ຄຳສັ່ງ:".into());

    m.insert(
        "help.serve.service".into(),
        "serve <service> ## ເລືອກບໍລິການ (`serve` ດຽວຈະສະແດງລາຍການ)".into(),
    );

    m.insert(
        "help.serve.service_help".into(),
        "serve <service> help ## ສະແດງ flag ແລະ ຕົວຢ່າງທັງໝົດຂອງບໍລິການນັ້ນ".into(),
    );

    m.insert(
        "help.serve.chess".into(),
        "serve chess [--online] ## ໝາກຮຸກ hotseat/AI/coach (--online: lobby + ຫ້ອງ)".into(),
    );

    m.insert(
        "help.serve.xo".into(),
        "serve xo [--online] ## XO ຫົວຂໍ້ອະວະກາດ: Simple/Complex/SComplex, bot, ຫ້ອງອອນລາຍ 2-4 ຄົນ".into(),
    );

    m.insert(
        "help.serve.git".into(),
        "serve git [ໂຟນເດີ] ## Git GUI: status, diff, stage, commit, branch, tag, stash, push/pull"
            .into(),
    );

    m.insert(
        "help.serve.arc".into(),
        "serve arc [ໂຟນເດີ] ## Archive GUI: ສ້າງ, ເບິ່ງ ແລະ ແຕກໄຟລ໌ບີບອັດ".into(),
    );

    m.insert(
        "help.serve.ndb".into(),
        "serve ndb ## ເບິ່ງ SQLite ແລະຖານຂໍ້ມູນ localhost: ເລືອກຖານຂໍ້ມູນໃນໂຟນເດີນີ້ ຫຼື --connect ທາງໄກ, ເບິ່ງໂຄງສ້າງ/ຂໍ້ມູນ, ແຜນວາດ ER, ເລືອກ --write"
            .into(),
    );

    m.insert(
        "help.serve.theme".into(),
        "serve theme ## Theme GUI: ແກ້ໄຂ, ເບິ່ງຕົວຢ່າງ, ບັນທຶກ ແລະ ນຳໃຊ້ທີມ".into(),
    );

    m.insert(
        "help.serve.fake".into(),
        "serve fake ## UI ຂໍ້ມູນຈຳລອງ: ຊະນິດ ຫຼື ກຸ່ມທີ່ບັນທຶກໄວ້, ເບິ່ງຕົວຢ່າງ txt/json/csv/sql".into(),
    );

    m.insert(
        "help.serve.config".into(),
        "serve config ## UI ການຕັ້ງຄ່າ: ຄ່າຕ່າງໆ ແລະ ຄ່າເລີ່ມຕົ້ນຂອງ serve (CLI ຍັງຢູ່ config serve)".into(),
    );

    m.insert(
        "help.serve.backup".into(),
        "serve backup [path] ## UI ສຳຮອງຂໍ້ມູນ: ສ້າງ, diff, ກູ້ຄືນ, ຍ້ອນກັບ, ລຶບໂຟນເດີນີ້".into(),
    );

    m.insert(
        "help.serve.ral".into(),
        "serve ral ## ເບິ່ງນາມແທນ run, ຄຳແນະນຳ ແລະ ຕົວຢ່າງການຂະຫຍາຍ (ອ່ານເທົ່ານັ້ນ)".into(),
    );

    m.insert(
        "help.serve.ran".into(),
        "serve ran ## ເບິ່ງເປົ້າໝາຍ NTCRANFILE, ການຂຶ້ນກັບ ແລະ ແຜນ dry-run".into(),
    );

    m.insert(
        "help.serve.files".into(),
        "serve files [--share] ## ໄດຣຟ໌: ອັບ/ດາວໂຫຼດໃນເບຣົາເຊີ, --share ສະແດງ LAN URL + QR".into(),
    );

    m.insert(
        "help.serve.http_server".into(),
        "serve http-server [dir] ## ເສີບໂຟນເດີແບບ static (CWD ເລີ່ມຕົ້ນ)".into(),
    );

    m.insert(
        "help.serve.mdview".into(),
        "serve mdview [dir] ## ເບິ່ງ/ແກ້ໄຂ Markdown ແລ້ວບັນທຶກຂ້າງໄຟລ໌".into(),
    );

    m.insert(
        "help.serve.mycom".into(),
        "serve mycom [--all] ## ໂປຣເຊສ, ພອດ ແລະ ແຜງລະບົບ (--all: Wi-Fi + GPU)".into(),
    );

    m.insert(
        "help.serve.calmath".into(),
        "serve calmath ## ເຄື່ອງຄິດເລກໃນເບຣົາເຊີ: ຄະນິດ, ຫົວໜ່ວຍ ແລະ hash".into(),
    );

    m.insert(
        "help.serve.igcare".into(),
        "serve igcare ## ແກ້ກົດ ignore/care ພ້ອມ import/export JSON".into(),
    );

    m.insert(
        "help.serve.deadlock".into(),
        "serve deadlock ## ຄັງບັນທຶກເຂົ້າລະຫັດ (ປົດລັອກດ້ວຍລະຫັດຜ່ານ)".into(),
    );

    m.insert(
        "help.serve.tutorial".into(),
        "serve tutorial ## ລາຍການບົດຮຽນແລະຫ້ອງທົດລອງ".into(),
    );

    m.insert(
        "help.serve.network".into(),
        "serve network ## ເວີກເບນ HTTP request".into(),
    );

    m.insert(
        "help.serve.editor".into(),
        "serve editor [dir] ## ເວັບແອດິໂຕຣ: ຕົວສຳຫຼວດ nfe, ແທັບ, ເທີມິນັລ, Monaco ແລະ ທຸກໂໝດ".into(),
    );

    m.insert(
        "help.serve.example1".into(),
        "serve files --share ## ໄດຣຟ໌ເທິງ port ເລີ່ມຕົ້ນ ພ້ອມ QR ໃນ LAN".into(),
    );

    m.insert(
        "help.serve.example2".into(),
        "serve backup . ## ປຽບທຽບແລະກູ້ຄືນໂຟນເດີນີ້".into(),
    );

    m.insert(
        "help.serve.example3".into(),
        "serve git ## Git GUI ສຳລັບ repo ນີ້".into(),
    );

    m.insert(
        "help.serve.example4".into(),
        "serve config ## ການຕັ້ງຄ່າ ແລະ port/bind ຂອງແຕ່ລະບໍລິການ".into(),
    );
    m.insert("help.serve.nsheet".into(), "serve nsheet [ໄດເຣກະທໍລີ] [--allow-write] ## ເວັບສະເປຣດຊີດ: ເປີດ/ສ້າງ CSV/TSV/JSON/XLSX/XLS, ແກ້ໄຂ/ຈັດລຳດັບ/ກອງ/ສົ່ງອອກ (ແກ້ໄຂຕ້ອງໃຊ້ --allow-write)".into());
    m.insert("help.serve.ndoc".into(), "serve ndoc [ໄດເຣກະທໍລີ] [--allow-write] ## ເວັບຕົວແກ້ໄຂເອກະສານ: ເປີດ/ສ້າງ DOCX/DOC/HTML/Markdown/TXT, ຈັດຮູບແບບຂໍ້ຄວາມ, ລາຍການ, ຕາຕະລາງ ແລະ ຮູບພາບ (ແກ້ໄຂຕ້ອງໃຊ້ --allow-write)".into());
    m.insert("help.serve.nppt".into(), "serve nppt [ໄດເຣກະທໍລີ] ## ເວັບຕົວເບິ່ງການສະແດງ: ເປີດ PPTX ພ້ອມຮູບຍ່ອຍ, ຊູມ ແລະ ການສະແດງ (ອ່ານຢ່າງດຽວ)".into());
    m.insert("help.serve.example5".into(), "serve http-server ./dist ## ເຄື່ອງແມ່ຂ່າຍໄຟລ໌ຄົງທີ່ສໍາລັບ dist".into());
    m.insert("help.serve.example6".into(), "serve nsheet . --allow-write ## ສະເປຣດຊີດທີ່ສາມາດແກ້ໄຂໄດ້ UI".into());
    m.insert("help.serve.example7".into(), "serve ndoc . --allow-write ## ບັນນາທິການເອກະສານ UI".into());
    m.insert("help.serve.example8".into(), "serve ndb --write ## ຕົວທ່ອງເວັບຖານຂໍ້ມູນທີ່ມີການຂຽນ".into());
    m.insert("help.serve.example9".into(), "serve editor . ## ບັນນາທິການເວັບສໍາລັບໂຟນເດີນີ້".into());
    m.insert("help.serve.example10".into(), "serve mdview docs ## ຕົວເບິ່ງ Markdown".into());
    m.insert("help.serve.example11".into(), "serve theme ## ຕົວຢ່າງຫົວຂໍ້ ແລະບັນນາທິການ".into());
    m.insert("help.serve.example12".into(), "serve arc ## ຕົວທ່ອງແຟ້ມຈັດເກັບ".into());
    m.insert("help.serve.example13".into(), "serve nppt . ## ຜູ້ຊົມການນໍາສະເຫນີ".into());
    m.insert("help.serve.example14".into(), "serve <service> help ## ທຸງເຕັມແລະຕົວຢ່າງສໍາລັບການບໍລິການຫນຶ່ງ".into());
}

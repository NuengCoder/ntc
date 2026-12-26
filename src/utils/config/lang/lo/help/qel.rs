use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qel.title".into(), "ຄຳສັ່ງ QEL:".into());

    m.insert(
        "help.qel.usage".into(),
        "qel 'PATTERN { ACTION }' [ໄຟລ໌...] ## Query Eco Line: ປະມວນຜົນບັນທຶກແລະຟິວແບບ awk".into(),
    );

    m.insert(
        "help.qel.section.syntax".into(),
        "ໄວຍາກອນ\nqel [ຕົວເລືອກ] 'ໂປຣແກຣມ' [ໄຟລ໌...]\nກົດ = ຮູບແບບ, ການກະທຳ, ຫຼື ຮູບແບບ { ການກະທຳ }\nບລັອກ BEGIN ແລະ END ເຮັດວຽກຄັ້ງດຽວ".into(),
    );
    m.insert(
        "help.qel.section.model".into(),
        "ການເຮັດວຽກ\nBEGIN ເຮັດວຽກກ່ອນອິນພຸດທັງໝົດ\nແຕ່ລະກົດທົດສອບຮູບແບບກັບທຸກເຣກຄອດຕາມລຳດັບ\nEND ເຮັດວຽກຄັ້ງດຽວຫຼັງທຸກໄຟລ໌\nບໍ່ມີການກະທຳຈະພິມ $0; ບໍ່ມີຮູບແບບຈະເຮັດວຽກກັບທຸກເຣກຄອດ".into(),
    );
    m.insert(
        "help.qel.section.rules".into(),
        "ຮູບແບບ\n/regex/ ກົງກັບໜຶ່ງເຣກຄອດ; /start/, /end/ ກົງກັບໄລຍະ\n$1 == \"x\" ແລະ NR > 1 ເປັນນິພົດ\nnext ຂ້າມໜຶ່ງເຣກຄອດ, nextfile ຂ້າມໜຶ່ງໄຟລ໌, exit N ຢຸດ".into(),
    );
    m.insert(
        "help.qel.section.fields".into(),
        "ຟິວ\n$0 ແມ່ນເຣກຄອດທັງໝົດ; $1..$NF ແມ່ນຟິວຂອງມັນ\nFS ແຍກຟິວ (-F , ສຳລັບ CSV); ການຕັ້ງ $n ຫຼື NF ສ້າງ $0 ໃໝ່ດ້ວຍ OFS\nເຊື່ອມສະຕຣິງດ້ວຍ .. ບໍ່ແມ່ນ +".into(),
    );
    m.insert(
        "help.qel.section.vars".into(),
        "ຕົວແປ\nNR FNR NF FILENAME: ໝາຍເລກເຣກຄອດ, ເຣກຄອດໃນໄຟລ໌, ຈຳນວນຟິວ, ໄຟລ໌\nFS OFS ORS: ຕົວແຍກການອ່ານແລະການສະແດງຜົນ\na[key] = v: ແມັບມີລຳດັບ, key in a, for (k in a), delete a[key]".into(),
    );
    m.insert(
        "help.qel.section.flags".into(),
        "ອິນພຸດແລະໂໝດ\n--csv --tsv --json --json-lines: ອ່ານເຣກຄອດແບບມີໂຄງສ້າງ\n--header: ແຖວທຳອິດໃຫ້ຊື່ຄໍລຳ, ອ່ານເປັນ $name ຫຼື col(\"name\")\n--awk --hash-order --allow-system: ການແປງຊະນິດ, ລຳດັບ ແລະ system()".into(),
    );
    m.insert(
        "help.qel.section.control".into(),
        "ການຄວບຄຸມແລະຜົນອອກ\nif/else, while, do/while, for (init; test; step), break, continue\nfunction name(args) { return value }\nprint, printf, print > file, print >> file".into(),
    );
    m.insert(
        "help.qel.section.functions".into(),
        "ຟັງຊັນໃນຕົວ\nສະຕຣິງ: length substr index split match sub gsub sprintf\nຕົວພິມແລະຕັດຊ່ອງວ່າງ: tolower toupper trim ltrim rtrim\nທົດສອບ: starts ends contains replace\nຕົວເລກ: int sqrt exp log sin cos tan atan2 rand srand\nຄໍເລກຊັນ: keys values join sum min max\nເສັ້ນທາງແລະລະບົບ: basename dirname ext col system fflush".into(),
    );
    m.insert(
        "help.qel.section.walkthrough".into(),
        "ຕົວຢ່າງຈິງ\nລັນຕົວຢ່າງທີ 3 ເພື່ອນັບແຖວແລະລວມໄບຕ໌ຕາມສະຖານະ\n--header ເຮັດໃຫ້ $price ເປັນຄໍລຳມີຊື່\nກົດເຮັດວຽກຄັ້ງຕໍ່ແຖວ; END ເຮັດວຽກຄັ້ງດຽວຫຼັງໄຟລ໌\nn ແລະ total ຮັກສາຄ່າລະຫວ່າງເຣກຄອດ".into(),
    );

    m.insert(
        "help.qel.example1".into(),
        "qel '{ print $1, $3 }' data.txt ## ພິມຟິວທີໜຶ່ງແລະທີສາມຂອງທຸກເຣກຄອດ".into(),
    );
    m.insert(
        "help.qel.example2".into(),
        "qel '/ERROR/ { print NR .. \":\" .. $0 }' app.log ## ພິມແຖວທີ່ກົງພ້ອມໝາຍເລກເຣກຄອດ".into(),
    );
    m.insert(
        "help.qel.example3".into(),
        "qel --csv --header '{ count[$status]++; total_bytes[$status] += $bytes } END { for (s in count) print s, count[s], total_bytes[s] }' access.csv ## ຈັດກຸ່ມແຖວຕາມສະຖານະແລະລວມໄບຕ໌".into(),
    );
    m.insert(
        "help.qel.example4".into(),
        "qel --json-lines --header '$level == \"error\" { print $time, $message }' events.jsonl ## ກັ່ນຕອງອັອບເຈັກ JSON; --header ເປີດຄີຂອງອັອບເຈັກ".into(),
    );
    m.insert(
        "help.qel.example5".into(),
        "gs TODO | qel '/urgent/ { count++ } END { print count + 0 }' ## ນັບອິນພຸດຈາກໄພປ໌; + 0 ພິມ 0 ແທນແຖວຫວ່າງ".into(),
    );
    m.insert(
        "help.qel.example6".into(),
        "qel '/BEGIN SERVICE/, /END SERVICE/ { print }' app.log ## ພິມໄລຍະລວມລະຫວ່າງສອງເຄື່ອງໝາຍ".into(),
    );
    m.insert(
        "help.qel.example7".into(),
        "qel -v limit=500 '$2 > limit { slow++ } END { print slow, \"requests over\", limit, \"ms\" }' metrics.log ## ສົ່ງຄ່າຂີດຈຳກັດດ້ວຍ -v".into(),
    );
    m.insert(
        "help.qel.example8".into(),
        "qel -f report.qel sales.csv ## ເກັບໂປຣແກຣມທີ່ໃຫຍ່ກວ່າໃນໄຟລ໌ທີ່ໃຊ້ຊ້ຳໄດ້ (BEGIN, ກົດ, ຟັງຊັນ ແລະ END)".into(),
    );

    m.insert(
        "help.context.qel.program".into(),
        "qel: ໃສ່ໂປຣແກຣມ ເຊັ່ນ '{ print $1 }' ຫຼືໃຊ້ -f <ໄຟລ໌>.".into(),
    );
    m.insert(
        "help.context.qel.separator".into(),
        "qel: ຕົວແຍກຟິວຕໍ່ໄປ ເຊັ່ນ -F ,.".into(),
    );
    m.insert(
        "help.context.qel.variable".into(),
        "qel: ການກຳນົດຄ່າຕໍ່ໄປເປັນ name=value ເຊັ່ນ -v limit=10.".into(),
    );
    m.insert(
        "help.context.qel.program_file".into(),
        "qel: ເສັ້ນທາງໄຟລ໌ໂປຣແກຣມຕໍ່ໄປ.".into(),
    );
    m.insert(
        "help.context.qel.program_value".into(),
        "qel: ຂໍ້ຄວາມໂປຣແກຣມຕໍ່ໄປ.".into(),
    );
    m.insert(
        "help.context.qel.run".into(),
        "qel: ເພີ່ມໄຟລ໌ອິນພຸດ ຫຼືສົ່ງຂໍ້ຄວາມຜ່ານໄພປ໌; ໃຊ້ --help ສຳລັບຄູ່ມືເຕັມ.".into(),
    );
    m.insert("help.qel.example9".into(), "qel -F , '{ print $2 }' data.csv ## ຕົວແຍກຊ່ອງຂໍ້ມູນແບບກຳນົດເອງ".into());
}

use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qel.title".into(), "ຄຳສັ່ງ QEL:".into());

    m.insert(
        "help.qel.usage".into(),
        "qel 'PATTERN { ACTION }' [ໄຟລ໌...] ## Query Eco Line: ປະມວນຜົນບັນທຶກແລະຟິວແບບ awk".into(),
    );

    m.insert(
        "help.qel.section.syntax".into(),
        "ໄວຍາກອນ: pattern { action }; BEGIN/END; $0, $1..$NF; FS, OFS, ORS, RS; next, nextfile, exit".into(),
    );
    m.insert(
        "help.qel.section.fields".into(),
        "ເຊື່ອມສະຕຣິງດ້ວຍ ..; ອາເຣເລຽງຕາມລຳດັບການເພີ່ມ, --hash-order ໃຊ້ລຳດັບແຮຊ".into(),
    );
    m.insert(
        "help.qel.section.flags".into(),
        "ອິນພຸດ: --csv, --tsv, --json, --json-lines, --header. ໂໝດ: --awk, --allow-system, --hash-order.".into(),
    );
    m.insert(
        "help.qel.section.functions".into(),
        "ຟັງຊັນ: length substr index split match sub gsub sprintf int sqrt exp log sin cos atan2"
            .into(),
    );

    m.insert(
        "help.qel.example1".into(),
        "qel '{ print $1, $3 }' data.txt ## ພິມຟິວທີ່ເລືອກ".into(),
    );
    m.insert(
        "help.qel.example2".into(),
        "gs TODO | qel '/urgent/ { count++ } END { print count }' ## ນັບໃນໄພປ໌ໄລນ໌".into(),
    );
    m.insert(
        "help.qel.example3".into(),
        "qel --csv --header '{ total += $price } END { print total }' sales.csv ## ລວມຕາມຊື່ຄໍລຳ"
            .into(),
    );
    m.insert(
        "help.qel.example4".into(),
        "qel --json-lines '{ print $name }' events.jsonl ## JSON ໜຶ່ງອັອບເຈັກຕໍ່ແຖວ".into(),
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
}

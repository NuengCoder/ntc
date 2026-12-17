use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qur.title".into(), "QUR ຄຳສັ່ງ:".into());

    m.insert(
        "help.qur.usage".into(),
        "qur [glob] [-s \"pattern\"] [-rp \"new\"] [-dp] [-d <n>] [-x] [-z] [-h|-g|-w] ## ຄົ້ນຫາໄຟລ໌ (glob ເລີ່ມຕົ້ນ *.*), ເລືອກເນື້ອໃນ, ແທນທີ່"
            .into(),
    );

    m.insert(
        "help.qur.example1".into(),
        "qur *.rs -sxzg \"TODO|FIXME\" -dp ## ກົງຕົວ ແຍກຕົວພິມ ລົງທ້າຍ (ລວມແຟລັກ)".into(),
    );

    m.insert(
        "help.context.qur.ignore_value".into(),
        "-if/-ie/-id/-i ຕ້ອງການລາຍຊື່ ຫຼື ໄວລ໌ກາດ (ເຊັ່ນ \"*.log,Makefile\", \"node_modules/\").".into(),
    );

}

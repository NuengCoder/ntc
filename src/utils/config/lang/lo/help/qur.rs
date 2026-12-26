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

    m.insert("help.qur.usage_list".into(), "qur <glob> ## ລາຍຊື່ໄຟລ໌ທີ່ກົງກັນ (ໄຟລ໌ຫນຶ່ງພິມເນື້ອຫາຂອງມັນ)".into());
    m.insert("help.qur.usage_summary".into(), "qur <glob> -s \"<pat>\" ## ສະຫຼຸບຜົນການແຂ່ງຂັນຕໍ່ໄຟລ໌".into());
    m.insert("help.qur.usage_detail".into(), "qur <glob> -s \"<pat>\" -dp ## ລາຍລະອຽດເສັ້ນກົງກັນ".into());
    m.insert("help.qur.usage_replace".into(), "qur <glob> -s \"<old>\" -rp \"<new>\" ## ເບິ່ງຕົວຢ່າງ, ຢືນຢັນ, ແທນທີ່".into());
    m.insert("help.qur.note".into(), "-s a|b ກົງກັບຄຳໃດຄັນໜຶ່ງ; -x ແບບຕົວອັກສອນ; -z ແຍກຕົວພິມນ້ອຍ/ໃຫຍ່; -h/-g/-w ເລີ່ມ/ສິ້ນສຸດ/ທັງຄຳ; ໃຊ້ແຟລັກລວມກັນໄດ້ (-sxzg). ຂໍ້ມູນຈາກທໍ່ໃຊ້ໄດ້ກັບ -s.".into());
    m.insert("help.qur.example2".into(), "qur *.rs ## ລາຍຊື່ໄຟລ໌ທີ່ກົງກັນ".into());
    m.insert("help.qur.example3".into(), "qur *.rs -s \"TODO|FIXME\" ## ສະຫຼຸບການຈັບຄູ່ຕໍ່ໄຟລ໌".into());
    m.insert("help.qur.example4".into(), "qur *.rs -s \"TODO|FIXME\" -dp ## ລາຍລະອຽດເສັ້ນກົງກັນ".into());
    m.insert("help.qur.example5".into(), "qur *.md -s \"old\" -rp \"new\" ## ເບິ່ງຕົວຢ່າງ, ຢືນຢັນ, ແທນທີ່".into());
    m.insert("help.qur.example6".into(), "qur *.rs -s \"TODO\" -d 2 -l 20 ## ຈໍາກັດຄວາມເລິກແລະການນັບຜົນໄດ້ຮັບ".into());
    m.insert("help.qur.example7".into(), "qur *.rs -s \"TODO\" -if \"*.min.js\" -ie \"log\" -id \"build/\" ## ຂ້າມລາຍການ".into());
    m.insert("help.qur.example8".into(), "gs error | qur -s \"timeout\" ## ຊອກຫາຂໍ້ຄວາມທີ່ເປັນທໍ່".into());
}

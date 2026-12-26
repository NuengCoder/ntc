use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.wi.title".into(), "WI ຄຳສັ່ງ:".into());

    

    
    m.insert("help.wi.usage".into(), "wi [path] [-c|--cmd <cmd>] [-d|--delay <ວິນາທີ>] [-l|--log] ## ຟີດການປ່ຽນແປງໄຟລ໌ສົດ; ມີ -c ຈະເໝືອນ watch: ລັນຄຳສັ່ງທຸກ N ວິນາທີ (ຄ່າເລີ່ມຕົ້ນ 2), -l ຂຽນ wi.log".into());
    m.insert("help.wi.example1".into(), "wi -c df -h -d 2 ## ເໝືອນ `watch -n 2 df -h`: ອັບເດດຜົນທຸກ 2 ວິນາທີ".into());
    m.insert("help.wi.note".into(), "wi ແມ່ນແບບສັງເກດຢ່າງດຽວ; -c ຮັນຄຳສັ່ງໃນແຕ່ລະຊຸດການປ່ຽນແປງຫຼັງຈາກການຫວ່າງເວລາ; -l ຕື່ມຜົນຜະລິດໃສ່ wi.log.".into());
    m.insert("help.wi.example2".into(), "wi src ## ເບິ່ງໂຟນເດີ src".into());
    m.insert("help.wi.example3".into(), "wi -c \"cargo test\" -d 2 -l ## ດໍາເນີນການທົດສອບຫຼັງຈາກການປ່ຽນແປງແລະບັນທຶກຜົນຜະລິດ".into());
    m.insert("help.wi.example4".into(), "wi -c \"df -h\" -d 2 ## ໂຫຼດຄຳສັ່ງຮູບແບບໂມງຄືນໃໝ່".into());
}

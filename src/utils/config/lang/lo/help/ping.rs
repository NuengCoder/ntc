use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ping.title".into(), "PING ຄຳສັ່ງ:".into());

    m.insert(
        "help.ping.usage".into(),
        "ping <host> ## ICMP ping (-c ຈຳນວນ)".into(),
    );

    m.insert(
        "help.ping.flags".into(),
        "ping <ໂຮສ> [-c N] [--forever] [-w MS] [-s ໄບຕ໌] [-t TTL] [-4|-6] ## ping ພ້ອມຕົວເລືອກ".into(),
    );

    m.insert(
        "help.ping.example1".into(),
        "ping google.com ## ping ໄປຫາ google.com".into(),
    );
    m.insert("help.ping.note".into(), "ເຄື່ອງມື ping ເວທີອາດບໍ່ສົນໃຈທຸງທີ່ບໍ່ຮອງຮັບ ແລະພິມຄໍາເຕືອນ.".into());
    m.insert("help.ping.example2".into(), "ping 127.0.0.1 -c 4 ## ສົ່ງ 4 ຄໍາຮ້ອງຂໍສຽງ".into());
    m.insert("help.ping.example3".into(), "ping example.com --forever ## Ping ຈົນກ່ວາຢຸດເຊົາການ".into());
    m.insert("help.ping.example4".into(), "ping example.com -6 -c 3 ## ບັງຄັບ IPv6".into());
    m.insert("help.ping.example5".into(), "ping example.com -s 64 -w 2000 ## payload 64-byte, ໝົດເວລາ 2000 ms".into());
    m.insert("help.ping.example6".into(), "ping example.com -q -c 2 ## ສະຫຼຸບງຽບ".into());
}

use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.secops.title".into(),
        "SECOPS - ເຊລວຽກຄວາມປອດໄພ:".into(),
    );

    m.insert(
        "help.secops.launch".into(),
        "secops ## ເປີດເຊລວຽກຄວາມປອດໄພ".into(),
    );

    m.insert(
        "help.secops.overview".into(),
        "overview ## ພາບລວມຄວາມປອດໄພຂອງລະບົບ (ຫຼື status)".into(),
    );

    m.insert(
        "help.secops.firewall".into(),
        "firewall [ຄຳສັ່ງຍ່ອຍ] ## ຈັດການ firewall (status, rules, on/off (enable/disable), policy, add, remove, block, unblock, program, log, profile, reset, export, import; Linux: Ubuntu ໃຊ້ ufw ກ່ອນ, ດິສໂຕຣອື່ນໃຊ້ firewalld ກ່ອນ)".into(),
    );

    m.insert(
        "help.secops.hardening".into(),
        "hardening ## ກວດສອບການເສີມຄວາມປອດໄພ OS (ຫຼື seos)".into(),
    );

    m.insert(
        "help.secops.ports".into(),
        "ports ## ກວດສອບ ແລະ ວິເຄາະພອດໃນເຄື່ອງ".into(),
    );

    m.insert(
        "help.secops.users".into(),
        "users ## ກວດສອບຜູ້ໃຊ້ ແລະ ສິດ".into(),
    );

    m.insert(
        "help.secops.scan".into(),
        "scan <host> [--top N] ## ສະແກນໂຮສ/ພອດ (ໃຊ້ nmap ຖ້າມີ, ຖ້າບໍ່ມີໃຊ້ຕົວສະແກນໃນໂປຣແກຣມ)".into(),
    );

    m.insert(
        "help.secops.audit".into(),
        "audit [n] ## ຄົ້ນຫາ log ຄວາມປອດໄພ/ກວດສອບ".into(),
    );

    m.insert(
        "help.secops.report".into(),
        "report [markdown|json|csv|both|all] ## ຂຽນລາຍງານຄວາມປອດໄພຢູ່ນີ້ (ຄ່າເລີ່ມຕົ້ນ Markdown)".into(),
    );

    m.insert("help.secops.clear".into(), "clear / cls ## ລຶບໜ້າຈໍ".into());

    m.insert(
        "help.secops.exit".into(),
        "exit ## ປິດ secops ແລະ ກັບໄປເຊລ ntc".into(),
    );

    m.insert(
        "help.secops.note".into(),
        "ການປ່ຽນ firewall ຕ້ອງການສິດຜູ້ດູແລລະບົບ/root. Linux ເລືອກ ufw ກ່ອນໃນ Ubuntu ແລະ firewalld ກ່ອນໃນ Fedora/CentOS/Rocky/RHEL, ມີ iptables/nftables ເປັນທາງສຳຮອງ. nmap ບໍ່ບັງຄັບ: ຕິດຕັ້ງດ້ວຍ ntpkg install nmap".into(),
    );

    m.insert("help.secops.example1".into(), "secops".into());

    m.insert(
        "help.secops.example2".into(),
        "secops > scan 192.168.1.1 --top 100".into(),
    );

    m.insert(
        "help.secops.example3".into(),
        "secops > firewall add 8080 tcp allow".into(),
    );

    m.insert(
        "help.compact.secops".into(),
        "ເຊລວຽກຄວາມປອດໄພ: firewall, hardening, ພອດ, ຜູ້ໃຊ້, ສະແກນ, ລາຍງານ".into(),
    );
}

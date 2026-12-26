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
    m.insert("help.secops.note2".into(), "ການປ່ຽນແປງ firewall ຕ້ອງການ admin/root; Linux ເລືອກ ufw ກ່ອນເທິງ Ubuntu ແລະເລືອກ firewalld ກ່ອນເທິງ distro ອື່ນໆ.".into());
    m.insert("help.secops.example4".into(), "secops > overview ## ພາບລວມຄວາມປອດໄພຂອງລະບົບ".into());
    m.insert("help.secops.example5".into(), "secops > hardening ## ການກວດສອບຄວາມແຂງຂອງ OS".into());
    m.insert("help.secops.example6".into(), "secops > ports ## ພອດຟັງທ້ອງຖິ່ນ".into());
    m.insert("help.secops.example7".into(), "secops > users ## ການກວດສອບບັນຊີ ແລະສິດທິພິເສດ".into());
    m.insert("help.secops.example8".into(), "secops > firewall status ## ສະຖານະ Firewall".into());
    m.insert("help.secops.example9".into(), "secops > firewall rules ## ບອກກົດລະບຽບ firewall".into());
    m.insert("help.secops.example10".into(), "secops > audit 20 ## ສະແດງ 20 ລາຍການກວດສອບຫຼ້າສຸດ".into());
    m.insert("help.secops.example11".into(), "secops > report markdown ## ຂຽນບົດລາຍງານ Markdown ທີ່ນີ້".into());
    m.insert("help.secops.example12".into(), "secops > scan 192.168.1.1 --top 100 ## ເຈົ້າພາບສະແກນ".into());
}

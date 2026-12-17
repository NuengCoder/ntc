use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "secops.no_args".into(),
        "secops ເປີດເຊລຂອງຕົນເອງ ແລະ ບໍ່ຮັບອາກິວເມັນ (ໃຊ້ --help ເພື່ອເບິ່ງຄຳສັ່ງ)".into(),
    );

    m.insert(
        "secops.editor_fail".into(),
        "ບໍ່ສາມາດເລີ່ມຕົວແກ້ໄຂແຖວ: {}".into(),
    );

    m.insert(
        "secops.unknown_cmd".into(),
        "ບໍ່ຮູ້ຈັກຄຳສັ່ງ secops '{}'".into(),
    );

    m.insert(
        "secops.hint_help".into(),
        "ພິມ 'help' ເພື່ອເບິ່ງລາຍຊື່ຄຳສັ່ງ secops".into(),
    );

    m.insert("secops.bye".into(), "ປິດ secops ແລ້ວ".into());

    m.insert(
        "secops.scan_usage".into(),
        "ວິທີໃຊ້: scan <host> [--top N]".into(),
    );

    m.insert(
        "secops.report_written".into(),
        "ຂຽນລາຍງານແລ້ວ: {}".into(),
    );

    m.insert(
        "secops.report_usage".into(),
        "ວິທີໃຊ້: report [markdown | json | csv | both | all]".into(),
    );

    m.insert(
        "secops.firewall_usage".into(),
        "ວິທີໃຊ້: firewall [status | rules | on | off | enable | disable | policy allow|block | add <ພອດ|ຊ່ວງ> [tcp|udp|any] [allow|block] [in|out] [--name|--remote|--program|--profile|--desc] | remove <ພອດ|ຊື່ກົດ> [tcp|udp] | block <ທີ່ຢູ່|ພອດ> [in|out] | unblock <ທີ່ຢູ່> | program <ເສັ້ນທາງ> [allow|block] | log on|off | profile <domain|private|public> on|off | reset | export <ໄຟລ໌> | import <ໄຟລ໌>]".into(),
    );

    m.insert(
        "secops.firewall_block_usage".into(),
        "ວິທີໃຊ້: firewall block <ທີ່ຢູ່> [in|out] — ຫຼື firewall block <ພອດ> [tcp|udp]; firewall unblock <ທີ່ຢູ່> ລຶບກົດຂອງທີ່ຢູ່ນັ້ນ".into(),
    );

    m.insert(
        "secops.firewall_program_usage".into(),
        "ວິທີໃຊ້: firewall program <ເສັ້ນທາງ> [allow|block]".into(),
    );

    m.insert(
        "secops.firewall_log_usage".into(),
        "ວິທີໃຊ້: firewall log on|off".into(),
    );

    m.insert(
        "secops.firewall_profile_usage".into(),
        "ວິທີໃຊ້: firewall profile <domain|private|public> on|off (ໄດ້ຮັບ '{}')".into(),
    );

    m.insert(
        "secops.firewall_reset_confirm".into(),
        "ຕ້ອງການຣີເຊັດກົດໄຟວໍລທັງໝົດກັບຄ່າເລີ່ມຕົ້ນຂອງລະບົບບໍ?".into(),
    );

    m.insert(
        "secops.firewall_reset_cancelled".into(),
        "ຍົກເລີກການຣີເຊັດໄຟວໍລແລ້ວ.".into(),
    );

    m.insert(
        "secops.firewall_export_usage".into(),
        "ວິທີໃຊ້: firewall export <ໄຟລ໌>".into(),
    );

    m.insert(
        "secops.firewall_import_usage".into(),
        "ວິທີໃຊ້: firewall import <ໄຟລ໌>".into(),
    );

    m.insert(
        "secops.firewall_no_profiles".into(),
        "ການແຍກສະຖານະຕາມໂປຣໄຟລ໌ (domain/private/public) ເປັນຄຸນສົມບັດຂອງ Windows; ແພລັດຟອມນີ້ມີສະຖານະດຽວ.".into(),
    );

    m.insert(
        "secops.firewall_ufw_program".into(),
        "backend firewall ນີ້ບໍ່ມີກົດຕາມໂປຣແກຣມ: ໃຫ້ກັ່ນຕອງຕາມພອດ ຫຼື ທີ່ຢູ່ແທນ.".into(),
    );

    m.insert(
        "secops.firewall_ufw_hint".into(),
        "ໃຊ້ firewall add <ພອດ> [tcp|udp] ຫຼື firewall block <ທີ່ຢູ່>.".into(),
    );

    m.insert(
        "secops.firewall_linux_remove_hint".into(),
        "ໃນ Linux ລຶບກົດຕາມພອດ: firewall remove <ພອດ> [tcp|udp].".into(),
    );

    m.insert(
        "secops.firewall_linux_import_hint".into(),
        "ບໍ່ສາມາດນຳເຂົ້າລາຍການທີ່ສົ່ງອອກໄດ້ໂດຍກົງ; ໃຫ້ເພີ່ມກົດໃໝ່ດ້ວຍ firewall add.".into(),
    );

    m.insert(
        "secops.firewall_missing_value".into(),
        "ທາງເລືອກ '{}' ຂາດຄ່າ.".into(),
    );

    m.insert(
        "secops.firewall_unknown_flag".into(),
        "ທາງເລືອກໄຟວໍລທີ່ບໍ່ຮູ້ຈັກ '{}'.".into(),
    );


    m.insert(
        "secops.firewall_policy_usage".into(),
        "ວິທີໃຊ້: firewall policy allow | firewall policy block".into(),
    );

    m.insert(
        "secops.firewall_add_usage".into(),
        "ວິທີໃຊ້: firewall add <port> [tcp|udp] [allow|block]".into(),
    );

    m.insert(
        "secops.firewall_remove_usage".into(),
        "ວິທີໃຊ້: firewall remove <port> [tcp|udp]".into(),
    );

    m.insert(
        "secops.admin_required".into(),
        "ການກະທຳນີ້ຕ້ອງການສິດຜູ້ດູແລລະບົບ ຫຼື root ເປີດ ntc ແບບຍົກສິດ (Run as administrator / sudo) ແລ້ວລອງໃໝ່".into(),
    );

    m.insert(
        "secops.linux_ufw_missing".into(),
        "ບໍ່ພົບເຄື່ອງມື firewall ທີ່ຮອງຮັບ: ຕິດຕັ້ງ ufw, firewalld, nftables ຫຼື iptables".into(),
    );

    m.insert(
        "secops.firewall_linux_service_unavailable".into(),
        "ການກະທຳ firewall ນີ້ຕ້ອງໃຊ້ firewalld ຫຼື ufw ໃນ Linux".into(),
    );

    m.insert(
        "secops.not_supported".into(),
        "ແພລັດຟອມນີ້ບໍ່ຮອງຮັບການກະທຳນີ້".into(),
    );

    m.insert(
        "secops.macos_rules".into(),
        "ກົດພອດຂອງ macOS ຈັດການໂດຍ pf. ທີ່ນີ້ secops ຈັດການສະເພາະ firewall ຂອງແອັບ".into(),
    );

    m.insert(
        "secops.audit_admin_hint".into(),
        "ເປີດ ntc ເປັນຜູ້ດູແລລະບົບ ເພື່ອອ່ານ log ຄວາມປອດໄພຂອງ Windows".into(),
    );

    m.insert(
        "secops.audit_unavailable".into(),
        "ບໍ່ພົບ log ກວດສອບທີ່ອ່ານໄດ້. ລອງ journalctl (systemd) ຫຼື ເປີດດ້ວຍ root".into(),
    );

    m.insert(
        "secops.admin_hint_users".into(),
        "ເປີດ ntc ແບບຍົກສິດ ເພື່ອເບິ່ງລາຍຊື່ບັນຊີທັງໝົດ ແລະ ປະຫວັດການເຂົ້າສູ່ລະບົບ".into(),
    );
}

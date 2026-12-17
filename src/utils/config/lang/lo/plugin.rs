use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "plugin.usage".into(),
        "ວິທີໃຊ້: plugin <list|info|install|remove|trust|untrust|enable|disable|run> ...".into(),
    );

    m.insert("plugin.status.enabled".into(), "ເປີດໃຊ້".into());
    m.insert("plugin.status.disabled".into(), "ປິດໃຊ້".into());
    m.insert("plugin.status.untrusted".into(), "ຍັງບໍ່ໄວ້ໃຈ".into());
    m.insert("plugin.status.modified".into(), "ຖືກແກ້ໄຂ".into());

    m.insert("plugin.list_empty".into(), "ຍັງບໍ່ໄດ້ຕິດຕັ້ງປລັກອິນ".into());
    m.insert("plugin.list_hint".into(), "ໂຟນເດີປລັກອິນ: {}".into());
    m.insert("plugin.list_header".into(), "ປລັກອິນ ({}):".into());
    m.insert(
        "plugin.project_header".into(),
        "ປລັກອິນຂອງໂປຣເຈັກ ({}):".into(),
    );
    m.insert(
        "plugin.list_trust_hint".into(),
        "ໄວ້ໃຈປລັກອິນດ້ວຍ 'plugin trust <id>' ກ່ອນລັນ".into(),
    );

    m.insert("plugin.info_header".into(), "ປລັກອິນ {}".into());
    m.insert("plugin.info_name".into(), "ຊື່:".into());
    m.insert("plugin.info_version".into(), "ເວີຊັນ:".into());
    m.insert("plugin.info_abi".into(), "abi:".into());
    m.insert("plugin.info_status".into(), "ສະຖານະ:".into());
    m.insert("plugin.info_path".into(), "ເສັ້ນທາງ:".into());
    m.insert("plugin.info_entry".into(), "entry:".into());
    m.insert("plugin.info_hash".into(), "sha256:".into());
    m.insert("plugin.info_description".into(), "ກ່ຽວກັບ:".into());
    m.insert("plugin.info_commands".into(), "ຄຳສັ່ງ:".into());
    m.insert("plugin.info_project".into(), "ໂປຣເຈັກ:".into());
    m.insert("plugin.info_no_commands".into(), "(ບໍ່ມີຄຳສັ່ງ)".into());

    m.insert(
        "plugin.installed".into(),
        "ຕິດຕັ້ງ '{}' ແລ້ວ (ຍັງບໍ່ໄວ້ໃຈ) ທີ່ {}".into(),
    );
    m.insert(
        "plugin.install_hint".into(),
        "ກວດສອບແລ້ວເປີດໃຊ້ດ້ວຍ: plugin trust {}".into(),
    );
    m.insert("plugin.install_error".into(), "plugin install: {}".into());
    m.insert("plugin.removed".into(), "ລຶບປລັກອິນ '{}' ແລ້ວ".into());
    m.insert(
        "plugin.project_remove".into(),
        "ປລັກອິນ '{}' ເປັນຂອງໂປຣເຈັກນີ້; ລຶບເອງຈາກ .ntc/plugins".into(),
    );
    m.insert(
        "plugin.project_toggle".into(),
        "ປລັກອິນ '{}' ເປັນປລັກອິນຂອງໂປຣເຈັກ; ຍົກເລີກຄວາມໄວ້ໃຈເພື່ອປິດໃຊ້".into(),
    );
    m.insert(
        "plugin.trusted_project".into(),
        "ໄວ້ໃຈປລັກອິນຂອງໂປຣເຈັກ '{}' ແລ້ວ".into(),
    );
    m.insert(
        "plugin.untrusted_project".into(),
        "ຍົກເລີກຄວາມໄວ້ໃຈປລັກອິນຂອງໂປຣເຈັກ '{}' ແລ້ວ".into(),
    );
    m.insert(
        "plugin.trusted".into(),
        "ໄວ້ໃຈ '{}' ແລະ ເປີດໃຊ້ແລ້ວ (sha256 {}…)".into(),
    );
    m.insert("plugin.trust_commands".into(), "ຄຳສັ່ງ: {}".into());
    m.insert(
        "plugin.command_help_header".into(),
        "ຄຳສັ່ງປລັກອິນ {}".into(),
    );
    m.insert("plugin.command_help_usage".into(), "ວິທີໃຊ້:".into());
    m.insert("plugin.command_help_about".into(), "ກ່ຽວກັບ:".into());
    m.insert("plugin.command_help_subcommands".into(), "ຄຳສັ່ງຍ່ອຍ:".into());
    m.insert("plugin.command_help_flags".into(), "ທຸງຄຳສັ່ງ:".into());
    m.insert("plugin.command_help_long".into(), "ຮູບແບບຍາວ:".into());
    m.insert("plugin.info_direct".into(), "ໂດຍກົງ".into());
    m.insert("plugin.info_namespaced".into(), "ມີເນມສະເປສ".into());
    m.insert("plugin.trust_conflict".into(), "ໄວ້ໃຈ '{}' ບໍ່ໄດ້: {}".into());
    m.insert(
        "plugin.trust_alias_conflict".into(),
        "ໄວ້ໃຈ '{}' ບໍ່ໄດ້: ຄຳສັ່ງ '{}' ຊ້ຳກັບຊື່ແທນ run".into(),
    );
    m.insert(
        "plugin.untrusted".into(),
        "ຍົກເລີກຄວາມໄວ້ໃຈ ແລະ ປິດໃຊ້ '{}' ແລ້ວ".into(),
    );
    m.insert("plugin.trust_error".into(), "plugin {}: {}".into());
    m.insert("plugin.enabled".into(), "ເປີດໃຊ້ປລັກອິນ '{}' ແລ້ວ".into());
    m.insert("plugin.disabled".into(), "ປິດໃຊ້ປລັກອິນ '{}' ແລ້ວ".into());

    m.insert(
        "plugin.not_installed".into(),
        "ຍັງບໍ່ໄດ້ຕິດຕັ້ງປລັກອິນ '{}'".into(),
    );
    m.insert(
        "plugin.need_trust".into(),
        "ປລັກອິນ '{}' ຍັງບໍ່ໄດ້ຮັບຄວາມໄວ້ໃຈ; ລັນ 'plugin trust {}' ກ່ອນ".into(),
    );
    m.insert(
        "plugin.modified_trust".into(),
        "ປລັກອິນ '{}' ປ່ຽນຫຼັງໄວ້ໃຈ; ລັນ 'plugin trust {}' ອີກຄັ້ງ".into(),
    );
    m.insert(
        "plugin.disabled_state".into(),
        "ປລັກອິນ '{}' ຖືກປິດໃຊ້; ລັນ 'plugin enable {}' ກ່ອນ".into(),
    );
    m.insert(
        "plugin.unknown_command".into(),
        "ປລັກອິນ '{}' ບໍ່ມີຄຳສັ່ງ '{}'".into(),
    );
    m.insert("plugin.load_error".into(), "plugin {}: {}".into());
    m.insert("plugin.scan_error".into(), "ປລັກອິນທີ່ {}: {}".into());
    m.insert("plugin.run_error".into(), "plugin {}: {}".into());
    m.insert(
        "plugin.exit_code".into(),
        "ປລັກອິນ '{}' ອອກດ້ວຍລະຫັດ {}".into(),
    );
    m.insert(
        "plugin.effect_chdir".into(),
        "plugin chdir '{}' ລົ້ມເຫຼວ: {}".into(),
    );
    m.insert(
        "plugin.not_a_source".into(),
        "'{}' ບໍ່ແມ່ນໂຟນເດີ ຫຼື URL ຂອງ git".into(),
    );
    m.insert(
        "plugin.git_missing".into(),
        "ແຫຼ່ງ URL ຕ້ອງໃຊ້ git ({})".into(),
    );
    m.insert("plugin.clone_failed".into(), "ໂຄລນ '{}' ບໍ່ໄດ້: {}".into());
    m.insert(
        "plugin.bad_hash".into(),
        "'{}' ບໍ່ແມ່ນ SHA-256 ຖານສິບຫົກ 64 ໂຕອັກສອນ".into(),
    );
}

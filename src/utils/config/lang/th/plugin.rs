use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "plugin.usage".into(),
        "วิธีใช้: plugin <list|info|install|remove|trust|untrust|enable|disable|run> ...".into(),
    );

    m.insert("plugin.status.enabled".into(), "เปิดใช้".into());
    m.insert("plugin.status.disabled".into(), "ปิดใช้".into());
    m.insert("plugin.status.untrusted".into(), "ยังไม่ไว้ใจ".into());
    m.insert("plugin.status.modified".into(), "ถูกแก้ไข".into());

    m.insert("plugin.list_empty".into(), "ยังไม่ได้ติดตั้งปลั๊กอิน".into());
    m.insert("plugin.list_hint".into(), "ไดเรกทอรีปลั๊กอิน: {}".into());
    m.insert("plugin.list_header".into(), "ปลั๊กอิน ({}):".into());
    m.insert(
        "plugin.project_header".into(),
        "ปลั๊กอินของโปรเจกต์ ({}):".into(),
    );
    m.insert(
        "plugin.list_trust_hint".into(),
        "ไว้ใจปลั๊กอินด้วย 'plugin trust <id>' ก่อนรัน".into(),
    );

    m.insert("plugin.info_header".into(), "ปลั๊กอิน {}".into());
    m.insert("plugin.info_name".into(), "ชื่อ:".into());
    m.insert("plugin.info_version".into(), "เวอร์ชัน:".into());
    m.insert("plugin.info_abi".into(), "abi:".into());
    m.insert("plugin.info_status".into(), "สถานะ:".into());
    m.insert("plugin.info_path".into(), "พาธ:".into());
    m.insert("plugin.info_entry".into(), "entry:".into());
    m.insert("plugin.info_hash".into(), "sha256:".into());
    m.insert("plugin.info_description".into(), "เกี่ยวกับ:".into());
    m.insert("plugin.info_commands".into(), "คำสั่ง:".into());
    m.insert("plugin.info_project".into(), "โปรเจกต์:".into());
    m.insert("plugin.info_no_commands".into(), "(ไม่มีคำสั่ง)".into());

    m.insert(
        "plugin.installed".into(),
        "ติดตั้ง '{}' แล้ว (ยังไม่ไว้ใจ) ที่ {}".into(),
    );
    m.insert(
        "plugin.install_hint".into(),
        "ตรวจสอบแล้วเปิดใช้ด้วย: plugin trust {}".into(),
    );
    m.insert("plugin.install_error".into(), "plugin install: {}".into());
    m.insert("plugin.removed".into(), "ลบปลั๊กอิน '{}' แล้ว".into());
    m.insert(
        "plugin.project_remove".into(),
        "ปลั๊กอิน '{}' เป็นของโปรเจกต์นี้; ลบเองจาก .ntc/plugins".into(),
    );
    m.insert(
        "plugin.project_toggle".into(),
        "ปลั๊กอิน '{}' เป็นปลั๊กอินของโปรเจกต์; ยกเลิกความไว้ใจเพื่อปิดใช้".into(),
    );
    m.insert(
        "plugin.trusted_project".into(),
        "ไว้ใจปลั๊กอินของโปรเจกต์ '{}' แล้ว".into(),
    );
    m.insert(
        "plugin.untrusted_project".into(),
        "ยกเลิกความไว้ใจปลั๊กอินของโปรเจกต์ '{}' แล้ว".into(),
    );
    m.insert(
        "plugin.trusted".into(),
        "ไว้ใจ '{}' และเปิดใช้แล้ว (sha256 {}…)".into(),
    );
    m.insert("plugin.trust_commands".into(), "คำสั่ง: {}".into());
    m.insert(
        "plugin.command_help_header".into(),
        "คำสั่งปลั๊กอิน {}".into(),
    );
    m.insert("plugin.command_help_usage".into(), "วิธีใช้:".into());
    m.insert("plugin.command_help_about".into(), "เกี่ยวกับ:".into());
    m.insert("plugin.command_help_subcommands".into(), "คำสั่งย่อย:".into());
    m.insert("plugin.command_help_flags".into(), "แฟล็ก:".into());
    m.insert("plugin.command_help_long".into(), "รูปแบบยาว:".into());
    m.insert("plugin.info_direct".into(), "โดยตรง".into());
    m.insert("plugin.info_namespaced".into(), "มีเนมสเปซ".into());
    m.insert("plugin.trust_conflict".into(), "ไว้ใจ '{}' ไม่ได้: {}".into());
    m.insert(
        "plugin.trust_alias_conflict".into(),
        "ไว้ใจ '{}' ไม่ได้: คำสั่ง '{}' ชนกับนามแฝง run".into(),
    );
    m.insert(
        "plugin.untrusted".into(),
        "ยกเลิกความไว้ใจและปิดใช้ '{}' แล้ว".into(),
    );
    m.insert("plugin.trust_error".into(), "plugin {}: {}".into());
    m.insert("plugin.enabled".into(), "เปิดใช้ปลั๊กอิน '{}' แล้ว".into());
    m.insert("plugin.disabled".into(), "ปิดใช้ปลั๊กอิน '{}' แล้ว".into());

    m.insert(
        "plugin.not_installed".into(),
        "ยังไม่ได้ติดตั้งปลั๊กอิน '{}'".into(),
    );
    m.insert(
        "plugin.need_trust".into(),
        "ปลั๊กอิน '{}' ยังไม่ได้รับความไว้ใจ; รัน 'plugin trust {}' ก่อน".into(),
    );
    m.insert(
        "plugin.modified_trust".into(),
        "ปลั๊กอิน '{}' เปลี่ยนหลังไว้ใจ; รัน 'plugin trust {}' อีกครั้ง".into(),
    );
    m.insert(
        "plugin.disabled_state".into(),
        "ปลั๊กอิน '{}' ถูกปิดใช้; รัน 'plugin enable {}' ก่อน".into(),
    );
    m.insert(
        "plugin.unknown_command".into(),
        "ปลั๊กอิน '{}' ไม่มีคำสั่ง '{}'".into(),
    );
    m.insert("plugin.load_error".into(), "plugin {}: {}".into());
    m.insert("plugin.scan_error".into(), "ปลั๊กอินที่ {}: {}".into());
    m.insert("plugin.run_error".into(), "plugin {}: {}".into());
    m.insert(
        "plugin.exit_code".into(),
        "ปลั๊กอิน '{}' ออกด้วยรหัส {}".into(),
    );
    m.insert(
        "plugin.effect_chdir".into(),
        "plugin chdir '{}' ล้มเหลว: {}".into(),
    );
    m.insert(
        "plugin.not_a_source".into(),
        "'{}' ไม่ใช่ไดเรกทอรีหรือ URL ของ git".into(),
    );
    m.insert(
        "plugin.git_missing".into(),
        "แหล่ง URL ต้องใช้ git ({})".into(),
    );
    m.insert("plugin.clone_failed".into(), "โคลน '{}' ไม่ได้: {}".into());
    m.insert(
        "plugin.bad_hash".into(),
        "'{}' ไม่ใช่ SHA-256 ฐานสิบหก 64 ตัวอักษร".into(),
    );
}

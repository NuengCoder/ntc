use std::collections::HashMap;

pub(crate) fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.user.admin_only".into(),
        "ຄຳສັ່ງ user ຈັດການບັນຊີຜູ້ໃຊ້ຂອງລະບົບປະຕິບັດການ ແລະ ຕ້ອງລັນດ້ວຍສິດ root ຫຼື Administrator".into(),
    );
    m.insert(
        "cmd.user.cancel_create".into(),
        "ຍົກເລີກ - ຜູ້ໃຊ້ '{}' ບໍ່ຖືກສ້າງ".into(),
    );
    m.insert(
        "cmd.user.cancel_delete".into(),
        "ຍົກເລີກ - ຜູ້ໃຊ້ '{}' ບໍ່ຖືກລຶບ".into(),
    );
    m.insert("cmd.user.col_home".into(), "ໂຮມ".into());
    m.insert("cmd.user.col_last_login".into(), "ເຂົ້າລະບົບລ່າສຸດ".into());
    m.insert("cmd.user.col_locked".into(), "ລັອກ".into());
    m.insert("cmd.user.col_sudo".into(), "SUDO".into());
    m.insert("cmd.user.col_uid".into(), "UID".into());
    m.insert("cmd.user.col_user".into(), "ຊື່ຜູ້ໃຊ້".into());
    m.insert(
        "cmd.user.confirm_no_password".into(),
        "ຢືນຢັນສ້າງຜູ້ໃຊ້ '{}' ໂດຍບໍ່ມີລະຫັດຜ່ານບໍ?".into(),
    );
    m.insert("cmd.user.confirm_delete".into(), "ລຶບຜູ້ໃຊ້ '{}' ບໍ?".into());
    m.insert("cmd.user.created_named".into(), "ສ້າງຜູ້ໃຊ້ '{}' ແລ້ວ".into());
    m.insert("cmd.user.deleted".into(), "ລຶບຜູ້ໃຊ້ '{}' ແລ້ວ".into());
    m.insert("cmd.user.exists".into(), "ມີຜູ້ໃຊ້ '{}' ຢູ່ແລ້ວ - ບໍ່ໄດ້ສ້າງໃໝ່".into());
    m.insert(
        "cmd.user.invalid_name".into(),
        "'{}' ບໍ່ແມ່ນຊື່ຜູ້ໃຊ້ທີ່ລະບົບນີ້ຮັບ".into(),
    );
    m.insert(
        "cmd.user.invalid_password".into(),
        "ລະຫັດຜ່ານຕ້ອງມີ 1-128 ຕົວອັກສອນ ແລະ ບໍ່ມີຕົວອັກສອນຄວບຄຸມ - ຜູ້ໃຊ້ '{}' ບໍ່ຖືກສ້າງ".into(),
    );
    m.insert("cmd.user.io".into(), "ເກີດຂໍ້ຜິດພາດກັບບ່ອນເກັບຜູ້ໃຊ້: {}".into());
    m.insert(
        "cmd.user.legacy_notice".into(),
        "ພົບບັນຊີ ntc ແບບເກົ່າ - ລັນ 'user migrate' ເພື່ອສ້າງເປັນບັນຊີ OS".into(),
    );
    m.insert("cmd.user.list_empty".into(), "ບໍ່ພົບບັນຊີຜູ້ໃຊ້".into());
    m.insert(
        "cmd.user.locked".into(),
        "ຜູ້ໃຊ້ '{}' ຖືກລັອກ - ປົດລັອກດ້ວຍ 'user lock {} off'".into(),
    );
    m.insert(
        "cmd.user.login_cancelled".into(),
        "ຍົກເລີກການເຂົ້າລະບົບ - ບໍ່ໄດ້ອ່ານລະຫັດຜ່ານຂອງ '{}'".into(),
    );
    m.insert(
        "cmd.user.login_needs_root".into(),
        "ສະເພາະ root ເທົ່ານັ້ນທີ່ກວດລະຫັດຜ່ານຂອງບັນຊີອື່ນໄດ້ - ລັນ ntc ດ້ວຍສິດ root ຫຼື ເຂົ້າລະບົບດ້ວຍບັນຊີນັ້ນເອງ".into(),
    );
    m.insert(
        "cmd.user.logged_in".into(),
        "ກວດສອບລະຫັດຜ່ານຂອງຜູ້ໃຊ້ '{}' ຖືກຕ້ອງແລ້ວ".into(),
    );
    m.insert("cmd.user.lock_off".into(), "ປົດລັອກຜູ້ໃຊ້ '{}' ແລ້ວ".into());
    m.insert("cmd.user.lock_on".into(), "ລັອກຜູ້ໃຊ້ '{}' ແລ້ວ".into());
    m.insert(
        "cmd.user.migrate_archived".into(),
        "ຍ້າຍໄຟລ໌ບັນຊີເກົ່າໄປທີ່ {} ແລ້ວ".into(),
    );
    m.insert("cmd.user.migrate_created".into(), "ຍ້າຍຜູ້ໃຊ້ '{}' ແລ້ວ".into());
    m.insert(
        "cmd.user.migrate_empty".into(),
        "ບໍ່ມີບັນຊີ ntc ແບບເກົ່າທີ່ຕ້ອງຍ້າຍ".into(),
    );
    m.insert(
        "cmd.user.migrate_exists".into(),
        "ມີຜູ້ໃຊ້ '{}' ຢູ່ແລ້ວ - ຂ້າມ".into(),
    );
    m.insert(
        "cmd.user.migrate_local".into(),
        "ການຍ້າຍບັນຊີຕ້ອງໃຊ້ backend ບັນຊີ OS (ປິດ NTC_USER_BACKEND=local)".into(),
    );
    m.insert(
        "cmd.user.migrate_summary".into(),
        "ການຍ້າຍສຳເລັດ: ສ້າງ {} ລາຍການ, ລົ້ມເຫຼວ {} ລາຍການ".into(),
    );
    m.insert("cmd.user.migrate_would".into(), "ຈະສ້າງຜູ້ໃຊ້ '{}'".into());
    m.insert(
        "cmd.user.name_required".into(),
        "ບໍ່ໄດ້ລະບຸຊື່ຜູ້ໃຊ້ - ວິທີໃຊ້: user {}".into(),
    );
    m.insert("cmd.user.never".into(), "ບໍ່ເຄີຍ".into());
    m.insert(
        "cmd.user.no_password_account".into(),
        "ຜູ້ໃຊ້ '{}' ບໍ່ມີລະຫັດຜ່ານ - ຕັ້ງລະຫັດຜ່ານກ່ອນເຂົ້າລະບົບ".into(),
    );
    m.insert(
        "cmd.user.no_password_hint".into(),
        "ຍັງບໍ່ມີລະຫັດຜ່ານສຳລັບ '{}' - ການເຂົ້າລະບົບ ແລະ ການປົດລັອກຈະຖືກບລັອກຈົນກວ່າຈະຕັ້ງ".into(),
    );
    m.insert(
        "cmd.user.no_password_warning".into(),
        "ບໍ່ໄດ້ລະບຸລະຫັດຜ່ານ - ບັນຊີ '{}' ຈະບໍ່ມີລະຫັດຜ່ານ ແລະ ເຂົ້າລະບົບບໍ່ໄດ້ຈົນກວ່າຈະຕັ້ງ".into(),
    );

    m.insert("cmd.user.not_found".into(), "ບໍ່ພົບຜູ້ໃຊ້ '{}'".into());
    m.insert("cmd.user.off".into(), "ປິດ".into());
    m.insert("cmd.user.on".into(), "ເປີດ".into());
    m.insert(
        "cmd.user.password_empty".into(),
        "ລະຫັດຜ່ານຫວ່າງບໍ່ໄດ້ - ຜູ້ໃຊ້ '{}' ບໍ່ຖືກສ້າງ".into(),
    );
    m.insert(
        "cmd.user.password_mismatch".into(),
        "ລະຫັດຜ່ານບໍ່ກົງກັນ - ຜູ້ໃຊ້ '{}' ບໍ່ຖືກສ້າງ".into(),
    );
    m.insert("cmd.user.password_prompt".into(), "ລະຫັດຜ່ານ: ".into());
    m.insert(
        "cmd.user.permission_denied".into(),
        "ສິດບໍ່ພຽງພໍ - ລັນ ntc ດ້ວຍສິດ root ຫຼື Administrator".into(),
    );
    m.insert(
        "cmd.user.purge_warning".into(),
        "ການດຳເນີນການນີ້ຈະລຶບໂຮມໄດເຣກະທໍລີຂອງ '{}' ນຳ".into(),
    );
    m.insert("cmd.user.retype_prompt".into(), "ລະຫັດຜ່ານອີກຄັ້ງ: ".into());
    m.insert(
        "cmd.user.state_invalid".into(),
        "'{}' ບໍ່ແມ່ນສະຖານະ - ໃຊ້ on ຫຼື off".into(),
    );
    m.insert(
        "cmd.user.state_required".into(),
        "ບໍ່ໄດ້ລະບຸ on|off - ວິທີໃຊ້: user {}".into(),
    );
    m.insert(
        "cmd.user.sudo_off".into(),
        "ປິດສິດ sudo ຂອງຜູ້ໃຊ້ '{}' ແລ້ວ".into(),
    );
    m.insert(
        "cmd.user.sudo_on".into(),
        "ເປີດສິດ sudo ຂອງຜູ້ໃຊ້ '{}' ແລ້ວ".into(),
    );
    m.insert(
        "cmd.user.unknown_subcommand".into(),
        "ບໍ່ຮູ້ຈັກຄຳສັ່ງຍ່ອຍ '{}' ຂອງ user".into(),
    );
    m.insert(
        "cmd.user.unsupported".into(),
        "ລະບົບນີ້ບໍ່ສາມາດຈັດການບັນຊີ OS ໄດ້: {}".into(),
    );
    m.insert(
        "cmd.user.backend_error".into(),
        "ດຳເນີນການກັບບັນຊີລົ້ມເຫຼວ: {}".into(),
    );
    m.insert(
        "cmd.user.wrong_password".into(),
        "ລະຫັດຜ່ານບໍ່ຖືກຕ້ອງສຳລັບຜູ້ໃຊ້ '{}'".into(),
    );
}

use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("editor.already_root".into(), "ຢູ່ root ແລ້ວ".into());

    m.insert(
        "editor.auto_save_off".into(),
        "Auto-save on exit: OFF".into(),
    );

    m.insert("editor.auto_save_on".into(), "Auto-save on exit: ON".into());

    m.insert("editor.cleared_cursors".into(), "ລຶບ cursors ພິເສດແລ້ວ".into());

    m.insert("editor.clip_copied_chars".into(), "ສຳເນົາ {} chars".into());

    m.insert("editor.clip_copied_line".into(), "ສຳເນົາແຖວ".into());

    m.insert("editor.clip_cut_chars".into(), "ຕັດ {} chars".into());

    m.insert("editor.clip_cut_line".into(), "ຕັດແຖວ".into());

    m.insert("editor.clip_empty".into(), "Clipboard ວ່າງເປົ່າ".into());

    m.insert("editor.clip_yanked".into(), "yank ແຖວແລ້ວ".into());

    m.insert("editor.clipboard_empty".into(), "Clipboard ວ່າງເປົ່າ".into());

    m.insert("editor.image_saved".into(), "ວາງສຳເລັດແລ້ວ: {}".into());

    m.insert(
        "editor.image_paste_failed".into(),
        "ບໍ່ສາມາດບັນທຶກຮູບຈາກ clipboard: {}".into(),
    );

    m.insert("editor.nfe_image_empty".into(), "clipboard ບໍ່ມີຮູບພາບ".into());

    m.insert("editor.close_btn".into(), "x".into());

    m.insert("editor.cmd_already_at_root".into(), "ຢູ່ root ແລ້ວ".into());

    m.insert(
        "editor.cmd_auto_off".into(),
        "Auto-save on exit: OFF".into(),
    );

    m.insert("editor.cmd_auto_on".into(), "Auto-save on exit: ON".into());

    m.insert("editor.cmd_cd_prefix".into(), "cd:".into());

    m.insert("editor.cmd_color_off".into(), "Color: OFF".into());

    m.insert("editor.cmd_color_on".into(), "Color: ON".into());

    m.insert("editor.cmd_created_dir".into(), "ສ້າງໄດເຣັກທໍຣີແລ້ວ:".into());

    m.insert("editor.cmd_current_theme".into(), "theme ປັດຈຸບັນ:".into());

    m.insert(
        "editor.cmd_exited_hex".into(),
        "ອອກຈາກ hex mode (ການປ່ຽນແປງຖືກຍົກເລີກ)".into(),
    );

    m.insert(
        "editor.cmd_gos_only".into(),
        "gos: ມີພຽງ {} subdirectories".into(),
    );

    m.insert("editor.cmd_gos_usage".into(), "gos: ວິທີໃຊ້ gos <N>".into());

    m.insert(
        "editor.cmd_goto_usage".into(),
        "goto: ວິທີໃຊ້ goto <addr> ຫຼື goto 0x<hex>".into(),
    );

    m.insert(
        "editor.cmd_hex_save_failed".into(),
        "ບັນທຶກ Hex ລົ້ມເຫຼວ:".into(),
    );

    m.insert("editor.cmd_hex_saved".into(), "ບັນທຶກ Hex ແລ້ວ".into());

    m.insert("editor.cmd_jumped_to_line".into(), "ຂ້າມໄປແຖວ".into());

    m.insert("editor.cmd_jumped_to_offset".into(), "ຂ້າມໄປ offset".into());

    m.insert("editor.cmd_mkd_failed".into(), "mkd:".into());

    m.insert("editor.cmd_mkd_missing".into(), "mkd: ຂາດ operand".into());

    m.insert("editor.cmd_mkdir_failed".into(), "mkdir:".into());

    m.insert(
        "editor.cmd_mkdir_missing".into(),
        "mkdir: ຂາດ operand".into(),
    );

    m.insert("editor.cmd_mkf_failed".into(), "mkf:".into());

    m.insert("editor.cmd_mkf_missing".into(), "mkf: ຂາດ operand".into());

    m.insert("editor.cmd_no_cwd".into(), "ບໍ່ສາມາດໄດ້ໄດເຣັກທໍຣີປັດຈຸບັນ".into());

    m.insert("editor.cmd_no_subdirs".into(), "ບໍ່ມີ subdirectories".into());

    m.insert("editor.cmd_no_tp".into(), "ບໍ່ມີ teleport savepoints".into());

    m.insert("editor.cmd_not_dir".into(), "ບໍ່ແມ່ນໄດເຣັກທໍຣີ".into());

    m.insert("editor.cmd_not_exist".into(), "ບໍ່ມີຢູ່".into());

    m.insert("editor.cmd_removed".into(), "ລຶບແລ້ວ:".into());

    m.insert("editor.cmd_removed_dir".into(), "ລຶບໄດເຣັກທໍຣີແລ້ວ:".into());

    m.insert("editor.cmd_rmd".into(), "rmd:".into());

    m.insert("editor.cmd_rmd_missing".into(), "rmd: ຂາດ operand".into());

    m.insert("editor.cmd_rmf".into(), "rmf:".into());

    m.insert("editor.cmd_rmf_failed".into(), "rmf:".into());

    m.insert("editor.cmd_rmf_missing".into(), "rmf: ຂາດ operand".into());

    m.insert("editor.cmd_run_missing".into(), "run: ຂາດຄຳສັ່ງ".into());

    m.insert("editor.cmd_save_failed".into(), "ບັນທຶກລົ້ມເຫຼວ:".into());

    m.insert("editor.cmd_saved".into(), "ບັນທຶກແລ້ວ".into());

    m.insert(
        "editor.cmd_syntax_off".into(),
        "Syntax highlighting: OFF".into(),
    );

    m.insert(
        "editor.cmd_syntax_on".into(),
        "Syntax highlighting: ON".into(),
    );

    m.insert(
        "editor.cmd_theme_list_hint".into(),
        "ໃຊ້ 'theme list' ເພື່ອເບິ່ງ themes ທີ່ມີ.".into(),
    );

    m.insert("editor.cmd_theme_not_found".into(), "ບໍ່ພົບ theme".into());

    m.insert(
        "editor.cmd_theme_switched".into(),
        "ປ່ຽນເປັນ theme ແລ້ວ".into(),
    );

    m.insert("editor.cmd_themes".into(), "Themes:".into());

    m.insert("editor.cmd_touch_failed".into(), "touch:".into());

    m.insert(
        "editor.cmd_touch_missing".into(),
        "touch: ຂາດ operand".into(),
    );

    m.insert("editor.cmd_tp_add_error".into(), "tp-add:".into());

    m.insert("editor.cmd_tp_add_missing".into(), "tp-add: ຂາດຊື່".into());

    m.insert("editor.cmd_tp_added".into(), "ສ້າງ savepoint ແລ້ວ".into());

    m.insert("editor.cmd_tp_error".into(), "tp:".into());

    m.insert("editor.cmd_tp_jumped".into(), "teleport ໄປທີ່".into());

    m.insert("editor.cmd_tp_list".into(), "Teleports:".into());

    m.insert("editor.cmd_tp_not_found".into(), "ບໍ່ພົບ savepoint:".into());

    m.insert("editor.cmd_unknown".into(), "ຄຳສັ່ງບໍ່ຮູ້ຈັກ:".into());

    m.insert(
        "editor.cmd_visual_hint".into(),
        "Visual mode \u{2014} ກົດລູກສອນເພື່ອເລືອກ, Esc ເພື່ອອອກ".into(),
    );

    m.insert("editor.color_off".into(), "Color: OFF".into());

    m.insert("editor.color_on".into(), "Color: ON".into());

    m.insert("editor.compl_builtin".into(), "[built-in]".into());

    m.insert("editor.compl_math_abs".into(), "absolute value".into());

    m.insert(
        "editor.compl_math_acos".into(),
        "arccosine (radians)".into(),
    );

    m.insert(
        "editor.compl_math_acot".into(),
        "arccotangent (radians)".into(),
    );

    m.insert(
        "editor.compl_math_acsc".into(),
        "arccosecant (radians)".into(),
    );

    m.insert(
        "editor.compl_math_asec".into(),
        "arcsecant (radians)".into(),
    );

    m.insert("editor.compl_math_asin".into(), "arcsine (radians)".into());

    m.insert(
        "editor.compl_math_atan".into(),
        "arctangent (radians)".into(),
    );

    m.insert("editor.compl_math_avg".into(), "average of values".into());

    m.insert("editor.compl_math_ceil".into(), "ceiling (round up)".into());

    m.insert("editor.compl_math_cos".into(), "cosine (radians)".into());

    m.insert("editor.compl_math_cot".into(), "cotangent (radians)".into());

    m.insert("editor.compl_math_csc".into(), "cosecant (radians)".into());

    m.insert(
        "editor.compl_math_floor".into(),
        "floor (round down)".into(),
    );

    m.insert("editor.compl_math_ln".into(), "natural logarithm".into());

    m.insert("editor.compl_math_log10".into(), "base-10 logarithm".into());

    m.insert("editor.compl_math_log2".into(), "base-2 logarithm".into());

    m.insert("editor.compl_math_max".into(), "maximum of values".into());

    m.insert("editor.compl_math_min".into(), "minimum of values".into());

    m.insert("editor.compl_math_pow".into(), "power (x^y)".into());

    m.insert("editor.compl_math_rand".into(), "random number".into());

    m.insert("editor.compl_math_round".into(), "round to nearest".into());

    m.insert("editor.compl_math_sec".into(), "secant (radians)".into());

    m.insert("editor.compl_math_sin".into(), "sine (radians)".into());

    m.insert("editor.compl_math_sqrt".into(), "square root".into());

    m.insert("editor.compl_math_sum".into(), "sum of values".into());

    m.insert("editor.compl_math_tan".into(), "tangent (radians)".into());

    m.insert(
        "editor.compl_math_tobinary".into(),
        "convert to binary".into(),
    );

    m.insert(
        "editor.compl_math_todecimal".into(),
        "convert to decimal".into(),
    );

    m.insert(
        "editor.compl_math_tohb".into(),
        "convert to human-readable bytes".into(),
    );

    m.insert("editor.compl_math_tohex".into(), "convert to hex".into());

    m.insert(
        "editor.compl_math_tooctal".into(),
        "convert to octal".into(),
    );

    m.insert("editor.compl_other".into(), "[other]".into());

    m.insert("editor.compl_print_values".into(), "print value(s)".into());

    m.insert("editor.compl_return_value".into(), "return a value".into());

    m.insert("editor.completion_title".into(), "completions".into());

    m.insert("editor.copied_line".into(), "ສຳເນົາແຖວ".into());

    m.insert("editor.cut_line".into(), "ຕັດແຖວ".into());

    m.insert(
        "editor.edit_added_cursor".into(),
        "ເພີ່ມ cursor ແລ້ວ ({} ທັງໝົດ)".into(),
    );

    m.insert(
        "editor.edit_no_line_below".into(),
        "ບໍ່ມີແຖວທາງລຸ່ມໃຫ້ເພີ່ມ cursor".into(),
    );

    m.insert("editor.edit_already_selected".into(), "ເລືອກໄວ້ແລ້ວ".into());

    m.insert(
        "editor.edit_no_more_occurrences".into(),
        "ບໍ່ມີການເກີດຂຶ້ນອີກ".into(),
    );

    m.insert("editor.edit_wrap".into(), "wrap".into());

    m.insert(
        "editor.exited_hex".into(),
        "ອອກຈາກ hex mode (ການປ່ຽນແປງຖືກຍົກເລີກ)".into(),
    );

    m.insert(
        "editor.exited_multicursor".into(),
        "ອອກຈາກ multi-cursor mode ແລ້ວ".into(),
    );

    m.insert(
        "editor.ff_prompt_find_empty".into(),
        "ຊອກຫາ: ພິມເພື່ອຊອກຫາ...".into(),
    );

    m.insert("editor.ff_prompt_find_prefix".into(), "ຊອກຫາ:".into());

    m.insert("editor.ff_prompt_gs_prefix".into(), "gs:".into());

    m.insert(
        "editor.file_changed_reload".into(),
        "ໄຟລ໌ປ່ຽນແປງຈາກພາຍນອກ \u{2014} ໂຫຼດໃໝ່ແລ້ວ".into(),
    );

    m.insert("editor.gosc_exit_hint".into(), "0=exit ".into());

    m.insert(
        "editor.gosc_hint".into(),
        " Enter=go -N=back N Esc=close ".into(),
    );

    m.insert(
        "editor.gosc_title".into(),
        " gosc \u{2014} ນຳທາງຢ່າງຕໍ່ເນື່ອງ ".into(),
    );

    m.insert("editor.gs_loading".into(), " ກຳລັງຊອກ... {} ກະລຸນາລໍຖ້າ".into());

    m.insert("editor.hex_cannot_read".into(), "hex: ອ່ານໄຟລ໌ບໍ່ໄດ້: {}".into());

    m.insert(
        "editor.hex_mode_hint".into(),
        "Hex mode — 0-9/a-f ແກ້ໄຂ bytes  u=ຍົກເລີກ  Ctrl+R=ເຮັດຊ້ຳ  :=ຄຳສັ່ງ  Esc=ອອກ".into(),
    );

    m.insert("editor.hex_saved".into(), "ບັນທຶກ Hex ແລ້ວ".into());

    m.insert(
        "editor.hex_unsaved".into(),
        "ມີການປ່ຽນແປງ Hex ທີ່ຍັງບໍ່ທັນບັນທຶກ. ໃຊ້ :w ເພື່ອບັນທຶກ, :q! ເພື່ອຍົກເລີກ.".into(),
    );

    m.insert(
        "editor.hex_unsaved_warning".into(),
        "ມີການປ່ຽນແປງ Hex ທີ່ຍັງບໍ່ທັນບັນທຶກ. ໃຊ້ :w ເພື່ອບັນທຶກ, :q! ເພື່ອຍົກເລີກ.".into(),
    );

    m.insert(
        "editor.hint_command_actions".into(),
        "Enter=exec Esc=cancel".into(),
    );

    m.insert(
        "editor.hint_command_nav".into(),
        "cd|back|gos|gs|mkdir|touch|ne|tp|tp-add".into(),
    );

    m.insert(
        "editor.hint_file_finder_results".into(),
        "results \u{2191}\u{2193}=nav Enter=open Esc=close".into(),
    );

    m.insert("editor.hint_find".into(), "ຊອກຫາ: {}".into());

    m.insert("editor.hint_find_prefix".into(), "ຊອກຫາ \u{2014}".into());

    m.insert("editor.hint_gosc".into(), "ໄປທີ່: {}".into());

    m.insert("editor.hint_gosc_close".into(), "Esc=close".into());

    m.insert(
        "editor.hint_gosc_nav".into(),
        "dirs ພິມເລກ+Enter=nav 0=exit".into(),
    );

    m.insert("editor.hint_gosc_prefix".into(), "gosc \u{2014}".into());

    m.insert("editor.hint_gs_close".into(), "Esc=close".into());

    m.insert("editor.hint_gs_done".into(), "ສຳເລັດ: {} matches".into());

    m.insert("editor.hint_gs_done_prefix".into(), "gs \u{2014}".into());

    m.insert(
        "editor.hint_gs_loading".into(),
        "gs \u{2014} ກຳລັງຊອກຫາ...".into(),
    );

    m.insert(
        "editor.hint_help".into(),
        " Help \u{2014} Esc/q=close \u{2191}\u{2193}=scroll".into(),
    );

    m.insert(
        "editor.hint_hex_actions".into(),
        "0-9/a-f=edit u=undo ^R=redo :=cmd :w=save Esc=exit".into(),
    );

    m.insert(
        "editor.hint_hex_edit".into(),
        "Hex edit — ພິມ hex bytes".into(),
    );

    m.insert("editor.hint_insert".into(), " Insert mode — Esc=normal ^S=save ^Z=undo ^R=redo ^D=multi ^F=find ^N=files ^V=ວາງຂໍ້ຄວາມ ^P/Alt+V=ວາງຮູບ ^T=term ^G=gmode ^E=nfe ^W=visual ^:=cmd".into());

    m.insert("editor.hint_insert_msg".into(), " Esc=normal".into());

    m.insert(
        "editor.hint_insert_multi".into(),
        " Insert* \u{2014} Esc=exit multi-cursor ^D=nextOcc".into(),
    );

    m.insert(
        "editor.hint_insert_multi_msg".into(),
        " Esc=exit multi-cursor".into(),
    );

    m.insert("editor.hint_jump".into(), "ໄປທີ່ແຖວ \u{2014}".into());

    m.insert(
        "editor.hint_jump_actions".into(),
        "Enter=jump Esc=cancel".into(),
    );

    m.insert("editor.hint_gmode".into(), "g".into());

    m.insert("editor.hint_gmode_actions".into(), "t/T=tabs qt/aqt=close N=goto q=exit u=undo r=redo n=file m=dir gi=insert gv=visual ge=nfe Enter=run Esc=cancel".into());

    m.insert(
        "editor.gmode_unknown".into(),
        "Unknown gmode command: '{}'".into(),
    );

    m.insert("editor.hint_normal".into(), " ?=help  i=insert v=visual f=find b=files e=nfe t=term g=gmode n=save c=copy Sh=select :cmd 0=exit".into());

    m.insert(
        "editor.hint_normal_msg".into(),
        " ?=help  i=insert v=visual :cmd 0=exit".into(),
    );

    m.insert("editor.hint_query".into(), "Query: {}".into());

    m.insert("editor.hint_query_actions".into(), "Actions: /s next, /l goto, /sa all, /sal lines, /sl line, /rp replace, /add, /set, /upper, /lower, /qal, /c clear".into());

    m.insert("editor.hint_query_prefix".into(), "/{} — {}".into());

    m.insert("editor.hint_results".into(), "Results: {}".into());

    m.insert(
        "editor.hint_results_so_far".into(),
        "Results: {} so far".into(),
    );

    m.insert(
        "editor.hint_run_empty".into(),
        "Run output \u{2014} (empty)".into(),
    );

    m.insert(
        "editor.hint_run_entry".into(),
        "Enter=exec Esc=cancel".into(),
    );

    m.insert(
        "editor.hint_run_output".into(),
        "Run output \u{2014} lines".into(),
    );

    m.insert(
        "editor.hint_run_scroll".into(),
        ":=cmd \u{2191}\u{2193}/j/k=scroll Esc=close".into(),
    );

    m.insert("editor.hint_search".into(), "ຊອກຫາ:".into());

    m.insert(
        "editor.hint_search_actions".into(),
        "Enter=next Shift+Enter=prev Esc=close".into(),
    );

    m.insert(
        "editor.hint_term_actions".into(),
        "lines PgUp/PgDn=scroll Ctrl+Shift+C=copy Ctrl+C=interrupt".into(),
    );

    m.insert("editor.hint_term_close".into(), "Esc/q=close".into());

    m.insert("editor.hint_term_exited".into(), "Terminal exited".into());

    m.insert("editor.hint_term_lines".into(), "Terminal \u{2014}".into());

    m.insert("editor.hint_terminal".into(), "Terminal — {} — {}".into());

    m.insert(
        "editor.hint_visual".into(),
        " hjkl=move Sh=select a=all c=copy x=cut y=yank p=paste Esc=exit".into(),
    );

    m.insert(
        "editor.hint_visual_no_msg".into(),
        " Visual mode — hjkl/arrows move · Shift selects · a=all c=copy x=cut y=yank p=paste"
            .into(),
    );

    m.insert("editor.hover_title".into(), " info ".into());

    m.insert(
        "editor.hyper_created".into(),
        "ສ້າງ Hyper project '{}' ສຳເລັດ!".into(),
    );

    m.insert(
        "editor.hyper_creating".into(),
        "ກຳລັງສ້າງ hyper project '{}' (C)...".into(),
    );

    m.insert(
        "editor.hyper_dir_exists".into(),
        "ໄດເຣັກທໍຣີ '{}' ມີຢູ່ແລ້ວ.".into(),
    );

    m.insert(
        "editor.hyper_name_with_ext".into(),
        "ຊື່ໂຄງການ '{}' ມີສ່ວນຂະຫຍາຍ. ໃຊ້ຊື່ທີ່ບໍ່ມີຈຸດ.".into(),
    );

    m.insert(
        "editor.hyper_unsupported_lang".into(),
        "ພາສາ '{}' ບໍ່ຮອງຮັບ. ຮອງຮັບພຽງ 'c' ເທົ່ານັ້ນ.".into(),
    );

    m.insert("editor.line_deleted".into(), "ລຶບແຖວແລ້ວ".into());

    m.insert("editor.line_selected".into(), "ເລືອກແຖວແລ້ວ".into());

    m.insert("editor.line_yanked".into(), "yank ແຖວແລ້ວ".into());

    m.insert("editor.max_tabs".into(), "Max tabs ({}) reached".into());

    m.insert("editor.mkd_missing".into(), "mkd: ຂາດ operand".into());

    m.insert("editor.mkdir_missing".into(), "mkdir: ຂາດ operand".into());

    m.insert("editor.mkf_missing".into(), "mkf: ຂາດ operand".into());

    m.insert("editor.mode.command".into(), "[Command]".into());

    m.insert("editor.mode.finder".into(), "[Finder]".into());

    m.insert("editor.help_screen".into(), " ໂໝດ NORMAL (verbs + motion)\n i=insert v=visual q=query x=save n=file m=dir c=copy e=nfe f=find b=files t=term u=encoding g=gmode :=cmd ?=help 0=exit(ຖາມຖ້າບໍ່ save)\n hjkl/awsd/ລູກສອນ ເລື່ອນ \u{B7} Home/End ຕົ້ນ/ທ້າຍແຖວ \u{B7} PgUp/PgDn ເລื่อนໜ້າ \u{B7} ^J=jump\n\n GMODE (ກົດ g ພິມ Enter)\n t/T=ແທັບຖັດໄປ/ກ່ອນໜ້າ qt=ປິດແທັບ aqt=ປິດທັງໝົດ ໂຕເລກ=ຂ້າມ q=ອອກ gi=insert gv=visual ge=nfe Esc=cancel\n\n NFE SIDEBAR (ກົດ e)\n hjkl/ລູກສອນ/wasd ເລື່ອນ \u{B7} Enter=ເຂົ້າdir/ເປີດໄຟລ໌(ຢູ່ຕໍ່) \u{B7} i=insert v=visual \u{B7} ^P/Alt+V=ວາງຮູບ · Esc=ກັບ\n\n ໂໝດ INSERT (ແກ້ໄຂ)\n ພິມເພື່ອແຊກ \u{B7} ລູກສອນເລื่อน \u{B7} Esc=normal ^S=save ^Z=undo ^R=redo ^D=multi ^F=find ^N=files ^V=ວາງຂໍ້ຄວາມ ^P/Alt+V=ວາງຮູບ ^T=term ^G=gmode ^E=nfe ^W=visual ^:=cmd \u{B7} Home/End ຕົ້ນ/ທ້າຍ \u{B7} PgUp/PgDn ເລื่อนໜ້າ \u{B7} F3/Sh+F3 find ຖັດໄປ/ກ່ອນໜ້າ\n\n ໂໝດ VISUAL (ເລືອກ)\n hjkl/ລູກສອນ ເລื่อน (Shift ເລືອກ) \u{B7} Alt+hjkl/ລູກສອນ ຍ້າຍ selection (j/k) ຫຼື indent (h/l) \u{B7} a=select-all toggle c=copy x=cut y=yank p=paste :=cmd e=nfe f=find g=gmode \u{B7} Esc=exit\n\n ໂໝດ COMMAND\n :<number> ໄປທີ່ເລກແຖວ\n :l N ຫຼື :line N ໄປທີ່ແຖວ N\n :q ຫຼື :quit ອອກ editor (ພ້ອມຖາມບັນທຶກ)\n :wq ບັນທຶກ ແລະ ອອກ\n :w ຫຼື :write ບັນທຶກໄຟລ໌\n :auto on ເປີດ auto-save\n :auto off ປິດ auto-save\n :syntax on ເປີດ syntax highlighting\n :syntax off ປິດ syntax highlighting\n :color on|off ເປີດ/ປິດສີ\n :cd <path> ປ່ຽນໄດເຣັກທໍຣີ (Navigator)\n :back [N] ໄປທີ່ໄດເຣັກທໍຣີ parent (N ລະດັບ)\n :gos <N> ນຳທາງໄປທີ່ subdirectory ທີ N\n :gosc ລາຍຊື່ subdirectories ແບບມີເລກ\n :mkdir <dir> ສ້າງໄດເຣັກທໍຣີ\n :mkd <dir> ສ້າງໄດເຣັກທໍຣີ (alias ຂອງ :mkdir)\n :touch <file> ສ້າງໄຟລ໌ໃໝ່\n :mkf <file> ສ້າງໄຟລ໌ໃໝ່ (alias ຂອງ :touch)\n :rmd <target> ລຶບໄດເຣັກທໍຣີແບບ recursive\n :rmf <target> ບັງຄັບລຶບໄຟລ໌ ຫຼື ໄດເຣັກທໍຣີ\n :rnmf <src> <dst> ປ່ຽນຊື່ໄຟລ໌\n :rnmd <src> <dst> ປ່ຽນຊື່ໄດເຣັກທໍຣີ\n :ne <file> ນຳທາງ ແລະ ແກ້ໄຂ (ສ້າງຖ້າບໍ່ມີ)\n :ne . ສະແດງ CWD ໃນ sidebar\n :e ເປີດ file explorer (nfe)\n :theme <name> ປ່ຽນ theme ດ້ວຍຊື່\n :theme list ລາຍຊື່ themes ທີ່ມີ\n :theme ສະແດງ theme ປັດຈຸບັນ\n :git diff ຫຼື :gd ສະແດງ git diff ຂອງໄຟລ໌ປັດຈຸບັນ\n :git blame ຫຼື :blame ສະແດງ blame ຂອງແຖວປັດຈຸບັນ\n :tp <name> ຂ້າມໄປທີ່ teleport savepoint\n :tp-add <name> ບັນທຶກ CWD ເປັນ teleport\n :gs <pattern> ຊອກຫາເນື້ອໃນໄຟລ໌ທົ່ວໂຄງການ\n :run <command> ເຮັດວຽກຄຳສັ່ງໃນ run panel ແບບຖາວອນ\n Esc ຍົກເລີກ\n\n ໂໝດ QUERY (q ໃນ Normal, Ctrl+Alt+Q ໃນ Insert, :x ໃນ Command — / ບໍ່ຕ້ອງໃສ່ / ກໍໄດ້)\n /s 'text' ເລືອກບ່ອນຕໍ່ໄປຫຼັງ cursor (ວົນ); /s ເປົ່າ ເລືອກຄຳໃຕ້ cursor\n /l N ໄປຫາແຖວ N (cursor ໄປຕົ້ນແຖວ)\n /sa 'text' ເລືອກທຸກບ່ອນໃນບັຟເຟີ\n /sal ເລືອກທຸກແຖວ\n /sl N ເລືອກແຖວ N; /sl A B ໄລຍະ A..B (ສະຫຼັບໄດ້); /sl A , B , … ເລືອກແຖວແຍກ\n /rp <find> <replace> ແທນທີ່ໃນການເລືອກ (ຕ້ອງເລືອກກ່ອນ; ຫຼາຍຄຳໃສ່ '...' : /rp 'a b' 'c')\n /add <text> to #end|#start|#hm ເພີ່ມຂໍ້ຄວາມໃນແຖວທີ່ເລືອກ (ຕ້ອງເລືອກກ່ອນ)\n /rm <text> from #end|#start|#hm ລຶບ prefix/suffix ໃນແຖວທີ່ເລືອກ (ຕ້ອງເລືອກກ່ອນ)\n /set <pat> to #end|#start|#hm ຈັດແນວການເກີດຄັ້ງທຳອິດ (ຕ້ອງເລືອກກ່ອນ)\n /c | /cs ລຶບການເລືອກ\n /up ປ່ຽນການເລືອກເປັນຕົວພິມໃຫຍ່ (/upper alias ຕ້ອງມີການເລືອກ)\n /low ປ່ຽນການເລືອກເປັນຕົວພິມນ້ອຍ (/lower alias ຕ້ອງມີການເລືອກ)\n /qal add <n> <q> ເພີ່ມ query alias (ຕ.ຢ. /qal sw /rp ${1} ${2}; s/l/sa/sal/sl/rp/c ເປັນຊື່ສະຫງວນ)\n /qal rm <n> ລຶບ alias\n /qal info <n> ສະແດງ alias\n /qal edit <n> <q> ອັບເດດ alias\n /qal rnm <a> to <b> ປ່ຽນຊື່ alias\n /qal list ລາຍຊື່ aliases\n <name> [args] ເຮັດວຽກ alias ໂດຍກົງ (ບໍ່ຕ້ອງ /)\n /undo ຍົກເລີກ\n /redo ເຮັດຊ້ຳ\n /exit /quit /Esc ອອກ Query Mode\n ; ຕໍ່ຫຼາຍຄຳສັ່ງ\n ${1} ${2} alias positional params\n ${1:-default} alias param ພ້ອມຄ່າເລີ່ມຕົ້ນ\n ${1[]} alias array param (args ທີ່ເຫຼືອທັງໝົດ)\n\n TERMINAL / RUN PANEL\n Ctrl+T ສະຫຼັບ terminal panel\n :run <command> ເຮັດວຽກຄຳສັ່ງ, ເປີດ run panel ແບບຖາວອນ\n ຄລິກ panel ເພື່ອໂຟກັສ, ຄລິກ editor ເພື່ອກັບຄືນ\n Esc (ໃນ panel) run: ປິດ | terminal: ກັບຄືນ editor\n drag \u{2500}\u{2500}\u{2500} row resize panel height".into());

    m.insert("editor.mode.insert".into(), "[Insert]".into());

    m.insert("editor.mode.normal".into(), "[Normal]".into());

    m.insert("editor.mode.visual".into(), "[Visual]".into());

    m.insert("editor.mode.gosc".into(), "[Gosc]".into());

    m.insert("editor.mode.help".into(), "[Help]".into());

    m.insert("editor.mode.hex".into(), "[HEX]".into());

    m.insert("editor.mode.insert_star".into(), "[Insert *]".into());

    m.insert("editor.mode.jump".into(), "[Jump]".into());

    m.insert("editor.mode.query".into(), "[Query]".into());

    m.insert("editor.mode.run".into(), "[Run]".into());

    m.insert("editor.mode.search".into(), "[Search]".into());

    m.insert("editor.mode.term".into(), "[Term]".into());

    m.insert(
        "editor.mode_cleared_cursors".into(),
        "ລຶບ cursors ພິເສດແລ້ວ".into(),
    );

    m.insert("editor.mode_command".into(), "[Command]".into());

    m.insert(
        "editor.mode_exited_multi".into(),
        "ອອກຈາກ multi-cursor mode ແລ້ວ".into(),
    );

    m.insert("editor.mode_finder".into(), "[Finder]".into());

    m.insert("editor.mode_gosc".into(), "[Gosc]".into());

    m.insert("editor.mode_git_diff".into(), "[GitDiff]".into());

    m.insert(
        "editor.git_no_diff".into(),
        "git: ບໍ່ມີຄວາມແຕກຕ່າງຂອງໄຟລ໌ນີ້".into(),
    );

    m.insert(
        "editor.git_no_blame".into(),
        "git: ບໍ່ມີຂໍ້ມູນ blame ສຳລັບບັນທັດນີ້".into(),
    );

    m.insert(
        "editor.git_disabled".into(),
        "ປິດ git integration ແລ້ວ (config git ON ເພື່ອເປີດ)".into(),
    );

    m.insert("editor.git_quit_hint".into(), "Esc/q ເພື່ອປິດ".into());

    m.insert("editor.mode_help".into(), "[Help]".into());

    m.insert("editor.mode_hex".into(), "[HEX]".into());

    m.insert("editor.mode_insert".into(), "[Insert]".into());

    m.insert("editor.mode_insert_multi".into(), "[Insert *]".into());

    m.insert("editor.mode_jump".into(), "[Jump]".into());

    m.insert(
        "editor.mode_jump_range".into(),
        "ແຖວ {} ເກີນຂອບເຂດ (1-{})".into(),
    );

    m.insert("editor.mode_normal".into(), "[Normal]".into());

    m.insert("editor.mode_gmode".into(), "[Gmode]".into());

    m.insert("editor.mode_nfe".into(), "[Nfe]".into());

    m.insert("editor.hint_nfe".into(), " hjkl/wasd/ລູກສອນ ເລື່ອນ · Enter ເປີດ · g/: file|dir|line · n ສ້າງຟາຍ · m ສ້າງ directories · r ເປັນຊື່ · d ລຶບ · i/v ແກ້ໄຂ · ^P/Alt+V=ວາງຮູບ · :=ຂະໜາด/Tabs · Esc ກັບ".into());

    m.insert(
        "editor.hint_nfe_cmd_actions".into(),
        "Enter=apply Esc=cancel · :i/:v edit".into(),
    );

    m.insert("editor.nfe_unknown".into(), "Unknown nfe command: '{}' (try size full|def|N% | n <file> | m <dir> | rmd <dir> | rmf <file> | i | v)".into());

    m.insert("editor.nfe_file_jumped".into(), "ໄປທີ່ຟາຍ: {}".into());

    m.insert("editor.nfe_dir_jumped".into(), "ໄປທີ່ໂຟນເດີ: {}".into());

    m.insert("editor.nfe_line_jumped".into(), "ໄປທີ່ແຖວ {}".into());

    m.insert(
        "editor.nfe_cmd_usage".into(),
        "ການໃຊ້: file <ຊື່ຟາຍ> | dir <ຊື່ໂຟນເດີ> | line <+N|-N|N>".into(),
    );

    m.insert(
        "editor.nfe_rm_usage".into(),
        "Usage: rmd <dir> | rmf <file> (relative to sidebar root)".into(),
    );

    m.insert(
        "editor.nfe_rmd_not_dir".into(),
        "Not a directory: {}".into(),
    );

    m.insert(
        "editor.nfe_rmf_is_dir".into(),
        "Is a directory (use rmd): {}".into(),
    );

    m.insert("editor.nfe_rm_not_exist".into(), "Not found: {}".into());

    m.insert("editor.nfe_removed".into(), "Removed: {}".into());

    m.insert("editor.nfe_rm_failed".into(), "Remove failed: {}".into());

    m.insert(
        "editor.nfe_rm_has_unsaved".into(),
        "Unsaved edits in '{}' — save first".into(),
    );

    m.insert(
        "editor.nfe_new_usage".into(),
        "Usage: n <file> | m <dir> (relative to sidebar root)".into(),
    );

    m.insert("editor.nfe_created_file".into(), "Created file: {}".into());

    m.insert(
        "editor.nfe_created_dir".into(),
        "Created directory: {}".into(),
    );

    m.insert(
        "editor.nfe_create_exists".into(),
        "Already exists: {}".into(),
    );

    m.insert(
        "editor.nfe_create_failed".into(),
        "Create failed: {}".into(),
    );

    m.insert(
        "editor.nfe_size_usage".into(),
        "Usage: size full|def|N% (got '{}')".into(),
    );

    m.insert("editor.nfe_size_set".into(), "Sidebar width: {}".into());

    m.insert("editor.nfe_size_default".into(), "default (30 cols)".into());

    m.insert("editor.nfe_size_full".into(), "full".into());

    m.insert("editor.mode_query".into(), "[Query]".into());

    m.insert("editor.mode_run".into(), "[Run]".into());

    m.insert("editor.mode_run_err".into(), "run: {}".into());

    m.insert("editor.mode_search".into(), "[Search]".into());

    m.insert(
        "editor.mode_search_count".into(),
        "[ຄົ້ນຫາ] {} (ພົບ {} ລາຍການ)".into(),
    );

    m.insert("editor.mode_term_copied".into(), "ສຳເນົາ {} chars".into());

    m.insert("editor.mode_terminal".into(), "[Term]".into());

    m.insert(
        "editor.mode_terminal_err".into(),
        "Terminal error: {}".into(),
    );

    m.insert("editor.mode_visual".into(), "[Visual]".into());

    m.insert(
        "editor.mode_visual_start".into(),
        "Visual mode — ກົດລູກສອນເພື່ອເລືອກ, Esc ເພື່ອອອກ".into(),
    );

    m.insert(
        "editor.mode_zoom_hint".into(),
        "Zoom: Ctrl++ / Ctrl+- ໃນ terminal emulator".into(),
    );

    m.insert("editor.modified_marker".into(), " \u{25CF}".into());

    m.insert("editor.mouse_closed_all".into(), "ປິດແທັບທັງໝົດແລ້ວ".into());

    m.insert("editor.nav_line_selected".into(), "ເລືອກແຖວແລ້ວ".into());

    m.insert("editor.nav_selected_all".into(), "ເລືອກທັງໝົດແລ້ວ".into());

    m.insert(
        "editor.nav_split_cursor".into(),
        "ແຍກ cursor ({} ທັງໝົດ)".into(),
    );

    m.insert("editor.no_subdirs".into(), "ບໍ່ມີ subdirectories".into());

    m.insert(
        "editor.no_teleports".into(),
        "ບໍ່ມີ teleport savepoints".into(),
    );

    m.insert("editor.nothing_redo".into(), "ບໍ່ມີຫຍັງໃຫ້ redo".into());

    m.insert("editor.nothing_undo".into(), "ບໍ່ມີຫຍັງໃຫ້ undo".into());

    m.insert("editor.opened_file".into(), "ເປີດ {} ແລ້ວ".into());

    m.insert("editor.panel_executing".into(), "EXECUTING:".into());

    m.insert("editor.panel_lines".into(), "lines".into());

    m.insert("editor.panel_run".into(), "RUN:".into());

    m.insert(
        "editor.panel_run_hint".into(),
        "j/k scroll, Esc/q close".into(),
    );

    m.insert("editor.panel_run_output".into(), "RUN OUTPUT".into());

    m.insert("editor.panel_terminal".into(), "TERMINAL".into());

    m.insert("editor.pattern_not_found".into(), "ບໍ່ພົບ pattern: {}".into());

    m.insert(
        "editor.query_add_format".into(),
        "ຮູບແບບ: /add <text> to #end|#start|#hm".into(),
    );

    m.insert(
        "editor.query_add_position".into(),
        "ຕຳແໜ່ງຕ້ອງເປັນ #end, #start, ຫຼື #hm".into(),
    );

    m.insert(
        "editor.query_add_usage".into(),
        "/add <text> to #end|#start|#hm".into(),
    );

    m.insert("editor.query_added_text".into(), "ເພີ່ມຂໍ້ຄວາມໃສ່ {} ແຖວ".into());

    m.insert(
        "editor.query_rm_usage".into(),
        "/rm <text> from #end|#start|#hm".into(),
    );

    m.insert(
        "editor.query_rm_format".into(),
        "ຮູບແບບ: /rm <text> from #end|#start|#hm".into(),
    );

    m.insert(
        "editor.query_removed_text".into(),
        "ລຶບອອກຈາກ {} ແຖວ, ຂ້າມ {}".into(),
    );

    m.insert(
        "editor.hint_create_actions".into(),
        "Enter=create Esc=cancel".into(),
    );

    m.insert(
        "editor.term_run_usage".into(),
        "Usage: ! <command> (run in terminal)".into(),
    );

    m.insert(
        "editor.query_z_usage".into(),
        "/z [#hm|#end|#start] (default #hm)".into(),
    );

    m.insert(
        "editor.query_cursors_added".into(),
        "Added {} cursor(s)".into(),
    );

    m.insert(
        "editor.visual_dedent_blocked".into(),
        "Alt+h ຕ້ອງການ indent ທຸກແຖວທີ່ເລືອກ".into(),
    );

    m.insert(
        "editor.query_alias_not_found".into(),
        "ບໍ່ພົບ alias: {}".into(),
    );

    m.insert(
        "editor.query_empty_pattern".into(),
        "find pattern ວ່າງເປົ່າ".into(),
    );

    m.insert("editor.query_l_usage".into(), "/l <ແຖວ> — ໄປຫາແຖວ".into());

    m.insert(
        "editor.query_lowercased".into(),
        "ປ່ຽນການເລືອກເປັນຕົວພິມນ້ອຍແລ້ວ".into(),
    );

    m.insert(
        "editor.query_no_matches".into(),
        "ບໍ່ພົບລາຍການທີ່ກົງກັບ '{}'".into(),
    );

    m.insert(
        "editor.query_no_pattern_matches".into(),
        "ບໍ່ມີແຖວທີ່ມີ '{}'".into(),
    );

    m.insert(
        "editor.query_qal_add_usage".into(),
        "/qal add <name> <query>".into(),
    );

    m.insert("editor.query_qal_added".into(), "ເພີ່ມ alias '{}' ແລ້ວ".into());

    m.insert(
        "editor.query_qal_edit_usage".into(),
        "/qal edit <name> <new_query>".into(),
    );

    m.insert(
        "editor.query_qal_exists".into(),
        "ມີ alias '{}' ແລ້ວ (ໃຊ້ /qal edit)".into(),
    );

    m.insert(
        "editor.query_qal_help".into(),
        "/qal: add|rm|info|edit|rnm|list|run".into(),
    );

    m.insert(
        "editor.query_qal_info_usage".into(),
        "/qal info <name>".into(),
    );

    m.insert("editor.query_qal_list".into(), "Aliases: {}".into());

    m.insert(
        "editor.query_qal_no_aliases".into(),
        "ບໍ່ມີ query aliases".into(),
    );

    m.insert("editor.query_qal_not_found".into(), "ບໍ່ພົບ alias '{}'".into());

    m.insert(
        "editor.query_qal_removed".into(),
        "ລຶບ alias '{}' ແລ້ວ".into(),
    );

    m.insert("editor.query_qal_reserved".into(), "ຊື່ສະຫງວນ: '{}'".into());

    m.insert(
        "editor.query_qal_renamed".into(),
        "ປ່ຽນຊື່ '{}' ເປັນ '{}'".into(),
    );

    m.insert("editor.query_qal_rm_usage".into(), "/qal rm <name>".into());

    m.insert(
        "editor.query_qal_rnm_usage".into(),
        "/qal rnm <old> to <new>".into(),
    );

    m.insert(
        "editor.query_qal_updated".into(),
        "ອັບເດດ alias '{}' ແລ້ວ".into(),
    );

    m.insert(
        "editor.query_replace_format".into(),
        "ຮູບແບບ: /p <find> to <replace>".into(),
    );

    m.insert(
        "editor.query_replace_usage".into(),
        "/p <find> to <replace>".into(),
    );

    m.insert(
        "editor.query_replaced_count".into(),
        "ແທນທີ່ {} ບ່ອນແລ້ວ".into(),
    );

    m.insert(
        "editor.query_rp_usage".into(),
        "/rp <find> <replace> — ແທນທີ່ໃນການເລືອກ".into(),
    );

    m.insert(
        "editor.query_s_usage".into(),
        "/s \"text\" — ເລືອກບ່ອນຕໍ່ໄປ (/s ເປົ່າ = ຄຳໃຕ້ cursor)".into(),
    );

    m.insert(
        "editor.query_sa_usage".into(),
        "/sa \"text\" — ເລືອກທຸກບ່ອນ".into(),
    );

    m.insert(
        "editor.query_selected_all_lines".into(),
        "ເລືອກທຸກແຖວແລ້ວ".into(),
    );

    m.insert("editor.query_selected_line".into(), "ເລືອກແຖວ {} ແລ້ວ".into());

    m.insert(
        "editor.query_selected_lines".into(),
        "ເລືອກ {} ແຖວແລ້ວ".into(),
    );

    m.insert(
        "editor.query_selected_lines_range".into(),
        "ເລືອກແຖວ {}-{} ແລ້ວ".into(),
    );

    m.insert(
        "editor.query_selected_next".into(),
        "ເລືອກ '{}' ຕໍ່ໄປແລ້ວ".into(),
    );

    m.insert(
        "editor.query_selected_occurrences".into(),
        "ເລືອກ {} ບ່ອນຂອງ '{}' ແລ້ວ".into(),
    );

    m.insert("editor.query_selected_word".into(), "ເລືອກຄຳແລ້ວ".into());

    m.insert(
        "editor.query_selection_cleared".into(),
        "ລຶບການເລືອກແລ້ວ".into(),
    );

    m.insert(
        "editor.query_selection_required".into(),
        "ຕ້ອງເລືອກກ່ອນ (ເລືອກດ້ວຍ /s, /sa, /sl ຫຼື /sal)".into(),
    );

    m.insert(
        "editor.query_set_alignment".into(),
        "ຈັດຮຽງ {} ແຖວແລ້ວ".into(),
    );

    m.insert(
        "editor.query_set_format".into(),
        "ຮູບແບບ: /set <pattern> to #end|#start|#hm".into(),
    );

    m.insert(
        "editor.query_set_usage".into(),
        "/set <pattern> to #end|#start|#hm".into(),
    );

    m.insert(
        "editor.query_sl_usage".into(),
        "/sl <ແຖວ> [ແຖວ] | <ແຖວ> , ... — ເລືອກແຖວ".into(),
    );

    m.insert("editor.query_unknown".into(), "ບໍ່ຮູ້ຈັກ query: {}".into());

    m.insert(
        "editor.query_upper_lower_required".into(),
        "ເລືອກຂໍ້ຄວາມກ່ອນປ່ຽນຕົວພິມ".into(),
    );

    m.insert(
        "editor.query_uppercased".into(),
        "ປ່ຽນການເລືອກເປັນຕົວພິມໃຫຍ່ແລ້ວ".into(),
    );

    m.insert("editor.redo".into(), "Redo".into());

    m.insert("editor.rmd_missing".into(), "rmd: ຂາດ operand".into());

    m.insert("editor.rmf_missing".into(), "rmf: ຂາດ operand".into());

    m.insert("editor.run_exited".into(), "Process ອອກດ້ວຍ code {}".into());

    m.insert("editor.run_missing".into(), "run: ຂາດຄຳສັ່ງ".into());

    m.insert("editor.run_terminated".into(), "ຢຸດ process ແລ້ວ".into());

    m.insert(
        "editor.save_auto_error".into(),
        "Auto-save error: {}".into(),
    );

    m.insert("editor.save_failed".into(), "ບັນທຶກລົ້ມເຫຼວ: {}".into());

    m.insert("editor.encoding_changed".into(), "ປ່ຽນການເຂົ້າລະຫັດ".into());

    m.insert("editor.enc_title".into(), "ການເຂົ້າລະຫັດ".into());

    m.insert(
        "editor.enc_hint".into(),
        "↑↓ ເລືອກ · Enter ຢືນຢັນ · Esc ຍົກເລີກ".into(),
    );

    m.insert("editor.hint_encoding".into(), "ການເຂົ້າລະຫັດ:".into());

    m.insert(
        "editor.encoding_reload_error".into(),
        "ໂຫຼດຄືນລົ້ມເຫຼວ: {}".into(),
    );

    m.insert(
        "editor.encoding_applied_on_save".into(),
        "ຈະນຳໃຊ້ເມື່ອບັນທຶກຕໍ່ໄປ".into(),
    );

    m.insert("editor.save_prompt".into(), "ບັນທຶກໄຟລ໌ [Y|N]?".into());

    m.insert("editor.saved".into(), "ບັນທຶກແລ້ວ ".into());

    m.insert("editor.saved_full".into(), " Saved ".into());

    m.insert("editor.saved_marker".into(), " ".into());

    m.insert("editor.scratch".into(), "[welcome]".into());

    m.insert("editor.scratch_label".into(), "[welcome]".into());

    m.insert(
        "editor.search_pattern_not_found".into(),
        "ບໍ່ພົບ pattern: {}".into(),
    );

    m.insert("editor.selected_all".into(), "ເລືອກທັງໝົດແລ້ວ".into());

    m.insert("editor.status_modified".into(), "modified".into());

    m.insert("editor.status_modified_tag".into(), " \u{25cf}".into());

    m.insert("editor.status_saved".into(), "saved".into());

    m.insert("editor.status_saved_tag".into(), " ".into());

    m.insert(
        "editor.syntax_off".into(),
        "Syntax highlighting: OFF".into(),
    );

    m.insert("editor.syntax_on".into(), "Syntax highlighting: ON".into());

    m.insert("editor.tab_cannot_open".into(), "ເປີດ {} ບໍ່ໄດ້".into());

    m.insert(
        "editor.tab_error_reading".into(),
        "ຂໍ້ຜິດພາດການອ່ານ {}: {}".into(),
    );

    m.insert(
        "editor.tab_max_reached".into(),
        "Max tabs ({}) reached".into(),
    );

    m.insert("editor.tab_opened".into(), "ເປີດ {} ແລ້ວ".into());

    m.insert("editor.term_title".into(), "Terminal".into());

    m.insert("editor.tmpl_last_saved".into(), "ບັນທຶກລ່າສຸດ: {}".into());

    m.insert(
        "editor.tmpl_recover_prompt".into(),
        "ກູ້ຄືນການປ່ຽນແປງທີ່ຍັງບໍ່ທັນບັນທຶກ? [Y/N]: ".into(),
    );

    m.insert(
        "editor.tmpl_recovery_found".into(),
        "ພົບໄຟລ໌ກູ້ຄືນ crash ສຳລັບ: {}".into(),
    );

    m.insert("editor.touch_missing".into(), "touch: ຂາດ operand".into());

    m.insert("editor.tp_add_missing".into(), "tp-add: ຂາດຊື່".into());

    m.insert("editor.undo".into(), "Undo".into());

    m.insert("editor.unknown_cmd".into(), "ຄຳສັ່ງບໍ່ຮູ້ຈັກ: {}".into());

    m.insert("editor.untitled".into(), "untitled".into());

    m.insert("editor.untitled_label".into(), "untitled".into());

    m.insert(
        "editor.visual_hint".into(),
        "Visual mode \u{2014} ກົດລູກສອນເພື່ອເລືອກ, Esc ເພື່ອອອກ".into(),
    );

    m.insert(
        "editor.welcome.title".into(),
        "ຕົວແກ້ໄຂໂຄ້ດທີ່ໄວ ໃຊ້ terminal ຂຽນດ້ວຍ Rust.".into(),
    );

    m.insert(
        "editor.zoom_hint".into(),
        "Zoom: Ctrl++ / Ctrl+- ໃນ terminal emulator".into(),
    );

    m.insert("editor.mode_encoding".into(), "[ການເຂົ້າລະຫັດ]".into());
    m.insert(
        "editor.mode_term_busy_esc".into(),
        "ຄຳສັ່ງຍັງຣັນຢູ່ - Esc ກັບໄປຕົວແກ້ໄຂ ແລະ ເກັບເທີມິນອນໄວ້ (Ctrl+Q ເຊື່ອງ)".into(),
    );
    m.insert("editor.nerun_no_file".into(), "run: ບັນທຶກໄຟລ໌ກ່ອນຣັນ".into());
    m.insert(
        "editor.nerun_no_runner".into(),
        "run: ບໍ່ມີຕົວຣັນສຳລັບ .{} — ແກ້ໄຂ {}".into(),
    );
    m.insert("editor.nerun_running".into(), "ກຳລັງຣັນ {}: {}".into());
    m.insert(
        "editor.nerun_save_failed".into(),
        "run: ບັນທຶກບໍ່ສຳເລັດ: {}".into(),
    );
    m.insert(
        "editor.nfe_box_actions".into(),
        "Enter=ຕົກລົງ Esc=ຍົກເລີກ".into(),
    );
    m.insert("editor.nfe_box_new_dir".into(), "ໂຟນເດີໃໝ່".into());
    m.insert("editor.nfe_box_new_file".into(), "ໄຟລ໌ໃໝ່".into());
    m.insert("editor.nfe_box_rename".into(), "ປ່ຽນຊື່".into());
    m.insert(
        "editor.nfe_confirm".into(),
        "ລຶບ '{}' (y) ຢືນຢັນ, (n) ຍົກເລີກ? ".into(),
    );
    m.insert(
        "editor.nfe_jump_range".into(),
        "ບໍ່ມີລາຍການຂ້າງ {} (1-{})".into(),
    );
    m.insert("editor.nfe_jumped".into(), "ໄປຫາລາຍການ {}: {}".into());
    m.insert("editor.nfe_rename_failed".into(), "ປ່ຽນຊື່ບໍ່ສຳເລັດ: {}".into());
    m.insert(
        "editor.nfe_rename_root".into(),
        "ເລືອກໄຟລ໌ ຫຼື ໂຟນເດີເພື່ອປ່ຽນຊື່".into(),
    );
    m.insert("editor.nfe_renamed".into(), "ປ່ຽນຊື່ເປັນ: {}".into());
    m.insert("editor.nfe_rm_root".into(), "ລຶບຮາກຂອງແຖບຂ້າງບໍ່ໄດ້.".into());
    m.insert("editor.tab_jump_range".into(), "ບໍ່ມີແທັບ {} (1-{})".into());
    m.insert("editor.tab_no_tabs".into(), "ບໍ່ມີແທັບໃຫ້ໄປ".into());
    m.insert(
        "editor.unsaved_switch".into(),
        "ມີການປ່ຽນແປງທີ່ຍັງບໍ່ບັນທຶກໃນ {} — ໃຊ້ :w ບັນທຶກກ່ອນ (ກົດອີກຄັ້ງເພື່ອສະຫຼັບ)".into(),
    );
    m.insert(
        "editor.visual_backspace_no_space".into(),
        "Backspace ລຶບໄດ້ແຕ່ຊ່ອງຫວ່າງກ່ອນສ່ວນທີ່ເລືອກ".into(),
    );
    m.insert("editor.lsp_on".into(), "ບໍລິການພາສາ: ເປີດ".into());
    m.insert("editor.lsp_off".into(), "ບໍລິການພາສາ: ປິດ".into());
    m.insert(
        "editor.lsp_usage".into(),
        "lsp [on|off] — ສະຫຼັບການເຕີມຄຳ, ຊ່ວຍລາຍເຊັນ ແລະ ຂໍ້ຄວາມລອຍ".into(),
    );

    m.insert(
        "editor.auto_save_off".into(),
        "ບັນທຶກອັດຕະໂນມັດຕອນອອກ: ປິດ".into(),
    );
    m.insert(
        "editor.auto_save_on".into(),
        "ບັນທຶກອັດຕະໂນມັດຕອນອອກ: ເປີດ".into(),
    );
    m.insert(
        "editor.cmd_auto_off".into(),
        "ບັນທຶກອັດຕະໂນມັດຕອນອອກ: ປິດ".into(),
    );
    m.insert(
        "editor.cmd_auto_on".into(),
        "ບັນທຶກອັດຕະໂນມັດຕອນອອກ: ເປີດ".into(),
    );
    m.insert("editor.cmd_color_off".into(), "ສີ: ປິດ".into());
    m.insert("editor.cmd_color_on".into(), "ສີ: ເປີດ".into());
    m.insert(
        "editor.cmd_syntax_off".into(),
        "ໄຮລາຍເສັ້ນໄວຍາກອນ: ປິດ".into(),
    );
    m.insert(
        "editor.cmd_syntax_on".into(),
        "ໄຮລາຍເສັ້ນໄວຍາກອນ: ເປີດ".into(),
    );
    m.insert("editor.cmd_themes".into(), "ຊຸດສີ:".into());
    m.insert("editor.cmd_tp_list".into(), "ຈຸດເຕເລພອດ:".into());
    m.insert("editor.color_off".into(), "ສີ: ປິດ".into());
    m.insert("editor.color_on".into(), "ສີ: ເປີດ".into());
    m.insert("editor.compl_builtin".into(), "[ໃນໂປຣແກຣມ]".into());
    m.insert("editor.compl_math_abs".into(), "ຄ່າສົມບູນ".into());
    m.insert(
        "editor.compl_math_acos".into(),
        "ອາກໂຄຊີນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_acot".into(),
        "ອາກໂຄຕັງເຈນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_acsc".into(),
        "ອາກໂຄຊີແຄນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_asec".into(),
        "ອາກຊີແຄນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_asin".into(),
        "ອາກຊີນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_atan".into(),
        "ອາກຕັງເຈນ (ເຣດຽນ)".into(),
    );
    m.insert("editor.compl_math_avg".into(), "ຄ່າສະເລ່ຍ".into());
    m.insert(
        "editor.compl_math_ceil".into(),
        "ປັດຂຶ້ນ (ໄປທາງເທິງ)".into(),
    );
    m.insert(
        "editor.compl_math_cos".into(),
        "ໂຄຊີນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_cot".into(),
        "ໂຄຕັງເຈນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_csc".into(),
        "ໂຄຊີແຄນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_floor".into(),
        "ປັດລົງ (ໄປທາງລຸ່ມ)".into(),
    );
    m.insert("editor.compl_math_ln".into(), "ລໍອະລິຕຶມທຳມະຊາດ".into());
    m.insert(
        "editor.compl_math_log10".into(),
        "ລໍອະລິຕຶມຖານ 10".into(),
    );
    m.insert(
        "editor.compl_math_log2".into(),
        "ລໍອະລິຕຶມຖານ 2".into(),
    );
    m.insert("editor.compl_math_max".into(), "ຄ່າສູງສຸດ".into());
    m.insert("editor.compl_math_min".into(), "ຄ່າຕ່ຳສຸດ".into());
    m.insert("editor.compl_math_pow".into(), "ກຳລັງ (x^y)".into());
    m.insert("editor.compl_math_rand".into(), "ຈຳນວນສຸ່ມ".into());
    m.insert(
        "editor.compl_math_round".into(),
        "ປັດໃກ້ທີ່ສຸດ".into(),
    );
    m.insert(
        "editor.compl_math_sec".into(),
        "ຊີແຄນ (ເຣດຽນ)".into(),
    );
    m.insert("editor.compl_math_sin".into(), "ຊີນ (ເຣດຽນ)".into());
    m.insert("editor.compl_math_sqrt".into(), "ຮາກທີສອງ".into());
    m.insert("editor.compl_math_sum".into(), "ຜົນບວກ".into());
    m.insert(
        "editor.compl_math_tan".into(),
        "ຕັງເຈນ (ເຣດຽນ)".into(),
    );
    m.insert(
        "editor.compl_math_tobinary".into(),
        "ປ່ຽນເປັນຖານສອງ".into(),
    );
    m.insert(
        "editor.compl_math_todecimal".into(),
        "ປ່ຽນເປັນຖານສິບ".into(),
    );
    m.insert(
        "editor.compl_math_tohb".into(),
        "ປ່ຽນເປັນຫົວໜ່ວຍໄບຕ໌".into(),
    );
    m.insert(
        "editor.compl_math_tohex".into(),
        "ປ່ຽນເປັນຖານສິບຫົກ".into(),
    );
    m.insert(
        "editor.compl_math_tooctal".into(),
        "ປ່ຽນເປັນຖານແປດ".into(),
    );
    m.insert("editor.compl_other".into(), "[ອື່ນໆ]".into());
    m.insert("editor.compl_print_values".into(), "ພິມຄ່າ".into());
    m.insert("editor.compl_return_value".into(), "ສົ່ງຄ່າກັບ".into());
    m.insert("editor.completion_title".into(), "ການເຕີມຄຳ".into());
    m.insert("editor.edit_wrap".into(), "ຕັດແຖວ".into());
    m.insert(
        "editor.gmode_unknown".into(),
        "ບໍ່ຮູ້ຈັກຄຳສັ່ງ gmode: '{}'".into(),
    );
    m.insert("editor.gosc_exit_hint".into(), "0=ອອກ ".into());
    m.insert(
        "editor.gosc_hint".into(),
        " Enter=ໄປ -N=ກັບ N Esc=ປິດ ".into(),
    );
    m.insert(
        "editor.hint_create_actions".into(),
        "Enter=ສ້າງ Esc=ຍົກເລີກ".into(),
    );
    m.insert(
        "editor.hint_file_finder_results".into(),
        "ຜົນ ↑↓=ເລື່ອນ Enter=ເປີດ Esc=ປິດ".into(),
    );
    m.insert("editor.hint_gosc_close".into(), "Esc=ປິດ".into());
    m.insert("editor.hint_gs_close".into(), "Esc=ປິດ".into());
    m.insert(
        "editor.hint_hex_actions".into(),
        "0-9/a-f=ແກ້ໄຂ u=ຍົກເລີກ ^R=ເຮັດຄືນ :=ຄຳສັ່ງ :w=ບັນທຶກ Esc=ອອກ".into(),
    );
    m.insert("editor.hint_insert_msg".into(), " Esc=ປົກກະຕິ".into());
    m.insert(
        "editor.hint_insert_multi_msg".into(),
        " Esc=ອອກຈາກເຄີເຊີຫຼາຍອັນ".into(),
    );
    m.insert(
        "editor.hint_jump_actions".into(),
        "Enter=ໄປ Esc=ຍົກເລີກ".into(),
    );
    m.insert(
        "editor.hint_normal_msg".into(),
        " ?=ຊ່ວຍເຫຼືອ  i=ແຊກ v=ເລືອກ :cmd 0=ອອກ".into(),
    );
    m.insert("editor.hint_query".into(), "ຄຳຄົ້ນ: {}".into());
    m.insert("editor.hint_results".into(), "ຜົນ: {}".into());
    m.insert(
        "editor.hint_results_so_far".into(),
        "ຜົນ: {} ຈົນເຖິງຕອນນີ້".into(),
    );
    m.insert(
        "editor.hint_run_empty".into(),
        "ຜົນລັນ — (ຫວ່າງ)".into(),
    );
    m.insert(
        "editor.hint_run_entry".into(),
        "Enter=ລັນ Esc=ຍົກເລີກ".into(),
    );
    m.insert(
        "editor.hint_run_output".into(),
        "ຜົນລັນ — ແຖວ".into(),
    );
    m.insert(
        "editor.hint_run_scroll".into(),
        ":=ຄຳສັ່ງ ↑↓/j/k=ເລື່ອນ Esc=ປິດ".into(),
    );
    m.insert(
        "editor.hint_search_actions".into(),
        "Enter=ຕໍ່ໄປ Shift+Enter=ກ່ອນ Esc=ປິດ".into(),
    );
    m.insert(
        "editor.hint_term_actions".into(),
        "ແຖວ PgUp/PgDn=ເລື່ອນ Ctrl+Shift+C=ສຳເນົາ Ctrl+C=ຢຸດ".into(),
    );
    m.insert("editor.hint_term_close".into(), "Esc/q=ປິດ".into());
    m.insert(
        "editor.hint_term_exited".into(),
        "ເທີມິນັລອອກແລ້ວ".into(),
    );
    m.insert("editor.hint_term_lines".into(), "ເທີມິນັລ —".into());
    m.insert(
        "editor.hint_terminal".into(),
        "ເທີມິນັລ — {} — {}".into(),
    );
    m.insert("editor.hover_title".into(), " ຂໍ້ມູນ ".into());
    m.insert(
        "editor.max_tabs".into(),
        "ຮອດຈຳນວນແທັບສູງສຸດ ({}) ແລ້ວ".into(),
    );
    m.insert("editor.mode.command".into(), "[ຄຳສັ່ງ]".into());
    m.insert("editor.mode.finder".into(), "[ຄົ້ນຫາໄຟລ໌]".into());
    m.insert("editor.mode.help".into(), "[ຊ່ວຍເຫຼືອ]".into());
    m.insert("editor.mode.insert".into(), "[ແຊກ]".into());
    m.insert("editor.mode.insert_star".into(), "[ແຊກ *]".into());
    m.insert("editor.mode.jump".into(), "[ໄປ]".into());
    m.insert("editor.mode.normal".into(), "[ປົກກະຕິ]".into());
    m.insert("editor.mode.query".into(), "[ຄຳຄົ້ນ]".into());
    m.insert("editor.mode.run".into(), "[ລັນ]".into());
    m.insert("editor.mode.search".into(), "[ຄົ້ນຫາ]".into());
    m.insert("editor.mode.term".into(), "[ເທີມ]".into());
    m.insert("editor.mode.visual".into(), "[ເລືອກ]".into());
    m.insert("editor.mode_command".into(), "[ຄຳສັ່ງ]".into());
    m.insert("editor.mode_finder".into(), "[ຄົ້ນຫາໄຟລ໌]".into());
    m.insert("editor.mode_help".into(), "[ຊ່ວຍເຫຼືອ]".into());
    m.insert("editor.mode_insert".into(), "[ແຊກ]".into());
    m.insert("editor.mode_insert_multi".into(), "[ແຊກ *]".into());
    m.insert("editor.mode_jump".into(), "[ໄປ]".into());
    m.insert("editor.mode_normal".into(), "[ປົກກະຕິ]".into());
    m.insert("editor.mode_query".into(), "[ຄຳຄົ້ນ]".into());
    m.insert("editor.mode_run".into(), "[ລັນ]".into());
    m.insert("editor.mode_run_err".into(), "ລັນ: {}".into());
    m.insert("editor.mode_search".into(), "[ຄົ້ນຫາ]".into());
    m.insert("editor.mode_terminal".into(), "[ເທີມ]".into());
    m.insert(
        "editor.mode_terminal_err".into(),
        "ເທີມິນັລຜິດພາດ: {}".into(),
    );
    m.insert("editor.mode_visual".into(), "[ເລືອກ]".into());
    m.insert("editor.nfe_create_exists".into(), "ມີຢູ່ແລ້ວ: {}".into());
    m.insert("editor.nfe_create_failed".into(), "ສ້າງບໍ່ໄດ້: {}".into());
    m.insert(
        "editor.nfe_created_dir".into(),
        "ສ້າງໂຟນເດີແລ້ວ: {}".into(),
    );
    m.insert(
        "editor.nfe_created_file".into(),
        "ສ້າງໄຟລ໌ແລ້ວ: {}".into(),
    );
    m.insert("editor.nfe_removed".into(), "ລຶບແລ້ວ: {}".into());
    m.insert("editor.nfe_rm_failed".into(), "ລຶບບໍ່ໄດ້: {}".into());
    m.insert(
        "editor.nfe_rm_has_unsaved".into(),
        "ມີການແກ້ໄຂທີ່ຍັງບໍ່ບັນທຶກໃນ '{}' — ບັນທຶກກ່ອນ".into(),
    );
    m.insert("editor.nfe_rm_not_exist".into(), "ບໍ່ພົບ: {}".into());
    m.insert(
        "editor.nfe_rmd_not_dir".into(),
        "ບໍ່ແມ່ນໂຟນເດີ: {}".into(),
    );
    m.insert(
        "editor.nfe_rmf_is_dir".into(),
        "ເປັນໂຟນເດີ (ໃຊ້ rmd): {}".into(),
    );
    m.insert(
        "editor.nfe_size_default".into(),
        "ຄ່າເລີ່ມຕົ້ນ (30 ຖັນ)".into(),
    );
    m.insert("editor.nfe_size_full".into(), "ເຕັມ".into());
    m.insert(
        "editor.nfe_size_set".into(),
        "ຄວາມກວ້າງແຖບຂ້າງ: {}".into(),
    );
    m.insert(
        "editor.nfe_size_usage".into(),
        "ວິທີໃຊ້: size full|def|N% (ໄດ້ຮັບ '{}')".into(),
    );
    m.insert("editor.panel_executing".into(), "ກຳລັງລັນ:".into());
    m.insert("editor.panel_lines".into(), "ແຖວ".into());
    m.insert("editor.panel_run".into(), "ລັນ:".into());
    m.insert(
        "editor.panel_run_hint".into(),
        "j/k ເລື່ອນ, Esc/q ປິດ".into(),
    );
    m.insert("editor.panel_run_output".into(), "ຜົນລັນ".into());
    m.insert("editor.panel_terminal".into(), "ເທີມິນັລ".into());
    m.insert(
        "editor.query_cursors_added".into(),
        "ເພີ່ມເຄີເຊີ {} ອັນ".into(),
    );
    m.insert("editor.query_qal_list".into(), "ຊື່ແທນ: {}".into());
    m.insert("editor.redo".into(), "ເຮັດຄືນ".into());
    m.insert(
        "editor.save_auto_error".into(),
        "ບັນທຶກອັດຕະໂນມັດຜິດພາດ: {}".into(),
    );
    m.insert("editor.saved_full".into(), " ບັນທຶກແລ້ວ ".into());
    m.insert("editor.scratch".into(), "[ຍິນດີຕ້ອນຮັບ]".into());
    m.insert("editor.scratch_label".into(), "[ຍິນດີຕ້ອນຮັບ]".into());
    m.insert("editor.status_modified".into(), "ແກ້ໄຂແລ້ວ".into());
    m.insert("editor.status_saved".into(), "ບັນທຶກແລ້ວ".into());
    m.insert(
        "editor.syntax_off".into(),
        "ໄຮລາຍເສັ້ນໄວຍາກອນ: ປິດ".into(),
    );
    m.insert(
        "editor.syntax_on".into(),
        "ໄຮລາຍເສັ້ນໄວຍາກອນ: ເປີດ".into(),
    );
    m.insert(
        "editor.tab_max_reached".into(),
        "ຮອດຈຳນວນແທັບສູງສຸດ ({}) ແລ້ວ".into(),
    );
    m.insert(
        "editor.term_run_usage".into(),
        "ວິທີໃຊ້: ! <command> (ລັນໃນເທີມິນັລ)".into(),
    );
    m.insert("editor.term_title".into(), "ເທີມິນັລ".into());
    m.insert("editor.undo".into(), "ຍົກເລີກ".into());
    m.insert("editor.untitled".into(), "ບໍ່ມີຊື່".into());
    m.insert("editor.untitled_label".into(), "ບໍ່ມີຊື່".into());
}

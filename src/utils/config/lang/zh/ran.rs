use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("ran.info_os".into(), "  os: {}".into());

    m.insert(
        "ran.info_os_other".into(),
        "  os: {}（当前平台：{}）".into(),
    );

    m.insert(
        "ran.refuse_os".into(),
        "目标 '{}' 属于 {}；当前平台是 {}".into(),
    );

    m.insert(
        "ran.refuse_os_unknown".into(),
        "目标 '{}' 的 os '{}' 无法识别 — 请使用 {}，或 \"any\"".into(),
    );

    m.insert("ran.skip_os".into(), "跳过 {}（不属于当前平台）".into());

    m.insert("ran.section_platforms".into(), "平台：".into());

    m.insert(
        "ran.desc_platforms".into(),
        " os = [\"windows\"] 将目标限制在这些平台（windows、linux、mac、android、termux、wsl），os = [\"linux@arch\"] 限制到某一个发行版（linux@<ID 或 ID_LIKE>）；省略或写 \"any\" 表示全部平台。其他平台的目标及其依赖会被跳过，而不是失败。".into(),
    );

    m.insert("ran.already_exists".into(), "{} 已存在于 {} 中".into());

    m.insert(
        "ran.calling_not_allowed".into(),
        "不允许在 NTCRANFILE 目标中调用 'ran'".into(),
    );

    m.insert("ran.completed".into(), "命令已成功完成。".into());

    m.insert("ran.created".into(), "已创建 {}".into());

    m.insert(
        "ran.desc_aliases".into(),
        " 命令通过 ntc 的运行别名系统展开，因此别名也可以工作。".into(),
    );

    m.insert(
        "ran.desc_aliases2".into(),
        " 添加 'run ' 前缀以绕过别名展开，直接作为系统命令运行。".into(),
    );

    m.insert(
        "ran.desc_deps".into(),
        " 目标可以依赖其他目标。依赖项按顺序先运行。".into(),
    );

    m.insert(
        "ran.desc_env".into(),
        " [env] 中的条目会成为每条命令的环境变量，命令中也可用 $(NAME) 引用。".into(),
    );

    m.insert(
        "ran.desc_note".into(),
        " 不允许在 NTCRANFILE 目标命令中调用 'ran'。".into(),
    );

    m.insert(
        "ran.desc_reserved".into(),
        " {} \u{2014} 这些不能用作目标名称。".into(),
    );

    m.insert(
        "ran.desc_vars".into(),
        " 在 [vars] 下定义变量，并在命令中使用 $(VAR_NAME) 引用。".into(),
    );

    m.insert(
        "ran.desc_vars2".into(),
        " 它们像 Make 变量一样工作，但使用 $(...) 语法。".into(),
    );

    m.insert("ran.error_prefix".into(), "ran：{}".into());

    m.insert(
        "ran.dry_run.title".into(),
        "演练 \u{2014} 不会执行任何命令。".into(),
    );

    m.insert("ran.dry_run.header".into(), "{} 于 {}".into());

    m.insert("ran.dry_run.env".into(), "环境变量：{}".into());

    m.insert("ran.dry_run.good".into(), "  成功时：{}".into());

    m.insert("ran.dry_run.bad".into(), "  失败或中止时：{}".into());

    m.insert(
        "ran.dry_run.summary".into(),
        "共 {} 个目标，执行顺序：{}".into(),
    );

    m.insert("ran.exec_failed".into(), "执行命令失败：{}".into());

    m.insert("ran.executing".into(), "正在执行：{}".into());

    m.insert("ran.exit_code".into(), "命令退出代码：{}".into());

    m.insert("ran.get_cwd_failed".into(), "获取当前目录失败：{}".into());

    m.insert(
        "ran.help_deinit_fmt".into(),
        " ntc ran deinit 从当前目录删除 {}".into(),
    );

    m.insert(
        "ran.help_dry_run".into(),
        " ntc ran --dry-run [目标] 只显示将运行的命令，不执行".into(),
    );

    m.insert("ran.help_help".into(), " ntc ran help 显示此帮助".into());

    m.insert(
        "ran.help_init_fmt".into(),
        " ntc ran init 在当前目录创建 {}".into(),
    );

    m.insert(
        "ran.help_info".into(),
        " ntc ran info <目标> 显示目标的文件、依赖、命令和执行顺序".into(),
    );

    m.insert(
        "ran.help_list".into(),
        " ntc ran list 列出所有可用目标".into(),
    );

    m.insert("ran.info_usage".into(), "用法：ran info <目标>".into());
    m.insert("ran.info_title".into(), "目标：{}".into());
    m.insert("ran.info_file".into(), "  文件：{}".into());
    m.insert("ran.info_deps".into(), "  依赖：{}".into());
    m.insert("ran.info_order".into(), "  顺序：{}".into());
    m.insert("ran.info_command".into(), "  命令：".into());
    m.insert("ran.info_env".into(), "  环境：{}".into());
    m.insert("ran.info_good".into(), "  成功时：{}".into());
    m.insert("ran.info_comment".into(), "  备注：{}".into());
    m.insert("ran.info_bad".into(), "  失败时：{}".into());
    m.insert("ran.info_none".into(), "（无）".into());

    m.insert(
        "ran.help_standalone".into(),
        " ntc ran 运行 'standalone' 目标（默认）".into(),
    );

    m.insert(
        "ran.help_target".into(),
        " ntc ran <目标> 运行特定目标".into(),
    );

    m.insert(
        "ran.help_title".into(),
        "ntc ran \u{2014} ntc 任务运行器（类似 Make 但 ntc 原生）".into(),
    );

    m.insert("ran.help_usage".into(), "用法：".into());

    m.insert(
        "ran.help_shell_note".into(),
        "在 ntc shell 中可以省略 `ntc`：`ran ...` 同样有效".into(),
    );

    m.insert("ran.not_found".into(), "在 {} 中未找到 {}".into());

    m.insert("ran.remove_failed".into(), "删除 {} 失败：{}".into());

    m.insert("ran.removed".into(), "已删除 {}".into());

    m.insert("ran.section_aliases".into(), "运行别名：".into());

    m.insert("ran.section_deps".into(), "依赖：".into());

    m.insert("ran.section_env".into(), "环境变量：".into());

    m.insert("ran.section_hooks".into(), "钩子：".into());

    m.insert(
        "ran.desc_hooks".into(),
        " good 在目标成功后运行；bad 在目标失败或中止后运行。只有直接运行的目标会执行自己的钩子，依赖目标不会。".into(),
    );

    m.insert("ran.hook_good".into(), "成功时".into());
    m.insert("ran.hook_bad".into(), "失败时".into());
    m.insert("ran.good_failed".into(), "[{}] good 钩子失败".into());
    m.insert("ran.bad_failed".into(), "[{}] bad 钩子失败".into());

    m.insert("ran.section_note".into(), "注意：".into());

    m.insert("ran.section_reserved".into(), "保留目标名称：".into());

    m.insert("ran.section_vars".into(), "变量：".into());

    m.insert("ran.terminated".into(), "命令已终止（Ctrl+C）".into());

    m.insert("ran.check_title".into(), "ran check 正在解析 {}".into());

    m.insert("ran.check_ok".into(), "{} 没有问题".into());

    m.insert("ran.check_problems".into(), "在 {} 中发现 {} 个问题".into());

    m.insert("ran.check_error".into(), "错误".into());

    m.insert("ran.check_hint".into(), "提示".into());

    m.insert(
        "ran.help_check_fmt".into(),
        " ntc ran check 解析 {} 并报告每个问题所在行".into(),
    );

    m.insert(
        "ran.help_fmt".into(),
        " ntc ran fmt <toml|json|yaml> 转换 ranfile 格式（-o <文件>，-y 跳过询问）".into(),
    );

    m.insert(
        "ran.fmt.usage".into(),
        "用法：ran fmt <toml|json|yaml> [-o <文件>] [-y]".into(),
    );

    m.insert(
        "ran.fmt.unknown".into(),
        "未知格式 '{}'。可用：toml、json、yaml。".into(),
    );

    m.insert(
        "ran.fmt.current".into(),
        "ranfile 格式偏好：{}（ran init 会创建 {}）".into(),
    );

    m.insert(
        "ran.fmt.no_file".into(),
        "此处没有 ranfile。偏好已设为 {}；运行 `ran init` 创建 {}。".into(),
    );

    m.insert("ran.fmt.already".into(), "{} 已经是 {} 格式。".into());

    m.insert(
        "ran.fmt.confirm".into(),
        "将 {} 转换为 {} \u{2192} {}？[y|n] ".into(),
    );

    m.insert(
        "ran.fmt.skipped".into(),
        "未写入任何文件。`ran init` 将创建 {}。".into(),
    );

    m.insert(
        "ran.fmt.exists".into(),
        "{} 已存在 \u{2014} 请先删除或使用 -o <文件>。".into(),
    );

    m.insert("ran.fmt.written".into(), "已写入 {}".into());

    m.insert(
        "ran.fmt.old_kept".into(),
        "{} 仍然存在；`ran` 现在优先使用 {}（删除旧文件可避免两个 ranfile）。".into(),
    );

    m.insert(
        "ran.fmt.no_terminal".into(),
        "非终端环境：请加 -y 确认转换。".into(),
    );

    m.insert(
        "ran.add_usage".into(),
        "用法：ntc ran add <target> [-c <cmd>] [-d <deps>] [-os <platforms>] [-g <cmd>] [-b <cmd>] [-m <备注>]"
            .into(),
    );

    m.insert(
        "ran.help_add".into(),
        " ntc ran add <target> [-c <cmd>] [-m <备注>] 从命令行创建或更新目标".into(),
    );

    m.insert(
        "ran.edit_usage".into(),
        "用法：ntc ran edit <target> [-c <cmd>] [-d <deps>] [-os <platforms>] [-g <cmd>] [-b <cmd>] [-m <备注>]"
            .into(),
    );

    m.insert(
        "ran.help_edit".into(),
        " ntc ran edit <target> [-c <cmd>] [-m <备注>] 修改已有目标；没有传入的字段保持不变".into(),
    );

    m.insert(
        "ran.edit_no_target".into(),
        "ranfile 中没有目标 '{}'。请运行 `ntc ran add {} -c \"...\"` 创建它。".into(),
    );

    m.insert(
        "ran.edit_no_flags".into(),
        "没有要修改的内容：请至少传入 -c、-d、-os、-g、-b 或 -m 之一。".into(),
    );

    m.insert("ran.edited".into(), "已修改目标 '{}'。".into());

    m.insert(
        "ran.add_no_file".into(),
        "在 {} 中找不到 {}。请先运行 `ntc ran init`。".into(),
    );

    m.insert(
        "ran.add_cmd_required".into(),
        "目标 '{}' 需要命令：请传入 -c \"...\"。".into(),
    );

    m.insert(
        "ran.add_unknown_os".into(),
        "未知的 os '{}' \u{2014} 请使用 {}，或 \"any\"。".into(),
    );

    m.insert("ran.add_unknown_flag".into(), "未知选项 '{}'。".into());

    m.insert("ran.add_unexpected".into(), "多余参数 '{}'。".into());

    m.insert(
        "ran.add_reserved_name".into(),
        "'{}' 是保留名称，不能用作目标。".into(),
    );

    m.insert("ran.added".into(), "已添加目标 '{}'。".into());

    m.insert("ran.updated".into(), "已更新目标 '{}'。".into());

    m.insert(
        "ran.add_invalid_toml".into(),
        "ranfile 不是有效的 TOML：{}".into(),
    );

    m.insert(
        "ran.add_targets_not_table".into(),
        "ranfile 中的 'targets' 不是表。".into(),
    );

    m.insert(
        "ran.add_target_not_table".into(),
        "ranfile 中的目标 '{}' 不是表。".into(),
    );
}

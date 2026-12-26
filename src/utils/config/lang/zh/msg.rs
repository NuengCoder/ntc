use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("msg.ignore.dir_added".into(), "正在忽略目录：{}".into());

    m.insert("msg.ignore.dir_removed".into(), "不再忽略目录：{}".into());

    m.insert("msg.ignore.ext_added".into(), "正在忽略 .{} 文件".into());

    m.insert("msg.ignore.ext_removed".into(), "正在关注 .{} 文件".into());

    m.insert("msg.ignore.file_added".into(), "正在忽略文件：{}".into());

    m.insert("msg.ignore.file_removed".into(), "正在关注文件：{}".into());

    m.insert("msg.ignored.dirs".into(), "已忽略的目录：{}".into());

    m.insert("msg.ignored.extensions".into(), "已忽略的扩展名：{}".into());

    m.insert(
        "msg.ignored.extra_extensions".into(),
        "额外支持的扩展名：{}".into(),
    );

    m.insert(
        "msg.ignored.extra_files".into(),
        "额外支持的文件：{}".into(),
    );

    m.insert("msg.ignored.files".into(), "已忽略的文件：{}".into());

    m.insert(
        "msg.image.converted".into(),
        "图像已转换并保存到：{}".into(),
    );

    m.insert("msg.image.not_found".into(), "未找到图像：{}".into());

    m.insert("msg.init.template_created".into(), "已创建模板：{}".into());

    m.insert("msg.list.entry_format".into(), " {}".into());

    m.insert(
        "msg.list.title".into(),
        "ntc {} - 可用的命令行功能：\n".into(),
    );

    m.insert(
        "msg.report.binary_clipboard_warning".into(),
        "{} 报告无法复制到剪贴板（二进制格式）".into(),
    );

    m.insert(
        "msg.report.copied_to_clipboard".into(),
        "{} 报告已复制到剪贴板！".into(),
    );

    m.insert("msg.report.file_saved".into(), "文件已保存到：{}".into());

    m.insert("msg.report.path_not_found".into(), "未找到路径：{}".into());

    m.insert(
        "msg.report.skipped_unsupported".into(),
        "已跳过（不支持的格式）：{}".into(),
    );

    m.insert(
        "msg.setA.error".into(),
        "setA的值无效：{}。使用 开 或 关。".into(),
    );

    m.insert("msg.setA.off".into(), "自动建议：关".into());

    m.insert("msg.setA.on".into(), "自动建议：开".into());

    m.insert("msg.setA.status".into(), "自动建议（幽灵文本）：{}".into());

    m.insert(
        "msg.setIS.status".into(),
        "集成 Shell（shell 提示 + ntc ps）：{}".into(),
    );
    m.insert("msg.setIS.on".into(), "集成 Shell：ON".into());
    m.insert("msg.setIS.off".into(), "集成 Shell：OFF".into());
    m.insert(
        "msg.setIS.error".into(),
        "integration_shell 的值无效：{}。请使用 ON 或 OFF。".into(),
    );
    m.insert(
        "msg.setIS.platform".into(),
        "平台：{}（包管理器：{}）".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_ok".into(),
        "bash-completion：已安装".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_missing".into(),
        "bash-completion：未安装 — bash 参数补全需要它".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_install".into(),
        "安装命令：{}".into(),
    );
    m.insert(
        "msg.setIS.ps_windows_only".into(),
        "PowerShell 集成仅支持 Windows".into(),
    );
    m.insert(
        "msg.setIS.bash_linux_only".into(),
        "bash 集成仅支持 Linux 桌面".into(),
    );
    m.insert("msg.setIS.bash_missing".into(), "未找到 bash".into());
    m.insert(
        "msg.setIS.bash_start_failed".into(),
        "bash 宿主启动失败".into(),
    );
    m.insert("msg.setIS.bash_exited".into(), "bash 已退出".into());
    m.insert("msg.setIS.bash_stopped".into(), "bash 宿主无响应".into());
    m.insert(
        "msg.setIS.zsh_macos_only".into(),
        "zsh 集成仅在 macOS 上可用".into(),
    );
    m.insert("msg.setIS.zsh_missing".into(), "系统中未找到 zsh".into());
    m.insert(
        "msg.setIS.zsh_start_failed".into(),
        "zsh 宿主启动失败".into(),
    );
    m.insert("msg.setIS.zsh_exited".into(), "zsh 已退出".into());
    m.insert("msg.setIS.zsh_stopped".into(), "zsh 宿主无响应".into());

    m.insert(
        "msg.setCT.status".into(),
        "Code tools（编译器/编程工具）：{}".into(),
    );
    m.insert("msg.setCT.on".into(), "Code tools：ON".into());

    m.insert("msg.setNfe.header".into(), "nfe 默认值：".into());
    m.insert("msg.setNfe.layout".into(), "  布局：      {}".into());
    m.insert("msg.setNfe.thumb".into(), "  缩略图：    {}".into());
    m.insert("msg.setNfe.density".into(), "  密度：      {}".into());
    m.insert("msg.setNfe.hidden".into(), "  隐藏文件：  {}".into());
    m.insert("msg.setNfe.sort".into(), "  排序：      {}".into());
    m.insert("msg.setNfe.set".into(), "nfe {}：{}".into());
    m.insert(
        "msg.setNfe.error".into(),
        "nfe 设置或值无效：{}。请使用 layout half|wide|full、thumb fill|16|24|32|48、density auto|sextant|half、hidden on|off、sort name|size|date|type。".into(),
    );
    m.insert("msg.setCT.off".into(), "Code tools：OFF".into());
    m.insert(
        "msg.setCT.error".into(),
        "code_tools 的值无效：{}。请使用 ON 或 OFF。".into(),
    );

    m.insert(
        "msg.setC.error".into(),
        "setC的值无效：{}。使用 开 或 关。".into(),
    );

    m.insert("msg.setC.status".into(), "颜色输出：{}".into());

    m.insert("msg.setC.success".into(), "颜色：{}".into());

    m.insert(
        "msg.setD.error_out_of_range".into(),
        "无效的深度值：{}。必须在1到20之间。".into(),
    );

    m.insert(
        "msg.setD.error_parse".into(),
        "无效的深度值：{}。必须是1到20之间的正整数。".into(),
    );

    m.insert("msg.setD.status".into(), "当前最大深度：{}".into());

    m.insert("msg.setD.success".into(), "最大深度已设置为：{}".into());

    m.insert("msg.setH.off".into(), "历史记录：关".into());

    m.insert("msg.setH.on".into(), "历史记录：开".into());

    m.insert("msg.setH.path".into(), "历史记录路径：{}".into());

    m.insert("msg.setH.path_default".into(), "历史记录路径：默认".into());

    m.insert(
        "msg.setH.path_reset".into(),
        "历史记录路径已重置为默认".into(),
    );

    m.insert(
        "msg.setH.path_set".into(),
        "历史记录路径已设置为：{}".into(),
    );

    m.insert("msg.setH.status".into(), "历史记录：{}".into());

    m.insert(
        "msg.setL.error".into(),
        "setL的值无效：{}。使用 开 或 关。".into(),
    );

    m.insert("msg.setL.status".into(), "行号：{}".into());

    m.insert("msg.setL.success".into(), "行号：{}".into());

    m.insert(
        "msg.setDebug.error".into(),
        "debug 的值无效：{}。使用 ON 或 OFF。".into(),
    );

    m.insert("msg.setDebug.status".into(), "调试计时：{}".into());

    m.insert("msg.setDebug.success".into(), "调试计时：{}".into());

    m.insert(
        "msg.setInfo.error".into(),
        "用法：config info ON|OFF".into(),
    );

    m.insert("msg.setInfo.status".into(), "命令执行信息：{}".into());

    m.insert(
        "msg.setInfo.on".into(),
        "命令执行信息已启用（显示 Executing 和退出提示）。".into(),
    );

    m.insert(
        "msg.setInfo.off".into(),
        "命令执行信息已禁用（仅显示命令输出）。".into(),
    );

    m.insert("msg.setO.status".into(), "当前输出路径：{}".into());

    m.insert("msg.setO.success".into(), "输出路径已设置为：{}".into());

    m.insert(
        "msg.setT.error_out_of_range".into(),
        "无效的线程数：{}。必须在1到64之间。".into(),
    );

    m.insert(
        "msg.setT.error_parse".into(),
        "无效的线程数：{}。必须是1到64之间的正整数。".into(),
    );

    m.insert("msg.setT.status".into(), "当前线程数：{}".into());

    m.insert("msg.setT.success".into(), "线程数已设置为：{}".into());

    m.insert("msg.showcg.box_bottom".into(), "\u{2514}{}\u{2518}".into());

    m.insert("msg.showcg.box_divider".into(), "\u{251C}{}\u{2524}".into());

    m.insert("msg.showcg.box_top".into(), "\u{250C}{}\u{2510}".into());

    m.insert("msg.showcg.label_color".into(), "颜色：".into());

    m.insert("msg.showcg.label_history".into(), "历史记录：".into());

    m.insert("msg.showcg.label_line_numbers".into(), "行号：".into());

    m.insert("msg.showcg.label_max_depth".into(), "最大深度：".into());

    m.insert("msg.showcg.label_output_path".into(), "输出路径：".into());

    m.insert("msg.showcg.label_threads".into(), "线程数：".into());

    m.insert("msg.showcg.label_watcher".into(), "监视器：".into());

    m.insert("msg.showcg.label_watch_limit".into(), "监视器行数：".into());

    m.insert("msg.showcg.label_dir_view".into(), "目录视图：".into());

    m.insert("msg.showcg.label_update_check".into(), "更新检查：".into());

    m.insert(
        "msg.showcg.label_serve_files".into(),
        "Serve 文件服务：".into(),
    );

    m.insert(
        "msg.showcg.label_serve_http".into(),
        "Serve 静态服务：".into(),
    );

    m.insert(
        "msg.showcg.label_serve_chess".into(),
        "Serve 象棋服务：".into(),
    );
    m.insert("msg.showcg.label_serve_xo".into(), "Serve xo:".into());
    m.insert("msg.showcg.label_serve_ndoc".into(), "Serve ndoc：".into());
    m.insert("msg.showcg.label_serve_nppt".into(), "Serve nppt：".into());

    m.insert("msg.showcg.label_serve_git".into(), "Serve git：".into());

    m.insert("msg.showcg.label_serve_arc".into(), "Serve 归档：".into());

    m.insert("msg.showcg.label_serve_theme".into(), "Serve 主题：".into());

    m.insert("msg.showcg.label_serve_ndb".into(), "Serve 数据库：".into());

    m.insert(
        "msg.showcg.label_serve_backup".into(),
        "Serve 备份：".into(),
    );

    m.insert(
        "msg.showcg.label_serve_fake".into(),
        "Serve 假数据：".into(),
    );

    m.insert(
        "msg.showcg.label_serve_config".into(),
        "Serve 配置：".into(),
    );

    m.insert("msg.showcg.title".into(), "当前配置".into());

    m.insert("msg.size.bytes_label".into(), "字节：".into());

    m.insert("msg.size.human_label".into(), "可读格式：".into());

    m.insert("msg.size.path_label".into(), "路径：{}".into());

    m.insert("msg.size.time_label".into(), "耗时：".into());

    m.insert("msg.size.title".into(), "当前目录大小".into());

    m.insert("msg.teleport.error".into(), "传送到 '{}' 失败：{}".into());

    m.insert(
        "msg.teleport.hint_list".into(),
        "使用 'ntc --tp-list' 查看所有保存点。".into(),
    );

    m.insert("msg.teleport.not_found".into(), "未找到传送点：'{}'".into());

    m.insert("msg.teleport.success".into(), "已传送到 '{}' -> {}".into());

    m.insert("msg.version.format".into(), "ntc {}".into());

    m.insert(
        "msg.watch.invalid".into(),
        "使用 --watch 开 或 --watch 关".into(),
    );

    m.insert(
        "msg.watch.off".into(),
        "文件监视器：关（重启ntc以停用）".into(),
    );

    m.insert(
        "msg.watch.on".into(),
        "文件监视器：开（重启ntc以激活）".into(),
    );

    m.insert("msg.watch.status".into(), "文件监视器：{}".into());

    m.insert("msg.watch.limit_status".into(), "监视器显示行数：{}".into());

    m.insert(
        "msg.watch.limit_success".into(),
        "监视器显示行数已设为 {}".into(),
    );

    m.insert(
        "msg.watch.limit_error".into(),
        "无效的监视器行数：'{}'。请输入正数。".into(),
    );

    m.insert("msg.where.current_dir".into(), "当前目录：{}".into());

    m.insert("msg.where.executable".into(), "ntc 可执行文件：{}".into());

    m.insert("msg.setGit.status".into(), "Git 集成：{}".into());

    m.insert("msg.setGit.on".into(), "已启用 Git 集成。".into());

    m.insert("msg.setGit.off".into(), "已禁用 Git 集成。".into());

    m.insert("msg.setGit.error".into(), "用法：config git ON|OFF".into());

    m.insert("msg.setIV.status".into(), "启动介绍：{}".into());

    m.insert(
        "msg.setIV.on".into(),
        "已启用启动介绍（logo、ntpkg 与 watcher 提示）。".into(),
    );

    m.insert(
        "msg.setIV.off".into(),
        "已关闭启动介绍（不再显示 logo、ntpkg 与 watcher 提示）。".into(),
    );

    m.insert(
        "msg.setIV.error".into(),
        "用法：config intro_view ON|OFF".into(),
    );

    m.insert("msg.setSN.status".into(), "截图文件名前缀：{}".into());

    m.insert("msg.setSN.set".into(), "截图将保存为 {}_<n>.png".into());

    m.insert(
        "msg.setSN.error".into(),
        "截图文件名前缀“{}”无效；请使用 1-32 个字母、数字、'-' 或 '_'".into(),
    );

    m.insert("msg.showcg.label_snip_name".into(), "截图名称：".into());
    m.insert("msg.showcg.label_intro_view".into(), "启动介绍：".into());
    m.insert(
        "msg.showcg.label_integration_shell".into(),
        "集成 Shell：".into(),
    );
    m.insert("msg.showcg.label_code_tools".into(), "Code tools：".into());
    m.insert("msg.showcg.label_nfe_layout".into(), "nfe 布局：".into());
    m.insert("msg.showcg.label_nfe_thumb".into(), "nfe 缩略图：".into());
    m.insert("msg.showcg.label_nfe_density".into(), "nfe 密度：".into());
    m.insert(
        "msg.showcg.label_nfe_hidden".into(),
        "nfe 隐藏文件：".into(),
    );
    m.insert("msg.showcg.label_nfe_sort".into(), "nfe 排序：".into());

    m.insert("msg.setDV.status".into(), "目录视图：{}".into());

    m.insert("msg.setDV.on".into(), "已启用目录视图。".into());

    m.insert("msg.setDV.off".into(), "已禁用目录视图。".into());

    m.insert(
        "msg.setDV.error".into(),
        "用法：config dir_view ON|OFF".into(),
    );

    m.insert("msg.setUC.status".into(), "更新检查：{}".into());

    m.insert("msg.setUC.on".into(), "已启用每日新版本提醒。".into());

    m.insert("msg.setUC.off".into(), "已禁用更新检查。".into());

    m.insert(
        "msg.setUC.error".into(),
        "用法：config update_check ON|OFF".into(),
    );

    m.insert(
        "msg.update.available".into(),
        "有新的 NTC {}（你用的是 {}）— 在 {} 中运行 'ntc --upgrade' 或查看 {}".into(),
    );

    m.insert("msg.setIdle.status".into(), "空闲提示：{}".into());

    m.insert(
        "msg.setIdle.on".into(),
        "空闲提示已开启：空提示符会逐条推荐命令".into(),
    );

    m.insert("msg.setIdle.off".into(), "空闲提示已关闭".into());

    m.insert(
        "msg.setIdle.error".into(),
        "未知值：{}（用 ON 或 OFF）".into(),
    );

    m.insert(
        "msg.setFV.error".into(),
        "用法：config file_view ON|OFF".into(),
    );
    m.insert(
        "msg.setACS.status".into(),
        "cd/tp/tpb/gos 自动清屏：{}".into(),
    );
    m.insert(
        "msg.setACS.on".into(),
        "已启用自动清屏（导航时清屏）。".into(),
    );
    m.insert(
        "msg.setACS.off".into(),
        "已禁用自动清屏（导航时保留历史输出）。".into(),
    );
    m.insert(
        "msg.setACS.error".into(),
        "用法：config auto_clear_screen ON|OFF".into(),
    );
    m.insert("msg.setFV.off".into(), "文件视图已禁用。".into());
    m.insert(
        "msg.setFV.on".into(),
        "文件视图已启用。切换目录后会显示文件。".into(),
    );
    m.insert("msg.setFV.status".into(), "文件视图：{}".into());
    m.insert(
        "msg.setSZ.error".into(),
        "大小设置无效。用法：config size all|file|dir ON|OFF".into(),
    );
    m.insert("msg.setSZ.off".into(), "已禁用 {} 的自动大小计算。".into());
    m.insert("msg.setSZ.on".into(), "已启用 {} 的自动大小计算。".into());
    m.insert(
        "msg.setSZ.slow_warn".into(),
        "警告：自动大小计算使用 --care；每次 cd/teleport 都可能明显变慢。".into(),
    );
    m.insert(
        "msg.setSZ.status".into(),
        "自动大小：文件 {}，目录 {}".into(),
    );
    m.insert("msg.setSZ.target_status".into(), "{} 的自动大小：{}".into());
    m.insert(
        "msg.setSZ.usage".into(),
        "用法：config size all|file|dir ON|OFF".into(),
    );
    m.insert(
        "msg.setTD.error".into(),
        "用法：config todo format <txt|md|json|toml|yaml|html>".into(),
    );
    m.insert(
        "msg.setTD.set".into(),
        "待办格式已设为 {}（文件：future_todo.{}）。".into(),
    );
    m.insert("msg.setTD.status".into(), "待办格式：{}".into());
    m.insert(
        "msg.showcg.auto_size_value".into(),
        "文件 {}，目录 {}".into(),
    );
    m.insert("msg.showcg.label_auto_size".into(), "自动大小：".into());
    m.insert("msg.showcg.label_file_view".into(), "文件视图：".into());
    m.insert(
        "msg.showcg.label_auto_clear_screen".into(),
        "自动清屏：".into(),
    );
    m.insert("msg.showcg.label_exec_info".into(), "执行信息：".into());
    m.insert(
        "msg.showcg.label_serve_mdview".into(),
        "Serve Markdown 编辑器：".into(),
    );

    m.insert("msg.showcg.label_serve_ral".into(), "服务 ral：".into());
    m.insert("msg.showcg.label_serve_ran".into(), "服务 ran：".into());
    m.insert("msg.showcg.label_serve_mycom".into(), "服务 mycom：".into());
    m.insert(
        "msg.showcg.label_serve_calmath".into(),
        "服务 calmath：".into(),
    );
    m.insert(
        "msg.showcg.label_serve_igcare".into(),
        "服务 igcare：".into(),
    );
    m.insert(
        "msg.showcg.label_serve_deadlock".into(),
        "服务 deadlock：".into(),
    );

    m.insert(
        "msg.showcg.label_serve_tutorial".into(),
        "服务 tutorial：".into(),
    );

    m.insert(
        "msg.showcg.label_serve_network".into(),
        "服务 network：".into(),
    );

    m.insert(
        "msg.showcg.label_serve_editor".into(),
        "服务 editor：".into(),
    );
    m.insert("msg.setDT.status".into(), "提示符日期时间为：{}".into());
    m.insert("msg.setDT.on".into(), "已启用提示符日期时间。".into());
    m.insert("msg.setDT.off".into(), "已关闭提示符日期时间。".into());
    m.insert("msg.setDT.error".into(), "用法：config datetime ON|OFF".into());
    m.insert("msg.setCS.status".into(), "提示符光标符号：{}（{}）".into());
    m.insert("msg.setCS.set".into(), "已设置提示符光标符号：{}（{}）".into());
    m.insert("msg.setCS.error".into(), "用法：config curzor_symbol <1-6>（1=> 2=$ 3=% 4=# 5=:! 6=@）".into());
}

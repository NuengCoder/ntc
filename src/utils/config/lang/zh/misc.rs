use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "misc.clear.type_help".into(),
        "输入 'help' 查看可用命令，输入 'exit' 退出。".into(),
    );

    m.insert(
        "misc.clear.welcome".into(),
        "欢迎使用 ntc {} - 导航, 工具包, 中心".into(),
    );

    m.insert(
        "misc.ds.example1".into(),
        " ds src # 使用配置深度搜索".into(),
    );

    m.insert(
        "misc.ds.example2".into(),
        " ds src -d 3 # 搜索最多3层深度".into(),
    );

    m.insert(
        "misc.ds.example3".into(),
        " ds test # 部分匹配：找到 test_utils/ 等".into(),
    );

    m.insert(
        "misc.ds.usage".into(),
        "用法：ds <模式> [-d <深度>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.fs.example1".into(),
        " fs main.c # 使用配置深度搜索".into(),
    );

    m.insert(
        "misc.fs.example2".into(),
        " fs main.c -d 5 # 搜索最多5层深度".into(),
    );

    m.insert(
        "misc.fs.example3".into(),
        " fs main # 部分匹配：找到 main_helper.c 等".into(),
    );

    m.insert(
        "misc.fs.usage".into(),
        "用法：fs <模式> [-d <深度>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("misc.fsc.copied".into(), "'{}' 已复制到剪贴板！".into());

    m.insert(
        "misc.fsc.copy_prompt".into(),
        "复制到剪贴板？（y/N）：".into(),
    );

    m.insert("misc.fsc.done_opt".into(), "0. 完成".into());

    m.insert("misc.fsc.done_str".into(), "完成。".into());

    m.insert(
        "misc.fsc.example1".into(),
        " fsc main.rs # 搜索然后选择文件显示".into(),
    );

    m.insert(
        "misc.fsc.example2".into(),
        " fsc main.rs -c # 同时搜索被忽略的路径".into(),
    );

    m.insert(
        "misc.fsc.found".into(),
        "找到 {} 个文件匹配 \"{}\"：".into(),
    );

    m.insert("misc.fsc.invalid_input".into(), "无效的输入。".into());

    m.insert("misc.fsc.invalid_selection".into(), "无效的选择。".into());

    m.insert("misc.fsc.not_file".into(), "所选路径不是文件。".into());

    m.insert("misc.fsc.select_prompt".into(), "选择要显示的文件：".into());

    m.insert(
        "misc.fsc.skipped".into(),
        "已跳过（不支持的格式）：{}".into(),
    );

    m.insert(
        "misc.fsc.usage".into(),
        "用法：fsc <模式> [-d <深度>] [-c|--care] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.gs.example1".into(),
        " gs main # 使用配置深度搜索文件内容".into(),
    );

    m.insert(
        "misc.gs.example2".into(),
        " gs main -d 5 # 搜索最多5层深度".into(),
    );

    m.insert(
        "misc.gs.example3".into(),
        " gs -I main # 交互模式（浏览结果，Enter打开）".into(),
    );

    m.insert(
        "misc.gs.example4".into(),
        " gs -I main -d 3 # 带深度限制的交互模式".into(),
    );

    m.insert(
        "misc.gs.example5".into(),
        " gs main -d 5 -l 10 # 仅显示前10个匹配".into(),
    );

    m.insert(
        "misc.gs.example6".into(),
        " gs main -p \"*.rs\" # 仅搜索匹配glob的文件".into(),
    );

    m.insert(
        "misc.gs.example7".into(),
        " gs main -s size # 按文件大小排序 (line|path|size, 裸-s=line)".into(),
    );

    m.insert(
        "misc.gs.example8".into(),
        " gs error\\|warning # 或搜索：匹配任意一个词 (a\\|b)".into(),
    );

    m.insert(
        "misc.gs.example9".into(),
        " gs -w main # 只匹配整行（去首尾空白）正好是 'main' 的行".into(),
    );

    m.insert(
        "misc.gs.example10".into(),
        " gs -z Main -h # 区分大小写，行以 'Main' 开头".into(),
    );

    m.insert(
        "misc.gs.pager.header".into(),
        " gs: {}/{} 个匹配 | 页 {}/{} (10/页) ".into(),
    );

    m.insert("misc.gs.pager.hint_help".into(), "?=帮助".into());
    m.insert("misc.gs.pager.hint_pattern".into(), "f=模式".into());
    m.insert("misc.gs.pager.hint_filters".into(), "x/h/g/w/z=筛选".into());
    m.insert("misc.gs.pager.hint_open".into(), "Enter/e=打开".into());
    m.insert("misc.gs.pager.hint_row".into(), "0-9=行".into());
    m.insert("misc.gs.pager.hint_move".into(), "j/k".into());
    m.insert("misc.gs.pager.hint_page".into(), "n/p".into());
    m.insert(
        "misc.gs.pager.hint_context".into(),
        "c=上下文 ({}/{})".into(),
    );
    m.insert("misc.gs.pager.hint_quit".into(), "q=退出".into());
    m.insert(
        "misc.gs.pager.help_title".into(),
        "GS 交互模式 — 按键".into(),
    );
    m.insert(
        "misc.gs.pager.help_body".into(),
        "  j/k、↑/↓    移动            n/p、空格、←/→  翻页\n  0-9          跳转到行        Home/End        首行/末行\n  Enter/e      在编辑器中打开  f 模式   c 上下文行数\n  x 字面  z 区分大小写  h 开头  g 结尾  w 整行".into(),
    );
    m.insert(
        "misc.gs.pager.help_close".into(),
        "Esc 或 q 关闭帮助  ·  稍后再按 ? 打开  ·  q 退出 gs -I".into(),
    );
    m.insert("misc.gs.pager.hint_type".into(), "输入模式".into());
    m.insert("misc.gs.pager.hint_accept".into(), "Enter=确认".into());
    m.insert("misc.gs.pager.hint_cancel".into(), "Esc=取消".into());
    m.insert("misc.gs.pager.pattern_box".into(), "模式: ".into());
    m.insert("misc.gs.pager.searching".into(), "搜索中…".into());

    m.insert(
        "misc.gs.i_renamed".into(),
        "gs: -i 已改为 -I（gs -I 打开交互式分页）".into(),
    );

    m.insert(
        "misc.gs.mode_conflict".into(),
        "gs: -h、-g、-w 不能同时使用（只能选一个）".into(),
    );

    m.insert(
        "misc.gs.no_pipe_path".into(),
        "gs: -p 不能与管道输入混用 (管道传输的是文本而非文件)".into(),
    );

    m.insert(
        "misc.gs.pipe_sort_only_line".into(),
        "gs: 管道输入仅支持 -s line (path/size 需要文件)".into(),
    );

    m.insert("misc.gs.searching".into(), "正在搜索内容...".into());

    m.insert(
        "misc.gs.searching_header".into(),
        "正在搜索内容 \"{}\"（深度：{}）...".into(),
    );

    m.insert("misc.gs.depth_unlimited".into(), "无限".into());

    m.insert(
        "misc.gs.many_results".into(),
        "gs：找到 {} 个匹配，显示前5,000个。请缩小搜索范围。".into(),
    );

    m.insert(
        "misc.gs.usage".into(),
        "用法：gs <模式> [-d <深度>] [-l <数量>] [-A <n>] [-B <n>] [-I] [-x] [-h|-g|-w] [-z] [-p <glob>]... [-s [line|path|size]]".into(),
    );

    m.insert("misc.wi.not_dir".into(), "wi：不是目录：'{}'".into());

    m.insert("misc.wi.start_error".into(), "wi：无法监视：{}".into());

    m.insert("misc.wi.usage".into(), "用法：wi [路径] [-c|--cmd <命令>] [-d|--delay <秒>] [-l|--log]".into());

    m.insert(
        "misc.locate.example1".into(),
        " locate main.c # 搜索文件和目录（配置深度）".into(),
    );

    m.insert(
        "misc.locate.example2".into(),
        " locate main.c -d 5 # 搜索最多5层深度".into(),
    );

    m.insert(
        "misc.locate.example3".into(),
        " locate main # 部分匹配：找到 main.c, main_helper/ 等".into(),
    );

    m.insert(
        "misc.locate.header".into(),
        "{} \"{}\"（{} 个结果）：".into(),
    );

    m.insert(
        "misc.locate.label_didyoumean".into(),
        "您是不是要找？".into(),
    );

    m.insert("misc.locate.label_exact".into(), "精确匹配".into());

    m.insert("misc.locate.label_partial".into(), "部分匹配".into());

    m.insert(
        "misc.locate.no_results".into(),
        "\n未找到 \"{}\" 的结果\n".into(),
    );

    m.insert(
        "misc.locate.usage".into(),
        "用法：locate <模式> [-d <深度>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("misc.mkd.created".into(), "已创建目录：{}".into());

    m.insert("misc.mkd.error".into(), "mkd：{}：{}".into());

    m.insert("misc.mkd.missing".into(), "mkd：缺少操作数".into());

    m.insert("misc.mkf.created".into(), "已创建文件：{}".into());

    m.insert("misc.mkf.error".into(), "mkf：{}：{}".into());

    m.insert("misc.mkf.exists".into(), "已存在：{}".into());

    m.insert("misc.mkf.missing".into(), "mkf：缺少操作数".into());

    m.insert("misc.ne.create_failed".into(), "无法创建模板：{}".into());

    m.insert(
        "misc.ne.created_hyper".into(),
        "已创建 hyper 项目：{}".into(),
    );

    m.insert("misc.ne.created_super".into(), "已创建超级模板：{}".into());

    m.insert("misc.ne.created_template".into(), "已创建模板：{}".into());

    m.insert("misc.ne.editor_error".into(), "编辑器错误：{}".into());

    m.insert(
        "misc.ne.file_missing".into(),
        "文件不存在：{}。使用 --init <文件> 或 --super <文件> 创建它。".into(),
    );

    m.insert("misc.ne.hyper_error".into(), "Hyper 项目错误：{}".into());

    m.insert("misc.ne.missing_file".into(), "ne：缺少文件参数".into());

    m.insert("misc.ne.one_file".into(), "一次只能创建一个文件".into());

    m.insert(
        "misc.ne.open_not_created".into(),
        "-I 文件必须是正在创建的文件之一：{}".into(),
    );

    m.insert(
        "misc.ne.usage_open".into(),
        "用法：-I <文件> 必须是最后一个参数（仅限一个文件）".into(),
    );

    m.insert(
        "misc.ne.opened_welcome".into(),
        "已在 {} 中打开欢迎屏幕".into(),
    );

    m.insert(
        "misc.ne.usage_hyper".into(),
        "用法：ne --hyper <名称> --lang <语言>（名称不能包含扩展名）".into(),
    );

    m.insert("misc.pathcp.copied".into(), "路径已复制到剪贴板：{}".into());

    m.insert("misc.pip.found".into(), "在以下位置找到 pip：{}".into());

    m.insert(
        "misc.pip.not_found".into(),
        "在 venv/Scripts 目录中未找到 pip".into(),
    );

    m.insert("misc.rmd.error".into(), "rmd：{}：{}".into());

    m.insert("misc.rmd.missing".into(), "rmd：缺少操作数".into());

    m.insert("misc.rmd.not_dir".into(), "rmd：'{}' 不是目录".into());

    m.insert("misc.rmd.not_exist".into(), "rmd：'{}' 不存在".into());

    m.insert("misc.rmd.removed".into(), "已删除目录：{}".into());

    m.insert(
        "misc.rmd.no_match".into(),
        "rmd：没有匹配 '{}' 的目录".into(),
    );

    m.insert(
        "misc.rmd.pattern_matches".into(),
        "{} 个目录匹配 '{}'：".into(),
    );

    m.insert("misc.rmd.confirm_delete".into(), "删除 {} 个目录？".into());

    m.insert("misc.rmd.cancelled".into(), "已取消。".into());

    m.insert("misc.rmf.error".into(), "rmf：{}：{}".into());

    m.insert(
        "misc.rmf.is_dir".into(),
        "rmf：'{}' 是目录（请使用 rmd）".into(),
    );

    m.insert("misc.rmf.missing".into(), "rmf：缺少操作数".into());

    m.insert("misc.rmf.not_exist".into(), "rmf：'{}' 不存在".into());

    m.insert("misc.rmf.no_match".into(), "rmf：没有文件匹配 '{}'".into());

    m.insert(
        "misc.rmf.pattern_matches".into(),
        "有 {} 个文件匹配 '{}'：".into(),
    );

    m.insert(
        "misc.rmf.confirm_delete".into(),
        "删除匹配 '{}' 的 {} 个文件吗？".into(),
    );

    m.insert(
        "misc.rmf.confirm_again".into(),
        "真的确定吗？{} 个文件将被永久删除。".into(),
    );

    m.insert("misc.rmf.cancelled".into(), "已取消。".into());

    m.insert("misc.rmf.removed".into(), "已删除：{}".into());

    m.insert(
        "misc.rnmd.bad_pattern".into(),
        "rnmd：'{}' 和 '{}' 必须使用相同数量的 '*' 通配符".into(),
    );

    m.insert(
        "misc.rnmd.clear_failed".into(),
        "rnmd：无法清除已存在的目标 '{}'".into(),
    );

    m.insert("misc.rnmd.error".into(), "rnmd：{}".into());

    m.insert(
        "misc.rnmd.exists".into(),
        "rnmd：'{}' 已存在（使用 -f|--force 覆盖）".into(),
    );

    m.insert("misc.rnmd.missing".into(), "rnmd：缺少操作数".into());

    m.insert(
        "misc.rnmd.no_match".into(),
        "rnmd：没有目录匹配 '{}'".into(),
    );

    m.insert("misc.rnmd.not_dir".into(), "rnmd：'{}' 不是目录".into());

    m.insert("misc.rnmd.not_exist".into(), "rnmd：'{}' 不存在".into());

    m.insert(
        "misc.rnmd.pattern_done".into(),
        "已重命名 {} 个匹配 '{}' 的目录".into(),
    );

    m.insert(
        "misc.rnmd.pattern_exists".into(),
        "rnmd：'{}' 已存在 — 未重命名任何目录。请添加 -f|--force 覆盖".into(),
    );

    m.insert(
        "misc.rnmd.pattern_new".into(),
        "rnmd：'{}' 是通配模式，'{}' 也必须是通配模式（含 '*'）".into(),
    );

    m.insert(
        "misc.rnmd.renamed".into(),
        "目录已重命名 '{}' -> '{}'".into(),
    );

    m.insert(
        "misc.rnmd.sub_done".into(),
        "已重命名 {} 个目录：将 '{}' 替换为 '{}'".into(),
    );

    m.insert("misc.rnmd.same".into(), "rnmd：源和目标相同：'{}'".into());

    m.insert(
        "misc.rnmd.usage".into(),
        " 用法：rnmd <旧名称|模式> <新名称|模式> [-f] 或 rnmd -s <文本> [-rp <替换>] [-e|--ext <扩展名,...>] [目录]".into(),
    );

    m.insert(
        "misc.rnmf.bad_pattern".into(),
        "rnmf：'{}' 和 '{}' 必须使用相同数量的 '*' 通配符".into(),
    );

    m.insert(
        "misc.rnmf.cannot_overwrite_dir".into(),
        "rnmf：无法用文件覆盖目录 '{}'".into(),
    );

    m.insert(
        "misc.rnmf.clear_failed".into(),
        "rnmf：无法清除已存在的目标 '{}'".into(),
    );

    m.insert("misc.rnmf.error".into(), "rnmf：{}".into());

    m.insert(
        "misc.rnmf.exists".into(),
        "rnmf：'{}' 已存在（使用 -f|--force 覆盖）".into(),
    );

    m.insert(
        "misc.rnmf.is_dir".into(),
        "rnmf：'{}' 是目录（请使用 rnmd）".into(),
    );

    m.insert("misc.rnmf.missing".into(), "rnmf：缺少操作数".into());

    m.insert(
        "misc.rnmf.no_match".into(),
        "rnmf：没有文件匹配 '{}'".into(),
    );

    m.insert("misc.rnmf.not_exist".into(), "rnmf：'{}' 不存在".into());

    m.insert(
        "misc.rnmf.pattern_done".into(),
        "已重命名 {} 个匹配 '{}' 的文件".into(),
    );

    m.insert(
        "misc.rnmf.pattern_exists".into(),
        "rnmf：'{}' 已存在 — 未重命名任何文件。请添加 -f|--force 覆盖".into(),
    );

    m.insert(
        "misc.rnmf.pattern_new".into(),
        "rnmf：'{}' 是通配模式，'{}' 也必须是通配模式（含 '*'）".into(),
    );

    m.insert("misc.rnmf.renamed".into(), "已重命名 '{}' -> '{}'".into());

    m.insert(
        "misc.rnmf.sub_done".into(),
        "已重命名 {} 个文件：将 '{}' 替换为 '{}'".into(),
    );

    m.insert("misc.rnmf.same".into(), "rnmf：源和目标相同：'{}'".into());

    m.insert(
        "misc.rnmf.usage".into(),
        " 用法：rnmf <旧名称|模式> <新名称|模式> [-f] 或 rnmf -s <文本> [-rp <替换>] [-e|--ext <扩展名,...>] [目录]".into(),
    );

    m.insert("misc.mv.error".into(), "mv：{}".into());

    m.insert(
        "misc.mv.exists".into(),
        "mv：目标已存在：'{}'（使用 -f 覆盖）".into(),
    );

    m.insert("misc.mv.missing".into(), "mv：缺少操作数".into());

    m.insert("misc.mv.moved".into(), "已移动 '{}' -> '{}'".into());

    m.insert("misc.mv.not_exist".into(), "mv：源不存在：'{}'".into());

    m.insert("misc.mv.no_match".into(), "mv：没有匹配的文件：'{}'".into());

    m.insert("misc.mv.dst_dir".into(), "mv：目标必须是目录：'{}'".into());

    m.insert("misc.mv.wild_done".into(), "已移动 {} 个文件到 '{}'".into());

    m.insert(
        "misc.mv.usage".into(),
        "用法：mv <源|@tp|通配符> <目标|@tp> [-f]".into(),
    );

    m.insert("misc.cp.error".into(), "cp：{}".into());

    m.insert(
        "misc.cp.exists".into(),
        "cp：目标已存在：'{}'（使用 -f 覆盖）".into(),
    );

    m.insert("misc.cp.missing".into(), "cp：缺少操作数".into());

    m.insert("misc.cp.copied".into(), "已复制 '{}' -> '{}'".into());

    m.insert("misc.cp.not_exist".into(), "cp：源不存在：'{}'".into());

    m.insert("misc.cp.no_match".into(), "cp：没有匹配的文件：'{}'".into());

    m.insert("misc.cp.dst_dir".into(), "cp：目标必须是目录：'{}'".into());

    m.insert("misc.cp.wild_done".into(), "已复制 {} 个文件到 '{}'".into());

    m.insert("misc.cp.same".into(), "cp：源和目标是同一文件：'{}'".into());

    m.insert(
        "misc.cp.usage".into(),
        "用法：cp <源|@tp|通配符> <目标|@tp> [-f]".into(),
    );

    m.insert(
        "misc.say.example1".into(),
        " say \"hello world\" --loop 5 -n # 5行".into(),
    );

    m.insert(
        "misc.say.example2".into(),
        " say \"hello world\" --loop 3 -t # 1行，重复3次".into(),
    );

    m.insert(
        "misc.say.loop_exceed".into(),
        "--loop 值超过最大值（{}），已限制".into(),
    );

    m.insert(
        "misc.say.loop_invalid".into(),
        "无效的 --loop 值 '{}'，使用1".into(),
    );

    m.insert(
        "misc.say.loop_requires".into(),
        "--loop 需要一个数字，使用1".into(),
    );

    m.insert(
        "misc.say.loop_warning".into(),
        "--loop 值不能小于1，使用1".into(),
    );

    m.insert(
        "misc.say.usage".into(),
        "用法：say <文本> [--loop N] [-n|-t]".into(),
    );

    m.insert(
        "misc.nprintf.usage".into(),
        "用法：nprintf <格式> [参数...]".into(),
    );

    m.insert(
        "misc.nprintf.example1".into(),
        " nprintf \"%s 有 %d 项\\n\" cart 3 # 格式化一行".into(),
    );

    m.insert(
        "misc.nprintf.example2".into(),
        " nprintf \"%.2f%%\\n\" 93.5 # 宽度和精度".into(),
    );

    m.insert(
        "misc.nprintf.invalid_number".into(),
        "nprintf: '{}'：无效数字".into(),
    );

    m.insert(
        "misc.show_env.activate_hint".into(),
        "运行 'python_activate' 激活虚拟环境".into(),
    );

    m.insert("misc.show_env.active".into(), "虚拟环境".into());

    m.insert("misc.show_env.and_more".into(), "... 及另外 {} 个".into());

    m.insert("misc.show_env.cwd_label".into(), "当前目录：".into());

    m.insert(
        "misc.show_env.deactivate_hint".into(),
        "运行 'deactivate' 退出虚拟环境".into(),
    );

    m.insert("misc.show_env.not_active".into(), "虚拟环境".into());

    m.insert("misc.show_env.not_set".into(), "（未设置）".into());

    m.insert("misc.show_env.os_label".into(), "操作系统：".into());

    m.insert(
        "misc.show_env.other_header".into(),
        "其他Python/Venv变量：".into(),
    );

    m.insert("misc.show_env.path_full".into(), "PATH（完整）：".into());

    m.insert(
        "misc.show_env.path_header".into(),
        "PATH（前几个条目）：".into(),
    );

    m.insert("misc.show_env.shell_label".into(), "Shell：".into());

    m.insert("misc.show_env.summary_header".into(), "摘要：".into());

    m.insert("misc.show_env.sys_header".into(), "系统信息：".into());

    m.insert(
        "misc.show_env.venv_header".into(),
        "Python虚拟环境：".into(),
    );

    m.insert("misc.size.bytes_label".into(), "字节：".into());

    m.insert("misc.size.calculating".into(), "正在计算目录大小...".into());

    m.insert("misc.size.human_label".into(), "可读格式：".into());

    m.insert("misc.size.path_label".into(), "路径：".into());

    m.insert("misc.size.time_label".into(), "耗时：".into());

    m.insert("misc.size.title".into(), "当前目录大小".into());

    m.insert(
        "misc.tp.example_info".into(),
        "示例：tp info my_project".into(),
    );

    m.insert("misc.tp.info_canonical".into(), "规范路径".into());

    m.insert("misc.tp.info_exists".into(), "存在".into());

    m.insert("misc.tp.info_global".into(), "全局".into());

    m.insert("misc.tp.info_index".into(), "索引".into());

    m.insert("misc.tp.info_name".into(), "名称".into());

    m.insert("misc.tp.info_path".into(), "路径".into());

    m.insert("misc.tp.info_source".into(), "来源".into());

    m.insert("misc.tp.info_title".into(), "传送保存点信息".into());

    m.insert(
        "misc.tp.invalid_format".into(),
        "无效的格式。使用：tp rnm <旧名称> to <新名称>".into(),
    );

    m.insert("misc.tp.not_found".into(), "未找到保存点 '{}'".into());

    m.insert(
        "misc.tp.type_help".into(),
        "输入 'tp help' 查看用法。".into(),
    );

    m.insert(
        "misc.tp.unknown_subcmd".into(),
        "未知的 tp 子命令：{}".into(),
    );

    m.insert(
        "misc.tp.usage_add".into(),
        "用法：tp add <名称> [路径]".into(),
    );

    m.insert("misc.tp.usage_info".into(), "用法：tp info <名称>".into());

    m.insert(
        "misc.tp.usage_jump".into(),
        "用法：tp jump <名称|编号>".into(),
    );

    m.insert(
        "misc.tp.usage_rm".into(),
        "用法：tp rm <名称|编号>[, <名称|编号>, ...]".into(),
    );

    m.insert(
        "misc.tp.usage_rnm".into(),
        "用法：tp rnm <旧名称> to <新名称>".into(),
    );

    m.insert("misc.tpb.unknown".into(), "未知的 tpb 选项：{}".into());

    m.insert("misc.tpb.usage".into(), "用法：".into());

    m.insert(
        "misc.tpb.usage_basic".into(),
        " tpb - 传送到上一个位置".into(),
    );

    m.insert(
        "misc.tpb.usage_clear".into(),
        " tpb clear - 清除传送历史".into(),
    );

    m.insert(
        "misc.tpb.usage_history".into(),
        " tpb history - 显示传送历史".into(),
    );

    m.insert("cmd.ui.status".into(), "UI 模式：{}".into());
    m.insert("cmd.ui.mode_normal".into(), "normal".into());
    m.insert("cmd.ui.mode_modern".into(), "modern".into());
    m.insert("cmd.ui.set_normal".into(), "UI 模式已设为 normal".into());
    m.insert("cmd.ui.set_modern".into(), "UI 模式已设为 modern".into());
    m.insert(
        "cmd.ui.error".into(),
        "ui: 未知模式 '{}'（请使用 normal 或 modern）".into(),
    );

    m.insert("misc.venva.activated".into(), "已激活：{}".into());

    m.insert(
        "misc.venva.activating".into(),
        "正在激活虚拟环境：{}".into(),
    );

    m.insert(
        "misc.venva.active_info".into(),
        "虚拟环境现已激活。pip和python命令将使用此环境。".into(),
    );

    m.insert(
        "misc.venva.already_in".into(),
        "已在虚拟环境中。请先使用 'deactivate' 退出。".into(),
    );

    m.insert("misc.venva.failed".into(), "激活失败：{}".into());

    m.insert(
        "misc.venva.no_script".into(),
        "未在以下位置找到激活脚本：{}".into(),
    );

    m.insert(
        "misc.venva.not_found".into(),
        "未找到虚拟环境。用法：python_activate <环境名称>".into(),
    );

    m.insert("misc.venvd.deactivated".into(), "虚拟环境已停用".into());

    m.insert("misc.venvd.not_in_venv".into(), "不在虚拟环境中".into());

    m.insert(
        "misc.qur.stdin_needs_select".into(),
        "qur：管道输入需要 -s \"<模式>\"（例如 cmd | qur -s \"foo\"）。".into(),
    );

    m.insert(
        "misc.qur.mode_conflict".into(),
        "qur：-h、-g 和 -w 不能同时使用（请选一个）".into(),
    );

    m.insert(
        "misc.qel.usage".into(),
        "用法：qel 'PATTERN { ACTION }' [文件...]  |  qel -f program.qel [文件...]  |  qel -e 'PROGRAM' [文件...]".into(),
    );
    m.insert(
        "misc.qel.example1".into(),
        " qel '{ print $1, $3 }' data.txt".into(),
    );
    m.insert(
        "misc.qel.example2".into(),
        " qel -F, --header '{ total += $amount } END { print total }' data.csv".into(),
    );
    m.insert(
        "misc.qel.example3".into(),
        " gs TODO | qel '/urgent/ { n++ } END { print n }'".into(),
    );
    m.insert(
        "misc.qel.example4".into(),
        " qel --json-lines '{ print $name }' events.jsonl".into(),
    );
    m.insert("misc.qel.parse_error".into(), "qel：解析错误：{}".into());
    m.insert(
        "misc.qel.runtime_error".into(),
        "qel：运行时错误：{}".into(),
    );
    m.insert("misc.qel.input_error".into(), "qel：输入错误：{}".into());
    m.insert("misc.qel.usage_error".into(), "qel：用法错误：{}".into());
    m.insert(
        "misc.qel.unknown_flag".into(),
        "qel：未知选项（使用 --help 查看支持的参数）。".into(),
    );
    m.insert(
        "misc.qel.no_program".into(),
        "qel：未提供程序（请使用带引号的程序、-e 或 -f）。".into(),
    );
    m.insert(
        "misc.qel.no_input".into(),
        "qel：没有输入；请传入文件或通过管道输入。".into(),
    );
    m.insert(
        "misc.qel.program_file_error".into(),
        "qel：无法读取程序文件 '{}'：{}".into(),
    );
    m.insert(
        "misc.qel.input_file_error".into(),
        "qel：无法读取输入：{}".into(),
    );

    m.insert(
        "misc.head.usage".into(),
        "用法：head [N] [file]（N 默认为 10；未给文件时读取管道输入）".into(),
    );

    m.insert(
        "misc.tail.usage".into(),
        "用法：tail [N] [file]（N 默认为 10；未给文件时读取管道输入）".into(),
    );

    m.insert(
        "misc.betw.usage".into(),
        "用法：betw A[:B] [file]（A/B：行号，f|s|h=首行，l|g|e=末行，m=中间，fm|mf=25%，ml|lm=75%，ffm/llm/fml/lmf=八分位，Np=百分比；未给文件时读取管道输入）"
            .into(),
    );

    m.insert(
        "misc.betw.invalid_range".into(),
        "betw：范围“{}”无效（请用 A:B 行号、f/l/m 别名或 Np 百分比）".into(),
    );

    m.insert(
        "misc.skip.usage".into(),
        "用法：skip [N] [file]  |  skip -x <lines> [file]（未给文件时读取管道输入）".into(),
    );

    m.insert("misc.window.bad_arg".into(), "{}：意外的参数 '{}'".into());

    m.insert(
        "misc.window.no_input".into(),
        "{}：没有输入（请通过管道传入或指定文件）".into(),
    );

    m.insert(
        "misc.sort.usage".into(),
        "用法：sort [-r] [-n] [-u] [-f] [file]（未指定文件时读取管道输入）".into(),
    );

    m.insert("misc.sort.bad_arg".into(), "sort：未知选项 '{}'".into());

    m.insert(
        "misc.rev.usage".into(),
        "用法：rev [-u] [file]（反转每行的字符；-u 则改为上下翻转行顺序；未指定文件时读取管道输入）".into(),
    );

    m.insert(
        "misc.rev.bad_arg".into(),
        "rev：意外的参数 '{}'（用法：rev [-u] [file]）".into(),
    );

    m.insert(
        "misc.trim.usage".into(),
        "用法：trim <pattern> [文本]   （或：<命令> | trim <pattern> [...]）".into(),
    );

    m.insert(
        "misc.trim.empty_pattern".into(),
        "trim：模式不能为空".into(),
    );

    m.insert("misc.show_env.ntc_header".into(), "NTC 环境变量：".into());

    m.insert(
        "misc.show_env.ntc_empty".into(),
        "（未设置 — 使用：config env NAME value）".into(),
    );

    m.insert(
        "misc.show_env.ntc_local".into(),
        "本地 (ntconfig.toml)".into(),
    );

    m.insert("misc.show_env.ntc_global".into(), "全局 (ntc 配置)".into());

    m.insert("misc.show_env.ntc_session".into(), "会话 (-os)".into());

    m.insert("misc.show_env.os_header".into(), "操作系统环境：".into());

    m.insert(
        "misc.show_env.os_more".into(),
        "……以及另外 {} 个（使用 'showenv --all'）".into(),
    );

    m.insert(
        "misc.show_env.os_masked".into(),
        "***（使用 'showenv --all' 显示）".into(),
    );

    m.insert(
        "misc.count.usage".into(),
        "用法：count <needle> [text]   （或：<command> | count <needle>）".into(),
    );

    m.insert(
        "misc.count.line_usage".into(),
        "用法：<command> | count -l|--line   （统计管道输出的行数；不接受 <needle>）".into(),
    );

    m.insert(
        "misc.count.line_no_input".into(),
        "count -l：需要管道输入（例如：<command> | count -l）".into(),
    );

    m.insert(
        "misc.count.line_bad_flag".into(),
        "count -l：-l|--line 不接受值，也不能与其他标志组合（收到 '{}'）".into(),
    );
    m.insert(
        "misc.exit.in_editor".into(),
        "无法在 ntceditor 内退出 ntc - 请关闭编辑器退出（Ctrl+Q 隐藏终端）".into(),
    );
    m.insert(
        "misc.exit.no_nested_ntc".into(),
        "无法在 ntceditor 内再嵌套一个 ntc 外壳 - 此终端已在运行 ntc".into(),
    );
    m.insert(
        "misc.ne.already_in_editor".into(),
        "你已经在编辑器中".into(),
    );
    m.insert("misc.qur.cancelled".into(), "已取消替换。".into());
    m.insert(
        "misc.qur.confirm".into(),
        "要替换 {} 个文件中的 {} 处内容吗？[y/N]：".into(),
    );
    m.insert(
        "misc.qur.display_needs_select".into(),
        "qur：-dp 需要 -s \"<pattern>\"（例如 qur *.* -s \"foo\" -dp）。".into(),
    );
    m.insert(
        "misc.qur.empty_replace".into(),
        "qur：-rp 需要替换内容（例如 -rp \"bar\"）。".into(),
    );
    m.insert(
        "misc.qur.empty_select".into(),
        "qur：-s 需要一个模式（例如 -s \"foo\"）。".into(),
    );
    m.insert(
        "misc.qur.example1".into(),
        "  qur # 列出匹配默认 glob *.* 的文件（递归）".into(),
    );
    m.insert(
        "misc.qur.example2".into(),
        "  qur *.rs -s \"TODO|FIXME\" # 每个文件的摘要（任一匹配）".into(),
    );
    m.insert(
        "misc.qur.example3".into(),
        "  qur *.rs -sxzg \"TODO|FIXME\" -dp # 字面量、区分大小写、结尾匹配".into(),
    );
    m.insert(
        "misc.qur.example4".into(),
        "  qur *.md -s \"old\" -rp \"new\" -d 3 # 预览、确认、替换".into(),
    );
    m.insert(
        "misc.qur.files_header".into(),
        "匹配查询的文件（{}）：".into(),
    );
    m.insert(
        "misc.qur.many_results".into(),
        "qur：找到 {} 个匹配，仅显示前 5,000 个。请缩小搜索范围。".into(),
    );
    m.insert("misc.qur.no_files".into(), "qur：没有文件匹配“{}”。".into());
    m.insert(
        "misc.qur.no_matches".into(),
        "qur：没有匹配“{}”的内容。".into(),
    );
    m.insert(
        "misc.qur.replace_needs_select".into(),
        "qur：-rp 需要 -s \"<pattern>\"（例如 qur *.* -s \"old\" -rp \"new\"）。".into(),
    );
    m.insert(
        "misc.qur.replace_preview".into(),
        "将“{}”替换为“{}” — 共 {} 处，涉及 {} 个文件：".into(),
    );
    m.insert(
        "misc.qur.replaced".into(),
        "已替换 {} 个文件中的 {} 处内容。".into(),
    );
    m.insert("misc.qur.searching".into(), "正在查询文件...".into());
    m.insert(
        "misc.qur.skipped".into(),
        "已跳过 {} 个文件（无法读取/写入失败）。".into(),
    );
    m.insert(
        "misc.qur.summary_header".into(),
        "“{}”的匹配（{} 行，共 {} 个文件）：".into(),
    );
    m.insert(
        "misc.qur.summary_hint".into(),
        "添加 -dp 查看详细行（类似 gs），或添加 -rp \"new\" 进行替换。".into(),
    );
    m.insert(
        "misc.qur.usage".into(),
        "用法：qur [glob] [-s \"pattern\"] [-rp \"replacement\"] [-dp] [-d <depth>] [-l <limit>] [-x] [-z] [-h|-g|-w]"
            .into(),
    );
    m.insert(
        "misc.rmd.deadlock_vault_admin_only".into(),
        "rmd：“{}”包含 deadlock 保险库，只能由 root/管理员删除".into(),
    );
    m.insert(
        "misc.rmf.deadlock_vault_admin_only".into(),
        "rmf：“{}”是 deadlock 保险库，只能由 root/管理员删除".into(),
    );

    m.insert(
        "misc.ne.legacy_windows_unsupported".into(),
        "Windows 7/8/8.1 不支持编辑器。请改用 `serve editor`（网页编辑器）或 `serve http-server`。".into(),
    );

    m.insert(
        "misc.nfe.legacy_windows_unsupported".into(),
        "Windows 7/8/8.1 不支持文件资源管理器。请改用 `serve editor` 或 `serve http-server`。".into(),
    );
    m.insert("misc.clear.type_help".into(), "输入 'help' 查看可用命令，输入 'exit' 退出。\nTAB 切换到下一个幽灵提示，Right 接受\nSHIFT+TAB 切换到上一个提示。".into());
    m.insert("misc.wi.usage".into(), "用法：wi [路径] [-c|--cmd <命令>] [-d|--delay <秒>] [-l|--log]".into());
    m.insert("misc.wi.missing_cmd".into(), "wi: -c/--cmd 需要一个命令".into());
    m.insert("misc.wi.invalid_delay".into(), "wi: 无效延迟 '{}'（应为正秒数）".into());
    m.insert("misc.wi.cmd_forbidden".into(), "wi: 拒绝运行 '{}'（不允许运行 wi 本身或 TUI 命令）".into());
    m.insert("misc.nsheet.legacy_windows_unsupported".into(), "Windows 7/8/8.1 不支持终端电子表格查看器。请改用 `serve nsheet`（网页电子表格）。".into());
}

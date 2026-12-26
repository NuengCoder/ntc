use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "misc.count.usage".into(),
        "Usage: count <needle> [text]   (or: <command> | count <needle>)".into(),
    );

    m.insert(
        "misc.count.line_usage".into(),
        "Usage: <command> | count -l|--line   (counts lines of piped output; takes no needle)"
            .into(),
    );

    m.insert(
        "misc.count.line_no_input".into(),
        "count -l: needs piped input (try: <command> | count -l)".into(),
    );

    m.insert(
        "misc.count.line_bad_flag".into(),
        "count -l: -l|--line takes no value and cannot be combined with other flags (got '{}')"
            .into(),
    );

    m.insert(
        "misc.trim.usage".into(),
        "Usage: trim <pattern> [text]   (or: <command> | trim <pattern> [...])".into(),
    );

    m.insert(
        "misc.trim.empty_pattern".into(),
        "trim: pattern must not be empty".into(),
    );

    m.insert(
        "misc.clear.type_help".into(),
        "Type 'help' for available commands, 'exit' to quit.".into(),
    );

    m.insert(
        "misc.clear.welcome".into(),
        "Welcome to ntc {} - Navigate, Toolkit, Center".into(),
    );

    m.insert(
        "misc.ds.example1".into(),
        " ds src # search using config depth".into(),
    );

    m.insert(
        "misc.ds.example2".into(),
        " ds src -d 3 # search up to 3 levels deep".into(),
    );

    m.insert(
        "misc.ds.example3".into(),
        " ds test # partial match: finds test_utils/ etc.".into(),
    );

    m.insert(
        "misc.ds.usage".into(),
        "Usage: ds <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.fs.example1".into(),
        " fs main.c # search using config depth".into(),
    );

    m.insert(
        "misc.fs.example2".into(),
        " fs main.c -d 5 # search up to 5 levels deep".into(),
    );

    m.insert(
        "misc.fs.example3".into(),
        " fs main # partial match: finds main_helper.c etc.".into(),
    );

    m.insert(
        "misc.fs.usage".into(),
        "Usage: fs <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("misc.fsc.copied".into(), "Copied '{}' to clipboard!".into());

    m.insert(
        "misc.fsc.copy_prompt".into(),
        "Copy to clipboard? (y/N): ".into(),
    );

    m.insert("misc.fsc.done_opt".into(), "0. Done".into());

    m.insert("misc.fsc.done_str".into(), "Done.".into());

    m.insert(
        "misc.fsc.example1".into(),
        " fsc main.rs # search then pick file to display".into(),
    );

    m.insert(
        "misc.fsc.example2".into(),
        " fsc main.rs -c # search ignored files/directories too".into(),
    );

    m.insert(
        "misc.fsc.found".into(),
        "Found {} file(s) for \"{}\":".into(),
    );

    m.insert("misc.fsc.invalid_input".into(), "Invalid input.".into());

    m.insert(
        "misc.fsc.invalid_selection".into(),
        "Invalid selection.".into(),
    );

    m.insert(
        "misc.fsc.not_file".into(),
        "Selected path is not a file.".into(),
    );

    m.insert(
        "misc.fsc.select_prompt".into(),
        "Select file to display: ".into(),
    );

    m.insert(
        "misc.fsc.skipped".into(),
        "Skipped (not support format): {}".into(),
    );

    m.insert(
        "misc.fsc.usage".into(),
        "Usage: fsc <pattern> [-d <depth>] [-c|--care] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.gs.example1".into(),
        " gs main # search file contents using config depth".into(),
    );

    m.insert(
        "misc.gs.example2".into(),
        " gs main -d 5 # search up to 5 levels deep".into(),
    );

    m.insert(
        "misc.gs.example3".into(),
        " gs -I main # interactive mode (browse results, Enter to open)".into(),
    );

    m.insert(
        "misc.gs.example4".into(),
        " gs -I main -d 3 # interactive mode with depth limit".into(),
    );

    m.insert(
        "misc.gs.example5".into(),
        " gs main -d 5 -l 10 # show only first 10 matches".into(),
    );

    m.insert(
        "misc.gs.example6".into(),
        " gs main -p \"*.rs\" # only search files matching glob".into(),
    );

    m.insert(
        "misc.gs.example7".into(),
        " gs main -s size # sort by file size (line|path|size, bare -s = line)".into(),
    );

    m.insert(
        "misc.gs.example8".into(),
        " gs error\\|warning # OR search: match either term (a\\|b)".into(),
    );

    m.insert(
        "misc.gs.example9".into(),
        " gs -w main # only lines that are exactly 'main'".into(),
    );

    m.insert(
        "misc.gs.example10".into(),
        " gs -z Main -h # case-sensitive, line starts with 'Main'".into(),
    );

    m.insert(
        "misc.gs.pager.header".into(),
        " gs: {}/{} matches | page {}/{} (10/page) ".into(),
    );

    m.insert("misc.gs.pager.hint_help".into(), "?=help".into());
    m.insert("misc.gs.pager.hint_pattern".into(), "f=pattern".into());
    m.insert(
        "misc.gs.pager.hint_filters".into(),
        "x/h/g/w/z=filters".into(),
    );
    m.insert("misc.gs.pager.hint_open".into(), "Enter/e=open".into());
    m.insert("misc.gs.pager.hint_row".into(), "0-9=row".into());
    m.insert("misc.gs.pager.hint_move".into(), "j/k".into());
    m.insert("misc.gs.pager.hint_page".into(), "n/p".into());
    m.insert(
        "misc.gs.pager.hint_context".into(),
        "c=context ({}/{})".into(),
    );
    m.insert("misc.gs.pager.hint_quit".into(), "q=quit".into());
    m.insert(
        "misc.gs.pager.help_title".into(),
        "GS INTERACTIVE — KEYS".into(),
    );
    m.insert(
        "misc.gs.pager.help_body".into(),
        "  j/k, Up/Down      move              n/p, Space, Left/Right  page\n  0-9               jump to row       Home/End                first/last\n  Enter/e           open in editor    f  pattern    c  context lines\n  x  literal   z  case   h  starts with   g  ends with   w  whole line"
            .into(),
    );
    m.insert(
        "misc.gs.pager.help_close".into(),
        "Esc or q closes this help  ·  press ? again later  ·  q quits gs -I".into(),
    );
    m.insert("misc.gs.pager.hint_type".into(), "type pattern".into());
    m.insert("misc.gs.pager.hint_accept".into(), "Enter=accept".into());
    m.insert("misc.gs.pager.hint_cancel".into(), "Esc=cancel".into());
    m.insert("misc.gs.pager.pattern_box".into(), "pattern: ".into());
    m.insert("misc.gs.pager.searching".into(), "searching…".into());

    m.insert(
        "misc.gs.i_renamed".into(),
        "gs: -i moved to -I (gs -I opens the interactive pager)".into(),
    );

    m.insert(
        "misc.gs.mode_conflict".into(),
        "gs: -h, -g and -w can't be combined (pick one)".into(),
    );

    m.insert(
        "misc.gs.no_pipe_path".into(),
        "gs: -p can't be used with piped input (pipe carries text, not files)".into(),
    );

    m.insert(
        "misc.gs.pipe_sort_only_line".into(),
        "gs: only -s line works with piped input (path/size need files)".into(),
    );

    m.insert("misc.gs.searching".into(), "Searching contents...".into());

    m.insert(
        "misc.gs.searching_header".into(),
        "Searching Contents \"{}\" (depth: {})...".into(),
    );

    m.insert("misc.gs.depth_unlimited".into(), "unlimited".into());

    m.insert(
        "misc.gs.many_results".into(),
        "gs: {} matches found, showing first 5,000. Narrow your search.".into(),
    );

    m.insert(
        "misc.gs.usage".into(),
        "Usage: gs <pattern> [-d <depth>] [-l <limit>] [-A <n>] [-B <n>] [-I] [-x] [-h|-g|-w] [-z] [-p <glob>]... [-s [line|path|size]] [-if <files,...>] [-ie <exts,...>] [-id <dirs,...>] [--ignore <files|dir/>] [-c|--care]"
            .into(),
    );

    m.insert(
        "misc.qur.usage".into(),
        "Usage: qur [glob] [-s \"pattern\"] [-rp \"replacement\"] [-dp] [-d <depth>] [-l <limit>] [-x] [-z] [-h|-g|-w] [-if <files,...>] [-ie <exts,...>] [-id <dirs,...>] [-i <files|dir/>] [-c|--care]"
            .into(),
    );

    m.insert(
        "misc.qur.example1".into(),
        " qur # list files matching the default glob *.* (recursive)".into(),
    );

    m.insert(
        "misc.qur.example2".into(),
        " qur *.rs -s \"TODO|FIXME\" # summary per file (either term)".into(),
    );

    m.insert(
        "misc.qur.example3".into(),
        " qur *.rs -sxzg \"TODO|FIXME\" -dp # literal, case-sensitive, ends-with".into(),
    );

    m.insert(
        "misc.qur.example4".into(),
        " qur *.md -s \"old\" -rp \"new\" -d 3 # preview, confirm, replace".into(),
    );

    m.insert("misc.qur.searching".into(), "Querying files...".into());

    m.insert(
        "misc.qur.no_files".into(),
        "qur: no files match '{}'.".into(),
    );

    m.insert(
        "misc.qur.no_matches".into(),
        "qur: no matches for '{}'.".into(),
    );

    m.insert(
        "misc.qur.files_header".into(),
        "Files matching query ({}):".into(),
    );

    m.insert(
        "misc.qur.summary_header".into(),
        "Matches for \"{}\" ({} lines in {} files):".into(),
    );

    m.insert(
        "misc.qur.summary_hint".into(),
        "Add -dp for detailed lines (like gs), or -rp \"new\" to replace.".into(),
    );

    m.insert(
        "misc.qur.replace_preview".into(),
        "Replace \"{}\" with \"{}\" — {} occurrences in {} files:".into(),
    );

    m.insert(
        "misc.qur.confirm".into(),
        "Replace {} occurrences in {} files? [y/N]:".into(),
    );

    m.insert("misc.qur.cancelled".into(), "Replace cancelled.".into());

    m.insert(
        "misc.qur.replaced".into(),
        "Replaced {} occurrences in {} files.".into(),
    );

    m.insert(
        "misc.qur.skipped".into(),
        "Skipped {} files (unreadable/write failed).".into(),
    );

    m.insert(
        "misc.qur.many_results".into(),
        "qur: {} matches found, showing first 5,000. Narrow your search.".into(),
    );

    m.insert(
        "misc.qur.replace_needs_select".into(),
        "qur: -rp needs -s \"<pattern>\" (e.g. qur *.* -s \"old\" -rp \"new\").".into(),
    );

    m.insert(
        "misc.qur.display_needs_select".into(),
        "qur: -dp needs -s \"<pattern>\" (e.g. qur *.* -s \"foo\" -dp).".into(),
    );

    m.insert(
        "misc.qur.empty_select".into(),
        "qur: -s needs a pattern (e.g. -s \"foo\").".into(),
    );

    m.insert(
        "misc.qur.empty_replace".into(),
        "qur: -rp needs a replacement (e.g. -rp \"bar\").".into(),
    );

    m.insert(
        "misc.qur.stdin_needs_select".into(),
        "qur: piped input needs -s \"<pattern>\" (e.g. cmd | qur -s \"foo\").".into(),
    );

    m.insert(
        "misc.qur.mode_conflict".into(),
        "qur: -h, -g and -w can't be combined (pick one)".into(),
    );

    m.insert(
        "misc.qel.usage".into(),
        "Usage: qel 'PATTERN { ACTION }' [file...]  |  qel -f program.qel [file...]  |  qel -e 'PROGRAM' [file...]".into(),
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
    m.insert("misc.qel.parse_error".into(), "qel: parse error: {}".into());
    m.insert(
        "misc.qel.runtime_error".into(),
        "qel: runtime error: {}".into(),
    );
    m.insert("misc.qel.input_error".into(), "qel: input error: {}".into());
    m.insert("misc.qel.usage_error".into(), "qel: usage error: {}".into());
    m.insert(
        "misc.qel.unknown_flag".into(),
        "qel: unknown option (use --help for the accepted flags).".into(),
    );
    m.insert(
        "misc.qel.no_program".into(),
        "qel: no program supplied (use a quoted program, -e, or -f).".into(),
    );
    m.insert(
        "misc.qel.no_input".into(),
        "qel: no input; pass a file or pipe text in.".into(),
    );
    m.insert(
        "misc.qel.program_file_error".into(),
        "qel: cannot read program file '{}': {}".into(),
    );
    m.insert(
        "misc.qel.input_file_error".into(),
        "qel: cannot read input: {}".into(),
    );

    m.insert(
        "misc.head.usage".into(),
        "Usage: head [N] [file]  (N defaults to 10; reads piped input when no file)".into(),
    );

    m.insert(
        "misc.tail.usage".into(),
        "Usage: tail [N] [file]  (N defaults to 10; reads piped input when no file)".into(),
    );

    m.insert(
        "misc.betw.usage".into(),
        "Usage: betw A[:B] [file]  (A/B: line, f|s|h=first, l|g|e=last, m=mid, fm|mf=25%, ml|lm=75%, ffm/llm/fml/lmf=eighths, Np=percent; reads piped input when no file)"
            .into(),
    );

    m.insert(
        "misc.betw.invalid_range".into(),
        "betw: invalid range '{}' (use A:B with line numbers, f/l/m aliases or Np percent)".into(),
    );

    m.insert(
        "misc.skip.usage".into(),
        "Usage: skip [N] [file]  |  skip -x <lines> [file]  (reads piped input when no file)"
            .into(),
    );

    m.insert(
        "misc.window.bad_arg".into(),
        "{}: unexpected argument '{}'".into(),
    );

    m.insert(
        "misc.window.no_input".into(),
        "{}: no input (pipe something in or give a file)".into(),
    );

    m.insert(
        "misc.sort.usage".into(),
        "Usage: sort [-r] [-n] [-u] [-f] [file]  (reads piped input when no file)".into(),
    );

    m.insert(
        "misc.sort.bad_arg".into(),
        "sort: unknown option '{}'".into(),
    );

    m.insert(
        "misc.rev.usage".into(),
        "Usage: rev [-u] [file]  (reverses each line's characters; -u flips the line order upside down instead; reads piped input when no file)"
            .into(),
    );

    m.insert(
        "misc.rev.bad_arg".into(),
        "rev: unexpected argument '{}' (usage: rev [-u] [file])".into(),
    );

    m.insert("misc.wi.not_dir".into(), "wi: not a directory: '{}'".into());

    m.insert("misc.wi.start_error".into(), "wi: cannot watch: {}".into());

    m.insert("misc.wi.usage".into(), "Usage: wi [path] [-c|--cmd <cmd>] [-d|--delay <seconds>] [-l|--log]".into());

    m.insert(
        "misc.locate.example1".into(),
        " locate main.c # search files and dirs (config depth)".into(),
    );

    m.insert(
        "misc.locate.example2".into(),
        " locate main.c -d 5 # search up to 5 levels deep".into(),
    );

    m.insert(
        "misc.locate.example3".into(),
        " locate main # partial match: finds main.c, main_helper/ etc.".into(),
    );

    m.insert(
        "misc.locate.header".into(),
        "{} for \"{}\" ({} result(s)):".into(),
    );

    m.insert(
        "misc.locate.label_didyoumean".into(),
        "Did you mean?".into(),
    );

    m.insert("misc.locate.label_exact".into(), "Exact matches".into());

    m.insert("misc.locate.label_partial".into(), "Partial matches".into());

    m.insert(
        "misc.locate.no_results".into(),
        "\nNo results for \"{}\"\n".into(),
    );

    m.insert(
        "misc.locate.usage".into(),
        "Usage: locate <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("misc.mkd.created".into(), "Created directory: {}".into());

    m.insert("misc.mkd.error".into(), "mkd: {}: {}".into());

    m.insert("misc.mkd.missing".into(), "mkd: missing operand".into());

    m.insert("misc.mkf.created".into(), "Created file: {}".into());

    m.insert("misc.mkf.error".into(), "mkf: {}: {}".into());

    m.insert("misc.mkf.exists".into(), "Already exists: {}".into());

    m.insert("misc.mkf.missing".into(), "mkf: missing operand".into());

    m.insert(
        "misc.ne.already_in_editor".into(),
        "You are already in editor".into(),
    );

    m.insert(
        "misc.exit.in_editor".into(),
        "Cannot exit ntc inside ntceditor - close the editor to leave (Ctrl+Q hides the terminal)"
            .into(),
    );

    m.insert(
        "misc.exit.no_nested_ntc".into(),
        "Cannot stack an ntc shell inside ntceditor - this terminal already runs ntc".into(),
    );

    m.insert(
        "misc.ne.create_failed".into(),
        "Could not create template: {}".into(),
    );

    m.insert(
        "misc.ne.created_hyper".into(),
        "Created hyper project: {}".into(),
    );

    m.insert(
        "misc.ne.created_super".into(),
        "Created super template: {}".into(),
    );

    m.insert(
        "misc.ne.created_template".into(),
        "Created template: {}".into(),
    );

    m.insert("misc.ne.editor_error".into(), "Editor error: {}".into());

    m.insert(
        "misc.ne.file_missing".into(),
        "File not found: {}. Use --init <file> or --super <file> to create it.".into(),
    );

    m.insert(
        "misc.ne.hyper_error".into(),
        "Hyper project error: {}".into(),
    );

    m.insert(
        "misc.ne.missing_file".into(),
        "ne: missing file operand".into(),
    );

    m.insert(
        "misc.ne.one_file".into(),
        "Only one file can be created at a time".into(),
    );

    m.insert(
        "misc.ne.open_not_created".into(),
        "-I file must be one of the files being created: {}".into(),
    );

    m.insert(
        "misc.ne.usage_open".into(),
        "Usage: -I <file> must be the last argument (exactly one file)".into(),
    );

    m.insert(
        "misc.ne.opened_welcome".into(),
        "Opened welcome screen in {}".into(),
    );

    m.insert(
        "misc.ne.usage_hyper".into(),
        "Usage: ne --hyper <name> --lang <lang> (name must not contain extension)".into(),
    );

    m.insert(
        "misc.pathcp.copied".into(),
        "Path copied to clipboard: {}".into(),
    );

    m.insert("misc.pip.found".into(), "pip found at: {}".into());

    m.insert(
        "misc.pip.not_found".into(),
        "pip not found in venv/Scripts directory".into(),
    );

    m.insert("misc.rmd.error".into(), "rmd: {}: {}".into());

    m.insert("misc.rmd.missing".into(), "rmd: missing operand".into());

    m.insert(
        "misc.rmd.not_dir".into(),
        "rmd: '{}' is not a directory".into(),
    );

    m.insert(
        "misc.rmd.not_exist".into(),
        "rmd: '{}' does not exist".into(),
    );

    m.insert("misc.rmd.removed".into(), "Removed directory: {}".into());

    m.insert(
        "misc.rmd.no_match".into(),
        "rmd: no directories match '{}'".into(),
    );

    m.insert(
        "misc.rmd.pattern_matches".into(),
        "{} dir(s) match '{}':".into(),
    );

    m.insert("misc.rmd.confirm_delete".into(), "Delete {} dir(s)?".into());

    m.insert("misc.rmd.cancelled".into(), "Cancelled.".into());

    m.insert(
        "misc.rmd.deadlock_vault_admin_only".into(),
        "rmd: '{}' holds the deadlock vault and can only be removed by root/administrator".into(),
    );

    m.insert("misc.rmf.error".into(), "rmf: {}: {}".into());

    m.insert(
        "misc.rmf.is_dir".into(),
        "rmf: '{}' is a directory (use rmd instead)".into(),
    );

    m.insert("misc.rmf.missing".into(), "rmf: missing operand".into());

    m.insert(
        "misc.rmf.not_exist".into(),
        "rmf: '{}' does not exist".into(),
    );

    m.insert(
        "misc.rmf.no_match".into(),
        "rmf: no files match '{}'".into(),
    );

    m.insert(
        "misc.rmf.pattern_matches".into(),
        "{} file(s) match '{}':".into(),
    );

    m.insert(
        "misc.rmf.confirm_delete".into(),
        "Delete {} file(s) matched by '{}'?".into(),
    );

    m.insert(
        "misc.rmf.confirm_again".into(),
        "Are you sure? {} file(s) will be gone for good.".into(),
    );

    m.insert("misc.rmf.cancelled".into(), "Cancelled.".into());

    m.insert("misc.rmf.removed".into(), "Removed: {}".into());

    m.insert(
        "misc.rmf.deadlock_vault_admin_only".into(),
        "rmf: '{}' is the deadlock vault and can only be removed by root/administrator".into(),
    );

    m.insert(
        "misc.rnmd.bad_pattern".into(),
        "rnmd: '{}' and '{}' must use the same number of '*' wildcards".into(),
    );

    m.insert(
        "misc.rnmd.clear_failed".into(),
        "rnmd: cannot clear existing target '{}'".into(),
    );

    m.insert("misc.rnmd.error".into(), "rnmd: {}".into());

    m.insert(
        "misc.rnmd.exists".into(),
        "rnmd: '{}' already exists (use -f|--force to overwrite)".into(),
    );

    m.insert("misc.rnmd.missing".into(), "rnmd: missing operand".into());

    m.insert(
        "misc.rnmd.no_match".into(),
        "rnmd: no directories match '{}'".into(),
    );

    m.insert(
        "misc.rnmd.not_dir".into(),
        "rnmd: '{}' is not a directory".into(),
    );

    m.insert(
        "misc.rnmd.not_exist".into(),
        "rnmd: '{}' does not exist".into(),
    );

    m.insert(
        "misc.rnmd.pattern_done".into(),
        "Renamed {} dir(s) matching '{}'".into(),
    );

    m.insert(
        "misc.rnmd.pattern_exists".into(),
        "rnmd: '{}' already exists - nothing renamed. Add -f|--force to overwrite".into(),
    );

    m.insert(
        "misc.rnmd.pattern_new".into(),
        "rnmd: '{}' is a pattern, so '{}' must be a pattern too (with '*')".into(),
    );

    m.insert(
        "misc.rnmd.renamed".into(),
        "Renamed directory '{}' -> '{}'".into(),
    );

    m.insert(
        "misc.rnmd.sub_done".into(),
        "Renamed {} dir(s): replaced '{}' with '{}'".into(),
    );

    m.insert(
        "misc.rnmd.same".into(),
        "rnmd: source and target are the same: '{}'".into(),
    );

    m.insert(
        "misc.rnmd.usage".into(),
        " Usage: rnmd <old|pattern> <new|pattern> [-f]  |  rnmd -s <text> [-rp <text>] [-e|--ext <ext,...>] [dir]".into(),
    );

    m.insert(
        "misc.rnmf.bad_pattern".into(),
        "rnmf: '{}' and '{}' must use the same number of '*' wildcards".into(),
    );

    m.insert(
        "misc.rnmf.cannot_overwrite_dir".into(),
        "rnmf: cannot overwrite directory '{}' with a file".into(),
    );

    m.insert(
        "misc.rnmf.clear_failed".into(),
        "rnmf: cannot clear existing target '{}'".into(),
    );

    m.insert("misc.rnmf.error".into(), "rnmf: {}".into());

    m.insert(
        "misc.rnmf.exists".into(),
        "rnmf: '{}' already exists (use -f|--force to overwrite)".into(),
    );

    m.insert(
        "misc.rnmf.is_dir".into(),
        "rnmf: '{}' is a directory (use rnmd instead)".into(),
    );

    m.insert("misc.rnmf.missing".into(), "rnmf: missing operand".into());

    m.insert(
        "misc.rnmf.no_match".into(),
        "rnmf: no files match '{}'".into(),
    );

    m.insert(
        "misc.rnmf.not_exist".into(),
        "rnmf: '{}' does not exist".into(),
    );

    m.insert(
        "misc.rnmf.pattern_done".into(),
        "Renamed {} file(s) matching '{}'".into(),
    );

    m.insert(
        "misc.rnmf.pattern_exists".into(),
        "rnmf: '{}' already exists - nothing renamed. Add -f|--force to overwrite".into(),
    );

    m.insert(
        "misc.rnmf.pattern_new".into(),
        "rnmf: '{}' is a pattern, so '{}' must be a pattern too (with '*')".into(),
    );

    m.insert("misc.rnmf.renamed".into(), "Renamed '{}' -> '{}'".into());

    m.insert(
        "misc.rnmf.sub_done".into(),
        "Renamed {} file(s): replaced '{}' with '{}'".into(),
    );

    m.insert(
        "misc.rnmf.same".into(),
        "rnmf: source and target are the same: '{}'".into(),
    );

    m.insert(
        "misc.rnmf.usage".into(),
        " Usage: rnmf <old|pattern> <new|pattern> [-f]  |  rnmf -s <text> [-rp <text>] [-e|--ext <ext,...>] [dir]".into(),
    );

    m.insert("misc.mv.error".into(), "mv: {}".into());

    m.insert(
        "misc.mv.exists".into(),
        "mv: target exists: '{}' (use -f to overwrite)".into(),
    );

    m.insert("misc.mv.missing".into(), "mv: missing operand".into());

    m.insert("misc.mv.moved".into(), "Moved '{}' -> '{}'".into());

    m.insert(
        "misc.mv.not_exist".into(),
        "mv: source not found: '{}'".into(),
    );

    m.insert("misc.mv.no_match".into(), "mv: no files match '{}'".into());

    m.insert(
        "misc.mv.dst_dir".into(),
        "mv: destination must be a directory: '{}'".into(),
    );

    m.insert(
        "misc.mv.wild_done".into(),
        "Moved {} file(s) to '{}'".into(),
    );

    m.insert(
        "misc.mv.usage".into(),
        "Usage: mv <src|@tp|pattern> <dst|@tp> [-f]".into(),
    );

    m.insert("misc.cp.error".into(), "cp: {}".into());

    m.insert(
        "misc.cp.exists".into(),
        "cp: target exists: '{}' (use -f to overwrite)".into(),
    );

    m.insert("misc.cp.missing".into(), "cp: missing operand".into());

    m.insert("misc.cp.copied".into(), "Copied '{}' -> '{}'".into());

    m.insert(
        "misc.cp.not_exist".into(),
        "cp: source not found: '{}'".into(),
    );

    m.insert("misc.cp.no_match".into(), "cp: no files match '{}'".into());

    m.insert(
        "misc.cp.dst_dir".into(),
        "cp: destination must be a directory: '{}'".into(),
    );

    m.insert(
        "misc.cp.wild_done".into(),
        "Copied {} file(s) to '{}'".into(),
    );

    m.insert(
        "misc.cp.same".into(),
        "cp: source and target are the same file: '{}'".into(),
    );

    m.insert(
        "misc.cp.usage".into(),
        "Usage: cp <src|@tp|pattern> <dst|@tp> [-f]".into(),
    );

    m.insert(
        "misc.say.example1".into(),
        " say \"hello world\" --loop 5 -n # 5 lines".into(),
    );

    m.insert(
        "misc.say.example2".into(),
        " say \"hello world\" --loop 3 -t # 1 line, 3 times".into(),
    );

    m.insert(
        "misc.say.loop_exceed".into(),
        "--loop value exceeds max ({}), clamping".into(),
    );

    m.insert(
        "misc.say.loop_invalid".into(),
        "Invalid --loop value '{}', using 1".into(),
    );

    m.insert(
        "misc.say.loop_requires".into(),
        "--loop requires a number, using 1".into(),
    );

    m.insert(
        "misc.say.loop_warning".into(),
        "--loop value cannot be less than 1, using 1".into(),
    );

    m.insert(
        "misc.say.usage".into(),
        "Usage: say <text> [--loop N] [-n|-t]".into(),
    );

    m.insert(
        "misc.nprintf.usage".into(),
        "Usage: nprintf <format> [arguments...]".into(),
    );

    m.insert(
        "misc.nprintf.example1".into(),
        " nprintf \"%s has %d items\\n\" cart 3 # Format one line".into(),
    );

    m.insert(
        "misc.nprintf.example2".into(),
        " nprintf \"%.2f%%\\n\" 93.5 # Width and precision".into(),
    );

    m.insert(
        "misc.nprintf.invalid_number".into(),
        "nprintf: '{}': invalid number".into(),
    );

    m.insert(
        "misc.show_env.activate_hint".into(),
        "Run 'python_activate' to activate a virtual environment".into(),
    );

    m.insert(
        "misc.show_env.active".into(),
        "Virtual environment is".into(),
    );

    m.insert("misc.show_env.and_more".into(), "... and {} more".into());

    m.insert(
        "misc.show_env.cwd_label".into(),
        "Current directory:".into(),
    );

    m.insert(
        "misc.show_env.deactivate_hint".into(),
        "Run 'deactivate' to exit the virtual environment".into(),
    );

    m.insert(
        "misc.show_env.not_active".into(),
        "Virtual environment is".into(),
    );

    m.insert("misc.show_env.not_set".into(), "(not set)".into());

    m.insert("misc.show_env.os_label".into(), "OS:".into());

    m.insert(
        "misc.show_env.other_header".into(),
        "Other Python/Venv Variables:".into(),
    );

    m.insert("misc.show_env.path_full".into(), "PATH (full):".into());

    m.insert(
        "misc.show_env.path_header".into(),
        "PATH (first few entries):".into(),
    );

    m.insert("misc.show_env.shell_label".into(), "Shell:".into());

    m.insert("misc.show_env.summary_header".into(), "Summary:".into());

    m.insert(
        "misc.show_env.sys_header".into(),
        "System Information:".into(),
    );

    m.insert(
        "misc.show_env.venv_header".into(),
        "Python Virtual Environment:".into(),
    );

    m.insert("misc.size.bytes_label".into(), "Bytes:".into());

    m.insert(
        "misc.size.calculating".into(),
        "Calculating directory size...".into(),
    );

    m.insert("misc.size.human_label".into(), "Human:".into());

    m.insert("misc.size.path_label".into(), "Path:".into());

    m.insert("misc.size.time_label".into(), "Time:".into());

    m.insert("misc.size.title".into(), "Current Directory Size".into());

    m.insert(
        "misc.tp.example_info".into(),
        "Example: tp info my_project".into(),
    );

    m.insert("misc.tp.info_canonical".into(), "Canonical".into());

    m.insert("misc.tp.info_exists".into(), "Exists".into());

    m.insert("misc.tp.info_global".into(), "global".into());

    m.insert("misc.tp.info_index".into(), "Index".into());

    m.insert("misc.tp.info_name".into(), "Name".into());

    m.insert("misc.tp.info_path".into(), "Path".into());

    m.insert("misc.tp.info_source".into(), "Source".into());

    m.insert(
        "misc.tp.info_title".into(),
        "Teleport Savepoint Info".into(),
    );

    m.insert(
        "misc.tp.invalid_format".into(),
        "Invalid format. Use: tp rnm <old> to <new>".into(),
    );

    m.insert(
        "misc.tp.not_found".into(),
        "Savepoint '{}' not found".into(),
    );

    m.insert(
        "misc.tp.type_help".into(),
        "Type 'tp help' for usage.".into(),
    );

    m.insert(
        "misc.tp.unknown_subcmd".into(),
        "Unknown tp subcommand: {}".into(),
    );

    m.insert(
        "misc.tp.usage_add".into(),
        "Usage: tp add <name> [path]".into(),
    );

    m.insert("misc.tp.usage_info".into(), "Usage: tp info <name>".into());

    m.insert(
        "misc.tp.usage_jump".into(),
        "Usage: tp jump <name|number>".into(),
    );

    m.insert(
        "misc.tp.usage_rm".into(),
        "Usage: tp rm <name|number>[, <name|number>, ...]".into(),
    );

    m.insert(
        "misc.tp.usage_rnm".into(),
        "Usage: tp rnm <old_name> to <new_name>".into(),
    );

    m.insert("misc.tpb.unknown".into(), "Unknown tpb option: {}".into());

    m.insert("misc.tpb.usage".into(), "Usage:".into());

    m.insert(
        "misc.tpb.usage_basic".into(),
        " tpb - Teleport back to previous location".into(),
    );

    m.insert(
        "misc.tpb.usage_clear".into(),
        " tpb clear - Clear teleport history".into(),
    );

    m.insert(
        "misc.tpb.usage_history".into(),
        " tpb history - Show teleport history".into(),
    );

    m.insert("cmd.ui.status".into(), "UI mode: {}".into());
    m.insert("cmd.ui.mode_normal".into(), "normal".into());
    m.insert("cmd.ui.mode_modern".into(), "modern".into());
    m.insert("cmd.ui.set_normal".into(), "UI mode set to normal".into());
    m.insert("cmd.ui.set_modern".into(), "UI mode set to modern".into());
    m.insert(
        "cmd.ui.error".into(),
        "ui: unknown mode '{}' (use normal or modern)".into(),
    );

    m.insert("misc.venva.activated".into(), "Activated: {}".into());

    m.insert(
        "misc.venva.activating".into(),
        "Activating virtual environment: {}".into(),
    );

    m.insert(
        "misc.venva.active_info".into(),
        "Virtual environment is now active. pip and python commands will use this environment."
            .into(),
    );

    m.insert(
        "misc.venva.already_in".into(),
        "Already in a virtual environment. Use 'deactivate' to exit first.".into(),
    );

    m.insert("misc.venva.failed".into(), "Failed to activate: {}".into());

    m.insert(
        "misc.venva.no_script".into(),
        "No activate script found in: {}".into(),
    );

    m.insert(
        "misc.venva.not_found".into(),
        "No virtual environment found. Usage: python_activate <venv_name>".into(),
    );

    m.insert(
        "misc.venvd.deactivated".into(),
        "Deactivated virtual environment".into(),
    );

    m.insert(
        "misc.venvd.not_in_venv".into(),
        "Not in a virtual environment".into(),
    );

    m.insert(
        "misc.show_env.ntc_header".into(),
        "NTC environment variables:".into(),
    );

    m.insert(
        "misc.show_env.ntc_empty".into(),
        "(none set — use: config env NAME value)".into(),
    );

    m.insert(
        "misc.show_env.ntc_local".into(),
        "local (ntconfig.toml)".into(),
    );

    m.insert(
        "misc.show_env.ntc_global".into(),
        "global (ntc config)".into(),
    );

    m.insert("misc.show_env.ntc_session".into(), "session (-os)".into());

    m.insert("misc.show_env.os_header".into(), "OS environment:".into());

    m.insert(
        "misc.show_env.os_more".into(),
        "... and {} more (use 'showenv --all')".into(),
    );

    m.insert(
        "misc.show_env.os_masked".into(),
        "*** (use 'showenv --all' to reveal)".into(),
    );

    m.insert(
        "misc.ne.legacy_windows_unsupported".into(),
        "The editor is not supported on Windows 7/8/8.1. Use `serve editor` (web editor) or `serve http-server` instead."
            .into(),
    );

    m.insert(
        "misc.nfe.legacy_windows_unsupported".into(),
        "The explorer is not supported on Windows 7/8/8.1. Use `serve editor` or `serve http-server` instead."
            .into(),
    );
    m.insert("misc.clear.type_help".into(), "Type 'help' for available commands, 'exit' to quit.\nTAB cycles ghost hints forward, right to accept\nSHIFT+TAB cycles them back.".into());
    m.insert("misc.wi.usage".into(), "Usage: wi [path] [-c|--cmd <cmd>] [-d|--delay <seconds>] [-l|--log]".into());
    m.insert("misc.wi.missing_cmd".into(), "wi: -c/--cmd needs a command".into());
    m.insert("misc.wi.invalid_delay".into(), "wi: invalid delay '{}' (expected a positive number of seconds)".into());
    m.insert("misc.wi.cmd_forbidden".into(), "wi: refusing to run '{}' (wi itself and TUI commands are not allowed)".into());
    m.insert("misc.nsheet.legacy_windows_unsupported".into(), "The spreadsheet viewer is not supported on Windows 7/8/8.1. Use `serve nsheet` (web spreadsheet) instead.".into());
}

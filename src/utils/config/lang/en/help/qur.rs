use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qur.title".into(), "QUR COMMAND:".into());

    m.insert(
        "help.qur.usage".into(),
        "qur [glob] [-s \"pat\"] [-rp \"new\"] [-dp] [-d <n>] [-x] [-z] [-h|-g|-w] [-if <files,...>] [-ie <exts,...>] [-id <dirs,...>] [-i <files|dir/>] [-c|--care] ## Query files (glob defaults to *.*), select content, replace, skip ignored names".into(),
    );

    m.insert(
        "help.context.qur.ignore_value".into(),
        "Expecting a name or glob list for -if/-ie/-id/-i (e.g. \"*.log,Makefile\", \"node_modules/\")."
            .into(),
    );

    m.insert(
        "help.qur.example1".into(),
        "qur *.rs -sxzg \"TODO|FIXME\" -dp ## Literal, case-sensitive, ends-with (combined flags)"
            .into(),
    );
    m.insert("help.qur.usage_list".into(), "qur <glob> ## List matching files (one file prints its content)".into());
    m.insert("help.qur.usage_summary".into(), "qur <glob> -s \"<pat>\" ## Summary of matches per file".into());
    m.insert("help.qur.usage_detail".into(), "qur <glob> -s \"<pat>\" -dp ## Detailed matching lines".into());
    m.insert("help.qur.usage_replace".into(), "qur <glob> -s \"<old>\" -rp \"<new>\" ## Preview, confirm, replace in place".into());
    m.insert("help.qur.note".into(), "-s a|b matches either term; -x literal; -z case-sensitive; -h/-g/-w start/end/whole; combined flags work (-sxzg). Piped input works with -s.".into());
    m.insert("help.qur.example2".into(), "qur *.rs ## List matching files".into());
    m.insert("help.qur.example3".into(), "qur *.rs -s \"TODO|FIXME\" ## Match summary per file".into());
    m.insert("help.qur.example4".into(), "qur *.rs -s \"TODO|FIXME\" -dp ## Detailed matching lines".into());
    m.insert("help.qur.example5".into(), "qur *.md -s \"old\" -rp \"new\" ## Preview, confirm, replace in place".into());
    m.insert("help.qur.example6".into(), "qur *.rs -s \"TODO\" -d 2 -l 20 ## Limit depth and result count".into());
    m.insert("help.qur.example7".into(), "qur *.rs -s \"TODO\" -if \"*.min.js\" -ie \"log\" -id \"build/\" ## Skip entries".into());
    m.insert("help.qur.example8".into(), "gs error | qur -s \"timeout\" ## Search piped text".into());
}

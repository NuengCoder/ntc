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
}

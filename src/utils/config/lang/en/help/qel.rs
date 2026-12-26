use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qel.title".into(), "QEL COMMAND:".into());

    m.insert(
        "help.qel.usage".into(),
        "qel 'PATTERN { ACTION }' [file...] ## Query Eco Line: awk-inspired records and fields"
            .into(),
    );

    m.insert(
        "help.qel.section.syntax".into(),
        "SYNTAX\nqel [options] 'PROGRAM' [file...]\nrule = pattern, action, or pattern { action }\nBEGIN and END blocks run once".into(),
    );
    m.insert(
        "help.qel.section.model".into(),
        "EXECUTION\nBEGIN runs before any input\neach rule tests its pattern on every record, in order\nEND runs once after all files\nno action prints $0; no pattern runs on every record".into(),
    );
    m.insert(
        "help.qel.section.rules".into(),
        "RULES\n/regex/ matches a record; /start/, /end/ matches a range\n$1 == \"x\" and NR > 1 are expressions\nnext skips a record, nextfile skips a file, exit N stops".into(),
    );
    m.insert(
        "help.qel.section.fields".into(),
        "FIELDS\n$0 is the whole record; $1..$NF are its fields\nFS splits fields (-F , for CSV); setting $n or NF rebuilds $0 with OFS\njoin strings with .., not +".into(),
    );
    m.insert(
        "help.qel.section.vars".into(),
        "VARIABLES\nNR FNR NF FILENAME: record number, file record, field count, file\nFS OFS ORS: split and output separators\na[key] = v: ordered maps, key in a, for (k in a), delete a[key]".into(),
    );
    m.insert(
        "help.qel.section.flags".into(),
        "INPUT AND MODES\n--csv --tsv --json --json-lines: read structured records\n--header: first row gives column names, read as $name or col(\"name\")\n--awk --hash-order --allow-system: coercion, order and system()".into(),
    );
    m.insert(
        "help.qel.section.control".into(),
        "CONTROL AND OUTPUT\nif/else, while, do/while, for (init; test; step), break, continue\nfunction name(args) { return value }\nprint, printf, print > file, print >> file".into(),
    );
    m.insert(
        "help.qel.section.functions".into(),
        "BUILT-INS\nstrings: length substr index split match sub gsub sprintf\ncase and trim: tolower toupper trim ltrim rtrim\ntests: starts ends contains replace\nnumbers: int sqrt exp log sin cos tan atan2 rand srand\ncollections: keys values join sum min max\npaths and system: basename dirname ext col system fflush".into(),
    );
    m.insert(
        "help.qel.section.walkthrough".into(),
        "WORKED EXAMPLE\nrun example 3 to count rows and sum bytes per status\n--header turns $price into a named column\nthe rule runs once per row; END runs once after the file\nn and total keep their values between records".into(),
    );

    m.insert(
        "help.qel.example1".into(),
        "qel '{ print $1, $3 }' data.txt ## Print the first and third field of every record".into(),
    );
    m.insert(
        "help.qel.example2".into(),
        "qel '/ERROR/ { print NR .. \":\" .. $0 }' app.log ## Print matching lines with record numbers".into(),
    );
    m.insert(
        "help.qel.example3".into(),
        "qel --csv --header '{ count[$status]++; total_bytes[$status] += $bytes } END { for (s in count) print s, count[s], total_bytes[s] }' access.csv ## Group rows by status and total bytes".into(),
    );
    m.insert(
        "help.qel.example4".into(),
        "qel --json-lines --header '$level == \"error\" { print $time, $message }' events.jsonl ## Filter JSON objects; --header exposes object keys".into(),
    );
    m.insert(
        "help.qel.example5".into(),
        "gs TODO | qel '/urgent/ { count++ } END { print count + 0 }' ## Count pipeline input; + 0 prints 0 instead of an empty line".into(),
    );
    m.insert(
        "help.qel.example6".into(),
        "qel '/BEGIN SERVICE/, /END SERVICE/ { print }' app.log ## Print an inclusive range between two markers".into(),
    );
    m.insert(
        "help.qel.example7".into(),
        "qel -v limit=500 '$2 > limit { slow++ } END { print slow, \"requests over\", limit, \"ms\" }' metrics.log ## Pass a threshold with -v".into(),
    );
    m.insert(
        "help.qel.example8".into(),
        "qel -f report.qel sales.csv ## Keep a larger program in a reusable file (BEGIN, rules, functions and END)".into(),
    );

    m.insert(
        "help.context.qel.program".into(),
        "qel: pass a program such as '{ print $1 }' or use -f <file>.".into(),
    );
    m.insert(
        "help.context.qel.separator".into(),
        "qel: field separator follows (for example -F ,).".into(),
    );
    m.insert(
        "help.context.qel.variable".into(),
        "qel: assignment follows as name=value (for example -v limit=10).".into(),
    );
    m.insert(
        "help.context.qel.program_file".into(),
        "qel: program file path follows.".into(),
    );
    m.insert(
        "help.context.qel.program_value".into(),
        "qel: program text follows.".into(),
    );
    m.insert(
        "help.context.qel.run".into(),
        "qel: add input files, or pipe text in; use --help for the full reference.".into(),
    );
    m.insert("help.qel.example9".into(), "qel -F , '{ print $2 }' data.csv ## Custom field separator".into());
}

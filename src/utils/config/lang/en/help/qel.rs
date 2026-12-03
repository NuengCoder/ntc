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
        "Syntax: qel [options] 'PATTERN { ACTION }' [file...]. A rule is a pattern, an action, or both; BEGIN and END blocks run once.".into(),
    );
    m.insert(
        "help.qel.section.model".into(),
        "Execution: BEGIN runs before any input; each main rule tests its pattern against every record in order; END runs once after all files. A pattern without an action prints $0; an action without a pattern runs for every record.".into(),
    );
    m.insert(
        "help.qel.section.rules".into(),
        "Patterns: /regex/, comparisons such as $1 == \"x\", expressions such as NR > 1, and ranges /start/, /end/. next skips to the next record, nextfile skips the rest of the current file, exit N stops with status N.".into(),
    );
    m.insert(
        "help.qel.section.fields".into(),
        "Fields: $0 is the whole record and $1..$NF are its fields, split by FS (whitespace runs by default, -F sets another separator). Assigning $n or NF rebuilds $0 using OFS. Concatenate strings with .., not +.".into(),
    );
    m.insert(
        "help.qel.section.vars".into(),
        "Variables: NR is the total record number, FNR the record number in the current file, NF the field count, and FILENAME the current file. FS, OFS and ORS control splitting and output. Arrays are ordered maps: a[key] = value, key in a, for (k in a), delete a[key].".into(),
    );
    m.insert(
        "help.qel.section.flags".into(),
        "Input: --csv, --tsv, --json, --json-lines, --header (use the first row as column names, addressable as $name or col(\"name\")). Modes: --awk (awk coercion and concatenation), --hash-order, --allow-system.".into(),
    );
    m.insert(
        "help.qel.section.control".into(),
        "Control flow: if/else, while, do/while, for (init; test; step), for (k in array), break, continue, and function name(args) { return value }. Output: print, printf, print > file, print >> file. system() needs --allow-system.".into(),
    );
    m.insert(
        "help.qel.section.functions".into(),
        "Built-ins: length substr index split match sub gsub sprintf int sqrt exp log sin cos tan atan2 rand srand, tolower toupper trim ltrim rtrim starts ends contains replace, keys values join sum min max basename dirname ext col system fflush.".into(),
    );
    m.insert(
        "help.qel.section.walkthrough".into(),
        "Worked example: qel --csv --header '{ total += $price; n++ } END { printf \"rows=%d total=%.2f avg=%.2f\\n\", n, total, total/n }' sales.csv. Here --header makes $price a named column, the main rule runs once per row, and END runs once after the file; n and total are ordinary variables that survive between records.".into(),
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
}

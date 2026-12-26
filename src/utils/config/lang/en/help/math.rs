use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.math.eval".into(),
        "math <expr> ## Evaluate a math expression".into(),
    );

    m.insert(
        "help.math.example1".into(),
        "math 3+4*5 ## Evaluate arithmetic expression".into(),
    );

    m.insert(
        "help.math.example2".into(),
        "math sin(PI/2) ## Math with functions".into(),
    );

    m.insert(
        "help.math.example3".into(),
        "math timer 30 ## Start 30-second countdown".into(),
    );

    m.insert(
        "help.math.example4".into(),
        "math fun add myfn(x) = x+1 ## Define a function (must contain '=')".into(),
    );

    m.insert(
        "help.math.example5".into(),
        "math fun ls ## List custom functions".into(),
    );

    m.insert(
        "help.math.example6".into(),
        "math calc.ntc.math ## Run math file".into(),
    );

    m.insert(
        "help.math.file".into(),
        "math file.ntc.math ## Compile and run a math file".into(),
    );

    m.insert(
        "help.math.fun".into(),
        "math fun add/rm/edit/info/ls ## Manage custom math functions".into(),
    );

    m.insert(
        "help.math.timer".into(),
        "math timer [sec] ## Lap timer or countdown with alarm".into(),
    );

    m.insert("help.math.title".into(), "MATH COMMANDS:".into());
    m.insert("help.math.check".into(), "math check [file] ## Validate a math file".into());
    m.insert("help.math.example7".into(), "math timer ## Lap timer (no seconds)".into());
    m.insert("help.math.example8".into(), "math fun edit myfn = x+2 ## Update a function".into());
    m.insert("help.math.example9".into(), "math fun info myfn ## Show one function".into());
    m.insert("help.math.example10".into(), "math fun rm myfn ## Remove a function".into());
    m.insert("help.math.example11".into(), "math check calc.ntc.math ## Validate a math file".into());
}

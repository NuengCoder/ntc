use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.ran.platforms".into(),
        "Targets may set os = [\"windows\"] (windows, linux, mac, android, termux, wsl) or os = [\"linux@arch\"] for one distro; a target or dependency for another platform is skipped.".into(),
    );

    m.insert(
        "help.ran.check".into(),
        "ntc ran check ## Validate NTCRANFILE.toml and show where problems are".into(),
    );

    m.insert(
        "help.ran.add".into(),
        "ntc ran add <target> -c \"…\" [-m \"note\"] ## Create or update a target from the command line".into(),
    );

    m.insert(
        "help.ran.edit".into(),
        "ntc ran edit <target> -c \"…\" [-m \"note\"] ## Change an existing target; fields you do not pass stay".into(),
    );

    m.insert(
        "help.ran.deinit".into(),
        "ntc ran deinit ## Remove NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.example1".into(),
        "ntc ran ## Run default standalone target".into(),
    );

    m.insert(
        "help.ran.example2".into(),
        "ntc ran build ## Run 'build' target".into(),
    );

    m.insert(
        "help.ran.example3".into(),
        "ntc ran list ## List all targets".into(),
    );

    m.insert(
        "help.ran.dry_run".into(),
        "ntc ran --dry-run [target] ## Show the commands that would run, execute nothing".into(),
    );

    m.insert(
        "help.ran.fmt".into(),
        "ntc ran fmt <toml|json|yaml> ## Convert the ranfile to another format (-o <file>, -y)"
            .into(),
    );

    m.insert(
        "help.ran.help".into(),
        "ntc ran help ## Show ran usage".into(),
    );

    m.insert(
        "help.ran.init".into(),
        "ntc ran init ## Create a NTCRANFILE.toml template".into(),
    );

    m.insert(
        "help.ran.info".into(),
        "ntc ran info <target> ## Show one target's deps, command and run order".into(),
    );

    m.insert(
        "help.ran.list".into(),
        "ntc ran list ## List all targets in NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.run".into(),
        "ntc ran ## Run the 'standalone' target (default)".into(),
    );

    m.insert(
        "help.ran.target".into(),
        "ntc ran <target> ## Run a specific target from NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.shell_note".into(),
        "In the ntc shell, `ntc` is optional: `ran ...` works too.".into(),
    );

    m.insert(
        "help.ran.hooks".into(),
        "Targets may set good = \"…\" (after success) and bad = \"…\" (after failure or abort); only the target you run carries its hooks, never its dependencies.".into(),
    );

    m.insert(
        "help.ran.title".into(),
        "RAN / TASK RUNNER COMMANDS:".into(),
    );
    m.insert("help.ran.example4".into(), "ran build --dry-run ## Show the commands without running them".into());
    m.insert("help.ran.example5".into(), "ran add test -c \"cargo test\" -m \"Run unit tests\" ## Add a target".into());
    m.insert("help.ran.example6".into(), "ran edit test -c \"cargo test --all\" ## Change only the command".into());
    m.insert("help.ran.example7".into(), "ran init ## Create NTCRANFILE.toml".into());
    m.insert("help.ran.example8".into(), "ran info build ## Show dependencies, command and run order".into());
    m.insert("help.ran.example9".into(), "ran check ## Validate NTCRANFILE.toml".into());
    m.insert("help.ran.example10".into(), "ran fmt json -o NTCRANFILE.json ## Convert to JSON".into());
}

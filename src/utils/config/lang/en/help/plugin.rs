use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.plugin.title".into(), "PLUGIN COMMAND:".into());

    m.insert(
        "help.plugin.usage1".into(),
        "plugin list ## List installed plugins, their version and state".into(),
    );
    m.insert(
        "help.plugin.usage2".into(),
        "plugin info <id> ## Show a plugin's manifest, path and trust state".into(),
    );
    m.insert(
        "help.plugin.usage3".into(),
        "plugin install <dir|git-url> [--sha256 <hash>] ## Install and optionally verify the manifest hash".into(),
    );
    m.insert(
        "help.plugin.usage4".into(),
        "plugin trust <id> ## Record the manifest hash and enable the plugin".into(),
    );
    m.insert(
        "help.plugin.usage5".into(),
        "plugin untrust <id> ## Forget the trust record and disable the plugin".into(),
    );
    m.insert(
        "help.plugin.usage6".into(),
        "plugin enable|disable <id> ## Toggle a trusted plugin without forgetting it".into(),
    );
    m.insert(
        "help.plugin.usage7".into(),
        "plugin remove <id> ## Delete the plugin directory and its trust record".into(),
    );
    m.insert(
        "help.plugin.usage8".into(),
        "plugin run <id> <command> [args...] ## Run a plugin command".into(),
    );
    m.insert(
        "help.plugin.usage9".into(),
        "plugin <id> <command> [args...] ## Shorthand for plugin run".into(),
    );

    m.insert(
        "help.plugin.note1".into(),
        "Plugins are separate processes speaking JSON-RPC 2.0 over stdio and run with your OS permissions; a project's .ntc/plugins loads only after an explicit trust".into(),
    );
    m.insert(
        "help.plugin.note2".into(),
        "A plugin loads only when its manifest hash matches the trusted hash; editing it marks it modified".into(),
    );

    m.insert(
        "help.plugin.example1".into(),
        "plugin install ./hello-plugin ## Copy it into the store".into(),
    );
    m.insert(
        "help.plugin.example2".into(),
        "plugin trust com.example.hello ## Review, then trust and enable".into(),
    );
    m.insert(
        "help.plugin.example3".into(),
        "plugin com.example.hello greet World ## Run a command".into(),
    );
    m.insert(
        "help.plugin.example4".into(),
        "gs TODO | plugin com.example.hello filter ## Plugin commands read piped text".into(),
    );
    m.insert("help.plugin.example5".into(), "plugin list ## Show installed plugins and state".into());
    m.insert("help.plugin.example6".into(), "plugin info com.example.hello ## Show manifest, path and trust state".into());
    m.insert("help.plugin.example7".into(), "plugin install https://example.com/plugin.git --sha256 <hash> ## Verify hash".into());
    m.insert("help.plugin.example8".into(), "plugin enable com.example.hello ## Enable a trusted plugin".into());
    m.insert("help.plugin.example9".into(), "plugin disable com.example.hello ## Disable without forgetting trust".into());
    m.insert("help.plugin.example10".into(), "plugin untrust com.example.hello ## Forget trust and disable".into());
    m.insert("help.plugin.example11".into(), "plugin remove com.example.hello ## Delete the plugin and trust record".into());
}

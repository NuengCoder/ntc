use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ipcfg.title".into(), "IPCFG COMMAND:".into());

    m.insert(
        "help.ipcfg.usage".into(),
        "ipcfg [name] ## Show adapters like ipconfig/ifconfig".into(),
    );

    m.insert(
        "help.ipcfg.example1".into(),
        "ipcfg ## Show network adapters".into(),
    );
    m.insert("help.ipcfg.note".into(), "The name filter is case-insensitive and matches part of the adapter name.".into());
    m.insert("help.ipcfg.example2".into(), "ipcfg Wi-Fi ## Show adapters whose name contains Wi-Fi".into());
}

use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ipcfg.title".into(), "IPCFG 命令：".into());

    m.insert(
        "help.ipcfg.usage".into(),
        "ipcfg [名称] ## 显示网卡信息（类似 ipconfig/ifconfig）".into(),
    );

    m.insert(
        "help.ipcfg.example1".into(),
        "ipcfg ## 显示网络适配器".into(),
    );
    m.insert("help.ipcfg.note".into(), "名称过滤器不区分大小写，并与适配器名称的一部分匹配。".into());
    m.insert("help.ipcfg.example2".into(), "ipcfg Wi-Fi ## 显示名称包含 Wi-Fi 的适配器".into());
}

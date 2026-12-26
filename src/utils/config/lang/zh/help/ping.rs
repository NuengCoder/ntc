use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ping.title".into(), "PING 命令：".into());

    m.insert(
        "help.ping.usage".into(),
        "ping <主机> ## ICMP ping（-c 次数）".into(),
    );

    m.insert(
        "help.ping.flags".into(),
        "ping <主机> [-c N] [--forever] [-w 毫秒] [-s 字节] [-t TTL] [-4|-6] ## 带参数的 ICMP ping"
            .into(),
    );

    m.insert(
        "help.ping.example1".into(),
        "ping google.com ## 对 google.com 执行 ping".into(),
    );
    m.insert("help.ping.note".into(), "平台 ping 工具可能会忽略不支持的标志并打印警告。".into());
    m.insert("help.ping.example2".into(), "ping 127.0.0.1 -c 4 ## 发送 4 个回显请求".into());
    m.insert("help.ping.example3".into(), "ping example.com --forever ## Ping 直至停止".into());
    m.insert("help.ping.example4".into(), "ping example.com -6 -c 3 ## 强制 IPv6".into());
    m.insert("help.ping.example5".into(), "ping example.com -s 64 -w 2000 ## 64 字节有效负载，2000 毫秒超时".into());
    m.insert("help.ping.example6".into(), "ping example.com -q -c 2 ## 安静的总结".into());
}

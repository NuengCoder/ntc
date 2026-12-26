use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.dns.title".into(), "DNS 命令：".into());

    m.insert(
        "help.dns.usage".into(),
        "dns <主机> ## DNS查询（-t A, AAAA, MX, NS, CNAME, TXT, PTR, SOA, ALL）".into(),
    );

    m.insert(
        "help.dns.example1".into(),
        "dns example.com -t MX ## 查询 DNS MX 记录".into(),
    );
    m.insert("help.dns.example2".into(), "dns example.com ## 一条记录（默认）".into());
    m.insert("help.dns.example3".into(), "dns example.com -t AAAA ## IPv6地址".into());
    m.insert("help.dns.example4".into(), "dns example.com -t TXT ## TXT 记录".into());
    m.insert("help.dns.example5".into(), "dns example.com -t ALL ## 每个支持的记录类型".into());
    m.insert("help.dns.example6".into(), "dns example.com --json ## 机器可读的 JSON 输出".into());
}

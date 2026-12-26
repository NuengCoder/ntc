use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.dns.title".into(), "DNS COMMAND:".into());

    m.insert(
        "help.dns.usage".into(),
        "dns <host> ## DNS lookup (-t A, AAAA, MX, NS, CNAME, TXT, PTR, SOA, ALL)".into(),
    );

    m.insert(
        "help.dns.example1".into(),
        "dns example.com -t MX ## DNS MX record lookup".into(),
    );
    m.insert("help.dns.example2".into(), "dns example.com ## A record (default)".into());
    m.insert("help.dns.example3".into(), "dns example.com -t AAAA ## IPv6 address".into());
    m.insert("help.dns.example4".into(), "dns example.com -t TXT ## TXT records".into());
    m.insert("help.dns.example5".into(), "dns example.com -t ALL ## Every supported record type".into());
    m.insert("help.dns.example6".into(), "dns example.com --json ## Machine-readable JSON output".into());
}

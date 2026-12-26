use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ping.title".into(), "PING COMMAND:".into());

    m.insert(
        "help.ping.usage".into(),
        "ping <host> ## ICMP ping (-c count)".into(),
    );

    m.insert(
        "help.ping.flags".into(),
        "ping <host> [-c N] [--forever] [-w MS] [-s BYTES] [-t TTL] [-4|-6] ## ICMP echo with flags".into(),
    );

    m.insert(
        "help.ping.example1".into(),
        "ping google.com ## Ping google.com".into(),
    );
    m.insert("help.ping.note".into(), "Platform ping tools may ignore unsupported flags and print a warning.".into());
    m.insert("help.ping.example2".into(), "ping 127.0.0.1 -c 4 ## Send 4 echo requests".into());
    m.insert("help.ping.example3".into(), "ping example.com --forever ## Ping until stopped".into());
    m.insert("help.ping.example4".into(), "ping example.com -6 -c 3 ## Force IPv6".into());
    m.insert("help.ping.example5".into(), "ping example.com -s 64 -w 2000 ## 64-byte payload, 2000 ms timeout".into());
    m.insert("help.ping.example6".into(), "ping example.com -q -c 2 ## Quiet summary".into());
}

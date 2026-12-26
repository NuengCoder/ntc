use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.dns.title".into(), "DNS ຄຳສັ່ງ:".into());

    m.insert(
        "help.dns.usage".into(),
        "dns <host> ## ຄົ້ນຫາ DNS (-t A, AAAA, MX, NS, CNAME, TXT, PTR, SOA, ALL)".into(),
    );

    m.insert(
        "help.dns.example1".into(),
        "dns example.com -t MX ## ຄົ້ນຫາ DNS MX record".into(),
    );
    m.insert("help.dns.example2".into(), "dns example.com ## ບັນທຶກ (ຄ່າເລີ່ມຕົ້ນ)".into());
    m.insert("help.dns.example3".into(), "dns example.com -t AAAA ## ທີ່ຢູ່ IPv6".into());
    m.insert("help.dns.example4".into(), "dns example.com -t TXT ## ບັນທຶກ TXT".into());
    m.insert("help.dns.example5".into(), "dns example.com -t ALL ## ທຸກໆປະເພດບັນທຶກທີ່ຮອງຮັບ".into());
    m.insert("help.dns.example6".into(), "dns example.com --json ## ຜົນຜະລິດ JSON ທີ່ເຄື່ອງອ່ານໄດ້".into());
}

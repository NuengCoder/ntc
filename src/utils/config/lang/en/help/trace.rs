use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.trace.title".into(), "TRACE COMMAND:".into());

    m.insert(
        "help.trace.usage".into(),
        "trace <host> [-m N] [-w MS] ## Hop-by-hop route (tracert/traceroute, TTL-walk fallback)"
            .into(),
    );

    m.insert(
        "help.trace.example1".into(),
        "trace example.com ## Trace the route to example.com".into(),
    );
    m.insert("help.trace.note".into(), "Uses tracert on Windows and traceroute/tracepath on Unix; falls back to a TTL walk unless --no-fallback is given.".into());
    m.insert("help.trace.example2".into(), "trace 8.8.8.8 -m 15 ## Limit to 15 hops".into());
    m.insert("help.trace.example3".into(), "trace example.com -n ## Do not resolve host names".into());
    m.insert("help.trace.example4".into(), "trace example.com --no-fallback ## Fail if no traceroute tool exists".into());
}

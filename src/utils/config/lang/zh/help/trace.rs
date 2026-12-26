use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.trace.title".into(), "TRACE 命令：".into());

    m.insert(
        "help.trace.usage".into(),
        "trace <主机> [-m N] [-w 毫秒] ## 逐跳路由追踪（tracert/traceroute，回退 TTL 探测）".into(),
    );

    m.insert(
        "help.trace.example1".into(),
        "trace example.com ## 跟踪到 example.com 的路由".into(),
    );
    m.insert("help.trace.note".into(), "在 Windows 上使用 tracert，在 Unix 上使用 traceroute/tracepath；除非指定 --no-fallback，否则回退到 TTL 探测。".into());
    m.insert("help.trace.example2".into(), "trace 8.8.8.8 -m 15 ## 限制为 15 跳".into());
    m.insert("help.trace.example3".into(), "trace example.com -n ## 不解析主机名".into());
    m.insert("help.trace.example4".into(), "trace example.com --no-fallback ## 如果不存在traceroute工具则失败".into());
}

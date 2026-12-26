use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.scan.care".into(),
        "scan ext <扩展名...> --care ## 包含所有文件（care 模式）".into(),
    );

    m.insert(
        "help.scan.depth".into(),
        "scan ext <扩展名...> -d, --depth <n> ## 限制扫描深度".into(),
    );

    m.insert(
        "help.scan.dir".into(),
        "scan dir [匹配] ## 按名称匹配列出目录（* 表示全部）".into(),
    );

    m.insert(
        "help.scan.example1".into(),
        "scan ext rs ## 列出所有 .rs 文件".into(),
    );

    m.insert(
        "help.scan.example10".into(),
        "scan waep example.com/api -r -d 2 -c 32 ## 32 并发递归两层".into(),
    );

    m.insert(
        "help.scan.example2".into(),
        "scan ext rs c -d 2 ## 列出深度 2 内的 .rs/.c 文件".into(),
    );

    m.insert(
        "help.scan.example3".into(),
        "scan ext rs c -s ## 列出并显示大小与总计".into(),
    );

    m.insert(
        "help.scan.example4".into(),
        "scan port 192.168.1.1 --top 10 ## 扫描前 10 个端口".into(),
    );

    m.insert(
        "help.scan.example5".into(),
        "scan pid --sort memory --limit 10 ## 显示占用内存最多的 10 个进程".into(),
    );

    m.insert(
        "help.scan.example6".into(),
        "scan files *.rs ## 按名称匹配列出文件".into(),
    );

    m.insert(
        "help.scan.example7".into(),
        "scan dir k* ## 按名称匹配列出目录".into(),
    );

    m.insert(
        "help.scan.example8".into(),
        "scan waep http://127.0.0.1:55555/api ## 查看 ntc serve 接口暴露了哪些路径".into(),
    );

    m.insert(
        "help.scan.example9".into(),
        "scan waep example.com -x php,html --all ## 显示所有响应及 .php/.html 变体".into(),
    );

    m.insert(
        "help.scan.ext".into(),
        "scan ext <扩展名...> ## 按扩展名列出文件（不统计行数）".into(),
    );

    m.insert(
        "help.scan.files".into(),
        "scan files [匹配] ## 按名称匹配列出文件（* 表示全部）".into(),
    );

    m.insert(
        "help.scan.port".into(),
        "scan port [主机] [--top N | --ports <范围> | --all] [--json] ## TCP 端口扫描".into(),
    );

    m.insert(
        "help.scan.size".into(),
        "scan ext <扩展名...> -s, --size ## 显示大小与总计".into(),
    );

    m.insert("help.scan.title".into(), "扫描命令：".into());

    m.insert(
        "help.scan.waep".into(),
        "scan waep <主机|URL> ## 枚举网页路径（/api、/admin、/upload ...）".into(),
    );

    m.insert(
        "help.scan.waep_base".into(),
        "scan waep example.com/api -r -d 2 ## 在基础路径下递归".into(),
    );

    m.insert(
        "help.scan.waep_flags".into(),
        "scan waep <目标> [-w <文件>] [-x <扩展名,...>] [-m GET|HEAD] [-s <代码>] [--all] ## 字典、扩展名、方法、接受的状态码".into(),
    );

    m.insert(
        "help.scan.waep_recursive".into(),
        "scan waep <目标> [-r] [-d 1-4] [-c 1-64] [--timeout <毫秒>] [-H '名称: 值'] [-A <ua>] [-o <文件>] [-q] ## 递归、速度、请求头、输出".into(),
    );

    m.insert(
        "help.scan.pid".into(),
        "scan pid [localhost] [--sort memory|pid|name] [--filter <text>] [--min-memory <size>] [--max-memory <size>] [--offset <n>] [--limit <n>] ## 列出本机进程".into(),
    );

    m.insert("help.scan.example11".into(), "scan port 192.168.1.1 --ports 22,80,443 --json ## 扫描所选端口，JSON".into());
    m.insert("help.scan.example12".into(), "scan pid --filter chrome --min-memory 100MB ## 过滤过程".into());
    m.insert("help.scan.example13".into(), "scan ext rs c -d 2 -s --care ## 更深入的扫描，包括被忽略的文件".into());
}

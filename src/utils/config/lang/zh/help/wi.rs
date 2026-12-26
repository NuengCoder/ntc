use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.wi.title".into(), "WI 命令：".into());

    

    
    m.insert("help.wi.usage".into(), "wi [路径] [-c|--cmd <命令>] [-d|--delay <秒>] [-l|--log] ## 实时文件变化流；带 -c 时类似 watch：每 N 秒（默认 2）运行一次命令，-l 写入 wi.log".into());
    m.insert("help.wi.example1".into(), "wi -c df -h -d 2 ## 类似 `watch -n 2 df -h`：每 2 秒刷新命令输出".into());
    m.insert("help.wi.note".into(), "wi 仅用于观察；-c 在延迟后对每组变化运行命令；-l 将输出追加到 wi.log。".into());
    m.insert("help.wi.example2".into(), "wi src ## 查看src文件夹".into());
    m.insert("help.wi.example3".into(), "wi -c \"cargo test\" -d 2 -l ## 更改后运行测试并记录输出".into());
    m.insert("help.wi.example4".into(), "wi -c \"df -h\" -d 2 ## 手表式命令刷新".into());
}

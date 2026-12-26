use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.wi.title".into(), "WI COMMAND:".into());

    

    
    m.insert("help.wi.usage".into(), "wi [path] [-c|--cmd <cmd>] [-d|--delay <seconds>] [-l|--log] ## Live file-change feed; with -c it acts like watch: run <cmd> every N seconds (default 2), -l appends to wi.log".into());
    m.insert("help.wi.example1".into(), "wi -c df -h -d 2 ## Like `watch -n 2 df -h`: refresh the command output every 2 seconds".into());
    m.insert("help.wi.note".into(), "wi is observe-only; -c runs the command on each change batch after the delay; -l appends output to wi.log.".into());
    m.insert("help.wi.example2".into(), "wi src ## Watch the src folder".into());
    m.insert("help.wi.example3".into(), "wi -c \"cargo test\" -d 2 -l ## Run tests after changes and log output".into());
    m.insert("help.wi.example4".into(), "wi -c \"df -h\" -d 2 ## Watch-style command refresh".into());
}

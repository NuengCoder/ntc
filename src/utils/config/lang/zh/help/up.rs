use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.up.title".into(), "UP 命令：".into());

    m.insert(
        "help.up.usage".into(),
        "up <文件> <url> ## 上传文件（默认 multipart POST；--put, --raw, -a, --bearer, -F, -H, -d）".into(),
    );

    m.insert(
        "help.up.example1".into(),
        "up ./file.zip https://example.com/upload ## 上传文件".into(),
    );
    m.insert("help.up.example2".into(), "up ./file.zip https://example.com/upload --put ## 使用PUT".into());
    m.insert("help.up.example3".into(), "up ./file.zip https://example.com/upload --raw ## 发送原始文件字节".into());
    m.insert("help.up.example4".into(), "up ./file.zip https://example.com/upload -a user:pass ## 基本授权".into());
    m.insert("help.up.example5".into(), "up ./file.zip https://example.com/upload --bearer TOKEN ## 不记名令牌".into());
    m.insert("help.up.example6".into(), "up ./file.zip https://example.com/upload -F key=value ## 添加表单字段".into());
}

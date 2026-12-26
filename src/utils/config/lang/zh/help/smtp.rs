use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.smtp.title".into(), "SMTP 命令：".into());

    m.insert(
        "help.smtp.usage".into(),
        "smtp ## SMTP邮件客户端（--id, -i, -u, -pwd, -s, -b, -f, --to）".into(),
    );

    m.insert(
        "help.smtp.example1".into(),
        "smtp --id 1 ## 打开 SMTP 客户端配置 1".into(),
    );
    m.insert("help.smtp.usage_init".into(), "smtp -i ## 交互式创建个人资料".into());
    m.insert("help.smtp.usage_profile".into(), "smtp -i <server> -p <port> -u <user> -pwd <password> ## 直接创建个人资料".into());
    m.insert("help.smtp.usage_ls".into(), "smtp --id-ls ## 列出已保存的配置文件".into());
    m.insert("help.smtp.usage_send".into(), "smtp --id <id> --to <email> -s <subject> -b <body> ## 发送邮件".into());
    m.insert("help.smtp.usage_attach".into(), "smtp --id <id> --to <email> -f report.pdf,images/ ## 带附件发送".into());
    m.insert("help.smtp.usage_info".into(), "smtp --id-info <id> [--deadlock] ## 显示个人资料详细信息或透露密码".into());
    m.insert("help.smtp.usage_rm".into(), "smtp --id-rm <id> ## 删除个人资料".into());
    m.insert("help.smtp.usage_template".into(), "smtp init [file] ## 创建 SMTP 配置模板".into());
    m.insert("help.smtp.note".into(), "smtp --help 打印完整的参数参考；--deadlock 可以显示或使用已保存的密码。".into());
    m.insert("help.smtp.example2".into(), "smtp -i ## 交互式创建个人资料".into());
    m.insert("help.smtp.example3".into(), "smtp --id-ls ## 列出个人资料".into());
    m.insert("help.smtp.example4".into(), "smtp --id 1 --to someone@example.com -s \"Hello\" -b \"Body text\" ## 发送消息".into());
    m.insert("help.smtp.example5".into(), "smtp --id 1 --to a@b.c -f report.pdf -s \"Report\" -b \"See attached\" ## 带附件发送".into());
    m.insert("help.smtp.example6".into(), "smtp --id-info 1 ## 显示个人资料详细信息".into());
    m.insert("help.smtp.example7".into(), "smtp --id-rm 1 ## 删除个人资料 1".into());
}

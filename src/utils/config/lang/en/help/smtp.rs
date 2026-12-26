use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.smtp.title".into(), "SMTP COMMAND:".into());

    m.insert(
        "help.smtp.usage".into(),
        "smtp ## SMTP email client (--id, -i, -u, -pwd, -s, -b, -f, --to)".into(),
    );

    m.insert(
        "help.smtp.example1".into(),
        "smtp --id 1 ## Open SMTP client profile 1".into(),
    );
    m.insert("help.smtp.usage_init".into(), "smtp -i ## Create a profile interactively".into());
    m.insert("help.smtp.usage_profile".into(), "smtp -i <server> -p <port> -u <user> -pwd <password> ## Create a profile directly".into());
    m.insert("help.smtp.usage_ls".into(), "smtp --id-ls ## List saved profiles".into());
    m.insert("help.smtp.usage_send".into(), "smtp --id <id> --to <email> -s <subject> -b <body> ## Send mail".into());
    m.insert("help.smtp.usage_attach".into(), "smtp --id <id> --to <email> -f report.pdf,images/ ## Send with attachments".into());
    m.insert("help.smtp.usage_info".into(), "smtp --id-info <id> [--deadlock] ## Show profile details or reveal password".into());
    m.insert("help.smtp.usage_rm".into(), "smtp --id-rm <id> ## Delete a profile".into());
    m.insert("help.smtp.usage_template".into(), "smtp init [file] ## Create an SMTP config template".into());
    m.insert("help.smtp.note".into(), "smtp --help prints the full flag reference; --deadlock can reveal or use the stored password.".into());
    m.insert("help.smtp.example2".into(), "smtp -i ## Create a profile interactively".into());
    m.insert("help.smtp.example3".into(), "smtp --id-ls ## List profiles".into());
    m.insert("help.smtp.example4".into(), "smtp --id 1 --to someone@example.com -s \"Hello\" -b \"Body text\" ## Send a message".into());
    m.insert("help.smtp.example5".into(), "smtp --id 1 --to a@b.c -f report.pdf -s \"Report\" -b \"See attached\" ## Send with an attachment".into());
    m.insert("help.smtp.example6".into(), "smtp --id-info 1 ## Show profile details".into());
    m.insert("help.smtp.example7".into(), "smtp --id-rm 1 ## Delete profile 1".into());
}

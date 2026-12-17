use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.category.title".into(), "命令分类".into());
    m.insert(
        "help.category.footer".into(),
        "输入 'help <命令>' 查看详情，输入 'help --all' 查看完整参考。".into(),
    );
    m.insert("help.category.network".into(), "网络与网页：".into());
    m.insert("help.category.navigation".into(), "导航与路径：".into());
    m.insert("help.category.files".into(), "文件与目录：".into());
    m.insert("help.category.search".into(), "搜索与查询：".into());
    m.insert("help.category.text".into(), "文本与数据：".into());
    m.insert("help.category.project".into(), "项目与开发工具：".into());
    m.insert("help.category.system".into(), "系统与配置：".into());
    m.insert("help.category.security".into(), "安全与密码库：".into());
    m.insert("help.category.shell".into(), "Shell 与帮助：".into());
}

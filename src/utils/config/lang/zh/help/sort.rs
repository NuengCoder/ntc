use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.sort.title".into(), "SORT 命令：".into());

    m.insert(
        "help.sort.usage".into(),
        "sort [-r] [-n] [-u] [-f] [file] ## 排序行（倒序/数值/去重/忽略大小写）".into(),
    );

    m.insert(
        "help.sort.example1".into(),
        "gs error | sort -u | head 10 ## 排序去重后的匹配，取前 10 行".into(),
    );
    m.insert("help.sort.note".into(), "读取显式文件或管道/重定向输入。".into());
    m.insert("help.sort.example2".into(), "sort names.txt ## 按字母顺序对行进行排序".into());
    m.insert("help.sort.example3".into(), "sort -r names.txt ## 逆序排序".into());
    m.insert("help.sort.example4".into(), "sort -n numbers.txt ## 数字排序".into());
    m.insert("help.sort.example5".into(), "sort -u names.txt ## 删除重复行".into());
    m.insert("help.sort.example6".into(), "sort -f names.txt ## 忽略字母大小写".into());
}

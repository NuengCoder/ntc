use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cvcode.title".into(), "CVCODE 命令：".into());

    m.insert(
        "help.cvcode.usage".into(),
        "cvcode <来源> <数据> to <目标> ## 在格式之间转换".into(),
    );

    m.insert(
        "help.cvcode.example1".into(),
        "cvcode b64 \"aGVsbG8=\" to hex ## 在格式间转换".into(),
    );

    m.insert(
        "help.cvcode.example2".into(),
        "cvcode b64 \"aGVsbG8=\" to plaintext ## 解码为可读文本".into(),
    );
    m.insert("help.cvcode.note".into(), "格式：b64、十六进制、url、b2、b10、utf8、utf16、纯文本。 -o 将结果写入文件。".into());
    m.insert("help.cvcode.example3".into(), "cvcode plaintext \"hello\" to b64 ## 文本转 Base64".into());
    m.insert("help.cvcode.example4".into(), "cvcode hex \"68656c6c6f\" to b64 ## 十六进制转 Base64".into());
    m.insert("help.cvcode.example5".into(), "cvcode url \"hello+world\" to b2 ## URL形式转二进制".into());
    m.insert("help.cvcode.example6".into(), "cvcode b2 \"00101100\" to b10 ## 二进制转十进制".into());
    m.insert("help.cvcode.example7".into(), "cvcode utf16 \"\\u0068\\u0069\" to utf8 ## Unicode 转义为 UTF-8".into());
}

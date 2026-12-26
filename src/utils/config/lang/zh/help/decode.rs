use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.decode.title".into(), "DECODE 命令：".into());

    m.insert(
        "help.decode.b2".into(),
        "decode b2 <目标> [-o <文件>] ## 二进制解码".into(),
    );

    m.insert(
        "help.decode.b10".into(),
        "decode b10 <目标> [-o <文件>] ## 十进制解码".into(),
    );

    m.insert(
        "help.decode.b64".into(),
        "decode b64 <目标> [-o <文件>] ## Base64解码".into(),
    );

    m.insert(
        "help.decode.hex".into(),
        "decode hex <目标> [-o <文件>] ## 十六进制解码".into(),
    );

    m.insert(
        "help.decode.url".into(),
        "decode url <目标> [-o <文件>] ## URL百分比解码".into(),
    );

    m.insert(
        "help.decode.example1".into(),
        "decode b64 aGVsbG8= ## Base64 解码".into(),
    );

    m.insert(
        "help.decode.utf8".into(),
        "decode utf8 <target> [-o <file>] ## 转义字节转 UTF-8".into(),
    );

    m.insert(
        "help.decode.utf16".into(),
        "decode utf16 <target> [-o <file>] ## \\uNNNN 转义转文本".into(),
    );

    m.insert(
        "help.decode.ascii".into(),
        "decode ascii <target> [-o <file>] ## 转义文本转 ASCII 字节".into(),
    );
    m.insert("help.decode.note".into(), "命名现有文件的目标被读取为文件；否则它是原始文本。 -o写入输出； '-' 或没有目标读取管道。".into());
    m.insert("help.decode.example2".into(), "echo aGVsbG8= | decode b64 ## 从管道中解码 Base64".into());
    m.insert("help.decode.example3".into(), "decode hex 68656c6c6f ## 将十六进制解码为文本".into());
    m.insert("help.decode.example4".into(), "decode url \"hello%20world\" ## URL 百分比解码".into());
    m.insert("help.decode.example5".into(), "decode b2 01001000 ## 二进制位到字节".into());
    m.insert("help.decode.example6".into(), "decode b10 \"65 66\" ## 十进制字节转文本".into());
    m.insert("help.decode.example7".into(), "decode utf8 \"\\xc3\\xa9\" ## 将 UTF-8 字节转义为字符".into());
    m.insert("help.decode.example8".into(), "decode utf16 \"\\u00e9\" ## Unicode 转义为文本".into());
    m.insert("help.decode.example9".into(), "decode ascii \"\\x41\\x42\" ## 将文本转义为 ASCII 字节".into());
    m.insert("help.decode.example10".into(), "decode b64 aGVsbG8= -o hello.txt ## 将解码后的字节保存到文件中".into());
}

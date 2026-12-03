use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.nms.example3".into(),
        "nms scan -d 2 -s ## List media with sizes".into(),
    );

    m.insert(
        "help.nms.example4".into(),
        "nms scan -l 1mn ## List media longer than 1 minute".into(),
    );

    m.insert(
        "help.nms.long".into(),
        "nms scan -l <dur> ## Only list media longer than <dur> (e.g. 25s, 1mn, 1h)".into(),
    );

    m.insert(
        "help.nms.scan".into(),
        "nms scan [-d <n>] [-s] [-l <dur>] [--care] ## List audio + video files (dur: 25s, 1mn, 1h)"
            .into(),
    );

    m.insert("help.nms.title".into(), "NMS COMMANDS (NTC Music):".into());
}

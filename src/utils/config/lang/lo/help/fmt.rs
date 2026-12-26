use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {

    m.insert(
        "help.fmt.json".into(),
        "fmt json <file> [to yaml|toml] ## ແປງ JSON ເປັນ YAML ຫຼື TOML".into(),
    );

    m.insert(
        "help.fmt.output".into(),
        "(ເພີ່ມ -o <file> ເພື່ອບັນທຶກຜົນລັບ)".into(),
    );

    m.insert(
        "help.fmt.title".into(),
        "ຕົວແປງຮູບແບບ (FORMAT CONVERTER):".into(),
    );

    m.insert(
        "help.fmt.toml".into(),
        "fmt toml <file> [to json|yaml] ## ແປງ TOML ເປັນ JSON ຫຼື YAML".into(),
    );

    m.insert(
        "help.fmt.yaml".into(),
        "fmt yaml <file> [to json|toml] ## ແປງ YAML ເປັນ JSON ຫຼື TOML".into(),
    );
}

// An index's rows read and written, and what a file that is no index says.

use serde_json::{json, Map};

use super::{append, field, index_text, is, load_map, map_of, truthy, write};
use crate::scratch::put;

#[test]
fn a_value_is_true_as_python_holds_it() {
    for (v, t) in [
        (json!(null), false),
        (json!(false), false),
        (json!(0), false),
        (json!(1.5), true),
        (json!(""), false),
        (json!([1]), true),
        (json!({}), false),
    ] {
        assert_eq!(truthy(Some(&v)), t, "{v}");
    }
    assert!(!truthy(None));
}

#[test]
fn a_file_is_read_as_an_object_or_refused_by_its_path() {
    let root = karo_gate_core::checks::scratch("claims-rows-files");
    assert!(load_map(&root.join("nope.json")).unwrap().is_empty());
    put(&root, "x.json", "[]");
    assert!(load_map(&root.join("x.json"))
        .unwrap_err()
        .contains("x.json: not an object"));
    put(&root, "y.json", "{");
    assert!(load_map(&root.join("y.json"))
        .unwrap_err()
        .contains("JSONDecodeError"));
    put(&root, "z.json", "{\"k\": \"v\"}");
    let row = json!(load_map(&root.join("z.json")).unwrap());
    assert!(is(&row, "k", "v") && !is(&row, "none", ""));
    assert_eq!((field(&row, "k"), field(&row, "none")), ("v", ""));
    assert_eq!(
        index_text(&map_of("{\"b\": 1, \"a\": 2}").unwrap()),
        "{\n \"a\": 2,\n \"b\": 1\n}\n"
    );
}

#[test]
fn a_record_s_directory_is_made_before_it_is_written() {
    let root = karo_gate_core::checks::scratch("claims-rows-made");
    let (one, two) = (root.join("a/one.txt"), root.join("b/two.txt"));
    write(&one, "x\n").unwrap();
    append(&two, "x\n").unwrap();
    append(&two, "y\n").unwrap();
    assert_eq!(std::fs::read_to_string(one).unwrap(), "x\n");
    assert_eq!(std::fs::read_to_string(two).unwrap(), "x\ny\n");
}

// A block's curly quotation marks are written as themselves, so that the house-style check sees a quotation; escaped, a British word
// inside one would be reported.
#[test]
fn the_store_keeps_a_block_s_quotation_marks() {
    let dir = karo_gate_core::checks::scratch("claims-store-quotes");
    let path = dir.join("docs/process/claims-blocks.json");
    let store: super::Store =
        Map::from_iter([("ab12".to_owned(), json!("the “Centre Works” compiler"))]);
    super::save_store(&path, &store).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text, "{\n\"ab12\": \"the “Centre Works” compiler\"\n}\n");
    assert_eq!(load_map(&path).unwrap(), store);
}

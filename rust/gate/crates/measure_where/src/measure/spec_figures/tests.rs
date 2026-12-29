// The one writer of the past measurements' figures, and where their files are found.

use karo_gate_core::checks::scratch;
use serde_json::{json, Value};

use super::{command, feature_file, record};

#[test]
fn the_figures_are_written_as_the_python_wrote_them() {
    let dir = scratch("spec-record");
    let path = dir.join("m.json");
    record(&path, vec![("b", json!({"z": 1, "a": 1.5}))]).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{\n \"b\": {\n  \"a\": 1.5,\n  \"z\": 1\n }\n}\n"
    );
    std::fs::write(&path, "{\"c\": \"\u{fc}\", \"b\": 0}").unwrap();
    record(&path, vec![("b", Value::from(2)), ("a", Value::Null)]).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{\n \"a\": null,\n \"b\": 2,\n \"c\": \"\\u00fc\"\n}\n"
    );
    for (text, why) in [("[1]", "TypeError"), ("{", "JSONDecodeError")] {
        std::fs::write(&path, text).unwrap();
        assert!(record(&path, Vec::new()).unwrap_err().starts_with(why));
    }
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(record(&path, Vec::new())
        .unwrap_err()
        .starts_with("OSError"));
    assert!(record(&dir.join("no/such.json"), Vec::new())
        .unwrap_err()
        .starts_with("OSError"));
    assert_eq!(
        command("238", "inventory-shares", " --record"),
        "scripts/gates/karo-gate.sh measure spec 238 inventory-shares --record"
    );
}

// A past feature's file is found in either layout of `specs/`, and at the plain path where its feature stands nowhere.
#[test]
fn a_past_features_file_is_found_in_either_layout() {
    let dir = scratch("spec-feature-file");
    let name = "238-x";
    assert_eq!(
        feature_file(&dir, name, "a.json"),
        dir.join("specs/open/features/238-x/a.json")
    );
    let moved = dir.join("specs/closed/features/238-x");
    std::fs::create_dir_all(&moved).unwrap();
    assert_eq!(feature_file(&dir, name, "a.json"), moved.join("a.json"));
    let flat = dir.join("specs/open/features/238-x");
    std::fs::create_dir_all(&flat).unwrap();
    assert_eq!(feature_file(&dir, name, "a.json"), flat.join("a.json"));
}

use super::*;
use serde_json::json;

fn entry(state: &str, why: &str) -> Map<String, Value> {
    let all = json!({"state": state, "why": why});
    all.as_object().cloned().unwrap_or_default()
}

const TOML: &str = "# the head\n\n[a]\nstate = \"1\"\nwhy = \"x\"\n\n# of b\n[b]\nstate = \"2\"\n";

// Catches a value set in a tree on an older base read as a default, and the old file read where the new one stands.
#[test]
fn the_old_file_is_read_only_where_it_stands_alone() {
    let t = l7r_os::tempdir::TempDir::new("settings-file");
    let root: &Path = &t;
    assert_eq!(SWITCHES.at(root), SWITCHES.toml);
    for file in [SWITCHES.before, SWITCHES.toml] {
        std::fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        std::fs::write(root.join(file), "").unwrap();
        assert_eq!(SWITCHES.at(root), file);
    }
}

// Catches a commit's old file, by either name of its folder, read as no settings, and a broken new one passed over for the old.
#[test]
fn a_commit_is_read_by_whichever_name_it_holds() {
    let old = r#"{"a": {"state": "1"}}"#;
    for (held, text, found) in [
        (".settings/switches.toml", "[a]\nstate = \"1\"\n", true),
        (".settings/switches.json", old, true),
        ("docs/settings/switches.json", old, true),
        (".settings/switches.toml", "[a", false),
        ("docs/settings/switches.json", "[]", false),
        ("other", old, false),
    ] {
        let all = SWITCHES.committed(|p| (p == held).then(|| text.to_owned()));
        assert_eq!(all.is_some_and(|a| a["a"]["state"] == "1"), found, "{held}");
        assert!(held == "other" || SWITCHES.names().iter().any(|n| n == held));
    }
}

// Catches a broken file read as every default, and an empty TOML file, which is every default, read as broken.
#[test]
fn a_text_is_read_in_its_files_form() {
    assert!(entries("a.toml", "").unwrap().is_empty());
    assert!(entries("a.toml", "# words\n").unwrap().is_empty());
    for (file, text) in [("a.toml", "{}"), ("a.json", ""), ("a.json", "[]")] {
        assert!(entries(file, text).is_err(), "{file} {text}");
    }
}

// Catches a set that drops another entry, a comment or the blank line between two tables.
#[test]
fn an_entry_is_set_and_the_rest_of_the_file_stands() {
    let set = |name: &str, e: Option<&Map<String, Value>>| with("a.toml", TOML, name, e).unwrap();
    let new = entry("3", "y");
    assert_eq!(
        set("a", Some(&new)),
        TOML.replace("\"1\"", "\"3\"").replace("\"x\"", "\"y\"")
    );
    assert_eq!(
        set("c", Some(&new)),
        format!("{TOML}\n[c]\nstate = \"3\"\nwhy = \"y\"\n")
    );
    assert_eq!(set("a", None), "# the head\n\n# of b\n[b]\nstate = \"2\"\n");
    assert_eq!(set("b", None), TOML.replace("[b]\nstate = \"2\"\n", ""));
    assert_eq!(set("c", None), TOML);
    let first = with("a.toml", "", "a", Some(&entry("1", ""))).unwrap();
    assert_eq!(first, "[a]\nstate = \"1\"\nwhy = \"\"\n");
    assert_eq!(with("a.toml", "# w", "a", None).unwrap(), "# w\n");
    assert!(with("a.toml", "[a", "a", None).is_err());
}

// Catches a reason whose quotes, line ends or control characters would break the file for every reader.
#[test]
fn a_reason_of_any_words_reads_back() {
    let why = "he said \"on\" \\ 'yes'\n[b]\n# \u{7f}\u{1} \u{e9}";
    let text = with("a.toml", TOML, "a", Some(&entry("1", why))).unwrap();
    let all = entries("a.toml", &text).unwrap();
    assert_eq!(
        (&all["a"]["why"], &all["b"]["state"]),
        (&json!(why), &json!("2"))
    );
}

// Catches a set in a tree on an older base that loses the others of its JSON file.
#[test]
fn an_old_file_keeps_its_form() {
    let old = r#"{"a": {"state": "1"}, "b": {"state": "2"}}"#;
    let set = with("a.json", old, "a", Some(&entry("3", "y"))).unwrap();
    assert!(set.starts_with("{\n") && set.ends_with("}\n"));
    let all = entries("a.json", &set).unwrap();
    assert_eq!(
        (&all["a"]["state"], &all["b"]["state"]),
        (&json!("3"), &json!("2"))
    );
    let left = with("a.json", &set, "a", None).unwrap();
    assert_eq!(left, "{\n  \"b\": {\n    \"state\": \"2\"\n  }\n}\n");
}

// Catches a file of one entry that keeps an old line, or loses the words it opens with.
#[test]
fn a_file_of_one_entry_is_written_under_its_comments() {
    let new = entry("off", "y");
    let text = alone("a.toml", "# w\nstate = \"on\"\nutc = \"z\"\n", Some(&new));
    assert_eq!(text, "# w\nstate = \"off\"\nwhy = \"y\"\n");
    assert_eq!(alone("a.toml", &text, None), "# w\n");
    let old = alone("a.json", "", Some(&new));
    assert_eq!(old, "{\n  \"state\": \"off\",\n  \"why\": \"y\"\n}\n");
}

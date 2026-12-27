use super::*;
use serde_json::json;

fn entry(state: &str, why: &str) -> Map<String, Value> {
    let all = json!({"state": state, "why": why});
    all.as_object().cloned().unwrap_or_default()
}

const TOML: &str = "# the head\n\n[a]\nstate = \"1\"\nwhy = \"x\"\n\n# of b\n[b]\nstate = \"2\"\n";

// Catches a commit that holds no such file, or a broken one, read as settings.
#[test]
fn a_commit_s_file_is_read_and_none_or_a_broken_one_is_not() {
    let of = |text: Option<&str>| {
        committed(SWITCHES, |p| {
            text.filter(|_| p == SWITCHES).map(str::to_owned)
        })
    };
    assert_eq!(of(Some(TOML)).unwrap()["a"]["state"], "1");
    assert_eq!((of(None), of(Some("[a"))), (None, None));
}

// Catches a broken file read as every default, and an empty TOML file, which is every default, read as broken.
#[test]
fn an_empty_text_has_no_entry_and_a_broken_one_is_refused() {
    assert!(entries("").unwrap().is_empty());
    assert!(entries("# words\n").unwrap().is_empty());
    for text in ["{}", "[]", "[a"] {
        assert!(entries(text).is_err(), "{text}");
    }
}

// Catches a set that drops another entry, a comment or the blank line between two tables.
#[test]
fn an_entry_is_set_and_the_rest_of_the_file_stands() {
    let set = |name: &str, e: Option<&Map<String, Value>>| with(TOML, name, e).unwrap();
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
    let first = with("", "a", Some(&entry("1", ""))).unwrap();
    assert_eq!(first, "[a]\nstate = \"1\"\nwhy = \"\"\n");
    assert_eq!(with("# w", "a", None).unwrap(), "# w\n");
    assert!(with("[a", "a", None).is_err());
}

// Catches a reason whose quotes, line ends or control characters would break the file for every reader.
#[test]
fn a_reason_of_any_words_reads_back() {
    let why = "he said \"on\" \\ 'yes'\n[b]\n# \u{7f}\u{1} \u{e9}";
    let text = with(TOML, "a", Some(&entry("1", why))).unwrap();
    let all = entries(&text).unwrap();
    assert_eq!(
        (&all["a"]["why"], &all["b"]["state"]),
        (&json!(why), &json!("2"))
    );
}

// Catches the blank line set before the last table left at the file's end by each set and put back.
#[test]
fn a_setting_set_and_put_back_leaves_the_file_as_it_was() {
    let new = entry("3", "y");
    for was in [TOML, "# the head\n", "[a]\nstate = \"1\"\n", ""] {
        let set = with(was, "c", Some(&new)).unwrap();
        assert_ne!(set, was);
        assert_eq!(with(&set, "c", None).unwrap(), was);
    }
}

// Catches a file of one entry that keeps an old line, or loses the words it opens with.
#[test]
fn a_file_of_one_entry_is_written_under_its_comments() {
    let new = entry("off", "y");
    let text = alone("# w\nstate = \"on\"\nutc = \"z\"\n", Some(&new));
    assert_eq!(text, "# w\nstate = \"off\"\nwhy = \"y\"\n");
    assert_eq!(alone(&text, None), "# w\n");
}

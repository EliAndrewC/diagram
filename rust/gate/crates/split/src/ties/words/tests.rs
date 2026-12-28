use super::Words;

const LIST: &str = r#"{
  "cakes": ["icing", "cake tin", "sponge"],
  "not": ["sponge bath"],
  "not files": ["one.sh", "bin/run"],
  "root": ["/bakery"]
}"#;

fn found(line: &str) -> Vec<String> {
    let words = Words::of(LIST).unwrap();
    let found = words.found(line, &[]);
    found.into_iter().map(|f| f.name.to_owned()).collect()
}

// Would catch a name in code read as one word, a plural passed over, a word found inside another, a phrase put together over a mark of
// the program, one that means something else counted, and a word told twice for one line.
#[test]
fn a_word_counts_where_it_stands_whole_in_a_text_or_a_name() {
    let none: &[&str] = &[];
    let table = [
        ("the Icing is white", &["icing"][..]),
        ("let x = IcingBowl::new(two_sponges);", &["icing", "sponge"]),
        ("fn cakeTins() {} CAKE_TIN cake-tin", &["cake tin"]),
        ("deicing, spicing and icings", &["icing"]),
        ("cake.tin(x), cake, tin and cake", none),
        ("a sponge bath, then a sponge", &["sponge"]),
        ("a sponge bath", none),
        ("pié icing", &["icing"]),
        ("", none),
    ];
    for (line, wanted) in table {
        assert_eq!(found(line), wanted, "{line}");
    }
}

#[test]
fn a_word_in_a_span_counted_already_is_passed_over() {
    let words = Words::of(LIST).unwrap();
    let line = "icing/a.rs icing";
    let found = words.found(line, &[(0, 10)]);
    assert_eq!((found.len(), found[0].at, found[0].own), (1, 11, false));
}

// Would catch a name that only ends in the same letters taken for the one listed.
#[test]
fn a_file_a_test_makes_up_is_told_by_the_end_of_its_path() {
    let words = Words::of(LIST).unwrap();
    for (name, before) in [
        ("one.sh", Some("")),
        ("/one.sh", Some("")),
        ("a/one.sh", Some("a")),
        ("bin/run/", Some("")),
        ("a/b/bin/run", Some("a/b")),
        ("bone.sh", None),
        ("run", None),
    ] {
        assert_eq!(words.before_not_file(name), before, "{name}");
    }
}

#[test]
fn a_path_from_the_repositorys_own_folder_is_told() {
    let words = Words::of(LIST).unwrap();
    for (name, is) in [
        ("/bakery", true),
        ("/bakery/tools/a.rs", true),
        ("/bakeryman", false),
        ("bakery/tools", false),
    ] {
        assert_eq!(words.from_root(name), is, "{name}");
    }
}

#[test]
fn a_list_of_the_wrong_form_is_refused_with_what_is_wrong() {
    let table = [
        ("no list", "expected"),
        ("[]", "each heading holds a list of words"),
        (r#"{"a": "icing"}"#, "each heading holds a list of words"),
        (r#"{"a": [1]}"#, "each heading holds a list of words"),
        (
            r#"{"a": ["icing", "Tin"]}"#,
            "`Tin` is not in small letters",
        ),
        (
            r#"{"a": ["cake  tin"]}"#,
            "`cake  tin` is not in small letters",
        ),
        (
            r#"{"a": ["icing"], "b": ["icing"]}"#,
            "`icing` is listed twice",
        ),
    ];
    for (text, why) in table {
        let said = Words::of(text).unwrap_err();
        assert!(said.starts_with(".settings/split/words.json: "), "{said}");
        assert!(said.contains(why), "{said}");
    }
}

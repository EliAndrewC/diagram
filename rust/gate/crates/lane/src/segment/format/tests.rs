// 499 T44: the line's format string - its fields filled, a conditional part shown only where its own fields have values, a format
// that does not read refused with why, and the tracked file reading.

use super::{format_line, parse, read, render, Fields, Node, DEFAULT, FILE};

fn said(format: &str, f: &Fields) -> String {
    render(&parse(format).unwrap(), f)
}

#[test]
fn a_part_shows_only_where_its_own_fields_have_values() {
    let mut f = Fields::default();
    f.set("builders", &6);
    f.count("doc", 0);
    f.count("queued", 17);
    f.maybe("main_waits", None);
    let format = "{builders}[ + {doc}doc] / x[, {queued} queued][ ({main_waits})]";
    assert_eq!(said(format, &f), "6 / x, 17 queued");
    f.count("doc", 2);
    assert_eq!(said(format, &f), "6 + 2doc / x, 17 queued");
    // a field outside any part with no value says nothing; an inner part decides for itself
    assert_eq!(said("a{cr}b", &f), "ab");
    let nested = "[{builders} up[ + {lr}LR]]";
    assert_eq!(said(nested, &f), "6 up");
    f.set("lr", &1);
    assert_eq!(said(nested, &f), "6 up + 1LR");
    // a tested field shows its part and prints nothing
    let flag = "[{?main_waits}waits]";
    assert_eq!(said(flag, &f), "");
    f.set("main_waits", &super::YES);
    assert_eq!(said(flag, &f), "waits");
    // an empty value hides its part as no value does
    f.set("cr", &"");
    assert_eq!(said("[<{cr}>]", &f), "");
}

#[test]
fn alternatives_show_the_first_whose_fields_have_values_else_the_last() {
    let mut f = Fields::default();
    let format = "[{validating} validating|{?validation_off}off|[{validation_queued} queued|empty][ ({validation_stuck})]]";
    assert_eq!(said(format, &f), "empty");
    f.set("validation_stuck", &"stuck");
    assert_eq!(said(format, &f), "empty (stuck)");
    f.count("validation_queued", 2);
    assert_eq!(said(format, &f), "2 queued (stuck)");
    f.set("validation_off", &super::YES);
    assert_eq!(said(format, &f), "off");
    f.set("validating", &3);
    assert_eq!(said(format, &f), "3 validating");
    // the last shown where none has its values, its own fields empty; a `|` outside any part is text
    assert_eq!(said("[{doc}d|{cr}c] | x", &Fields::default()), "c | x");
}

#[test]
fn a_format_that_does_not_read_says_why() {
    let why = |s: &str| parse(s).unwrap_err();
    let unknown = why("{nope}");
    assert!(unknown.contains("no field `{nope}`"));
    assert!(why("x {builders").contains("never closed"));
    assert!(why("{bui{lders}").contains("never closed"));
    assert!(why("x }").contains("`}` with no `{`"));
    assert!(why("[{builders}").contains("`[` with no `]`"));
    assert!(why("x]").contains("`]` with no `[`"));
    assert!(why("[ · ]").contains("no field of its own"));
    assert!(why("[a|{max}]").contains("no field of its own"));
    assert!(why("[{max}|b|c]").contains("no field of its own"));
    assert_eq!(
        parse("a{max}{?doc}").unwrap(),
        [
            Node::Text("a".to_owned()),
            Node::Field("max".to_owned()),
            Node::Test("doc".to_owned())
        ]
    );
    assert!(why("{?nope}").contains("no field `{?nope}`"));
}

#[test]
fn the_file_s_one_line_is_read_and_a_bad_one_falls_back_saying_so() {
    let dir = l7r_gate_core::ci::fixtures::repo("lane-segment-format");
    let home = dir.path();
    let mut f = Fields::default();
    f.set("max", &6);
    // no file: the built-in format, unsaid
    let (nodes, note) = read(home);
    assert_eq!((nodes, note), (parse(DEFAULT).unwrap(), None));
    std::fs::create_dir_all(home.join("docs/settings")).unwrap();
    let put = |text: &str| std::fs::write(home.join(FILE), text).unwrap();
    put("# a comment\n\n{max} slots\n");
    let (nodes, note) = read(home);
    assert_eq!((render(&nodes, &f), note), ("6 slots".to_owned(), None));
    for (text, why) in [
        ("{max\n", "never closed"),
        ("# only a comment\n", "no format line"),
        ("{max}\n{max}\n", "two format lines"),
    ] {
        put(text);
        let (nodes, note) = read(home);
        assert_eq!(nodes, parse(DEFAULT).unwrap());
        let note = note.unwrap();
        assert!(note.contains(why) && note.contains("the built-in format used"));
    }
}

// The tracked file reads, so the line the GM sees is its format and not the fallback - every field one this build names, so a
// misspelt field, which `read` would show as empty (501 T02), is red here.
#[test]
fn the_tracked_format_reads() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let (_, note) = read(&root);
    assert_eq!(note, None);
    let text = std::fs::read_to_string(root.join(FILE)).unwrap();
    assert_eq!(format_line(&text).and_then(parse).err(), None);
}

// 501 T02: a format naming a field newer than the build (499 T81's `{fix}` at `staging`, the kept build without it, 2026-12-21)
// keeps its own words and order, the new field's parts hidden, with no note - where it had been set aside for the built-in format
// and the note listing every field. A fault of form still falls back.
#[test]
fn a_field_newer_than_the_build_reads_as_one_with_no_value() {
    let dir = l7r_gate_core::ci::fixtures::repo("lane-segment-format-newer");
    let home = dir.path();
    std::fs::create_dir_all(home.join("docs/settings")).unwrap();
    let put = |text: &str| std::fs::write(home.join(FILE), text).unwrap();
    let mut f = Fields::default();
    f.set("builders", &2);
    f.set("max", &6);
    put("{builders}[ + {newer}fix] / {max} builders[{?flag_newer} held]{newer}\n");
    let (nodes, note) = read(home);
    assert_eq!(
        (render(&nodes, &f), note),
        ("2 / 6 builders".to_owned(), None)
    );
    put("{builders}[ + {newer}fix\n");
    let (nodes, note) = read(home);
    assert_eq!(nodes, parse(DEFAULT).unwrap());
    assert!(note.is_some_and(|n| n.contains("a `[` with no `]`")));
    assert!(parse("{newer}").is_err());
}

// A message of words alone goes into a comment above its assert, one that formats a value shares its line with a bound condition, and
// what neither can mend stays and is named.

use super::super::fakes::{commit, give, held, rustfmt, says, world_of};
use super::super::{dispatch, two_crates, world_with};
use crate::rustc::assertline::{mend::mended, scan};

// `text` mended, and how many messages were moved and conditions bound.
fn mend(text: &str) -> Option<(String, [usize; 2])> {
    mended(text, &scan(text))
}

// An assert whose message is the literal `says`, as the format leaves it.
fn split(says: &str) -> String {
    format!("    assert!(\n        ok,\n        {says}\n    );\n")
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

// Catches a mend that loses the words, breaks the code around the assert, or touches the value-formatting assert_eq! between two others.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn words_alone_go_above_each_assert_and_a_value_stays() {
    let text = "fn t() {\n    assert_eq!(\n        a,\n        b,\n        \"the \\\"first\\\" one\",\n    );\n    assert_eq!(\n        ok,\n        b,\n        \"{a}\"\n    );\n    match x {\n        _ => assert!(\n            ok,\n            \"the arm\"\n        ),\n    }\n}\n";
    let want = "fn t() {\n    // fails with: the \"first\" one\n    assert_eq!(\n        a,\n        b,\n    );\n    assert_eq!(\n        ok,\n        b,\n        \"{a}\"\n    );\n    match x {\n        // fails with: the arm\n        _ => assert!(\n            ok\n        ),\n    }\n}\n";
    assert_eq!(mend(text), Some((want.to_owned(), [2, 0])));
}

// Catches a literal read wrongly: its escapes, its doubled braces, a raw string, a message of no words, one too long for a line.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn a_literal_is_read_as_a_failing_run_would_print_it() {
    let bare = "    assert!(\n        ok\n    );\n";
    for (says, comment) in [
        (r#""a\n\tb \\ \'c\'""#, "    // fails with: a b \\ 'c'\n"),
        ("\"one \\\n         two\"", "    // fails with: one two\n"),
        (r#""a {{b}}""#, "    // fails with: a {b}\n"),
        (r##"r#"a "b" \n"#"##, "    // fails with: a \"b\" \\n\n"),
        (r#""\u{4_1}\x42 \x1b\0c""#, "    // fails with: AB c\n"),
        ("\"\"", ""),
    ] {
        let want = format!("{comment}{bare}");
        assert_eq!(mend(&split(says)), Some((want, [1, 0])), "{says}");
    }
    let long = "word ".repeat(30);
    let (text, _) = mend(&split(&format!("\"{long}\""))).unwrap();
    let above: Vec<&str> = text.lines().take_while(|l| l.contains("//")).collect();
    assert_eq!(above.len(), 2);
    assert!(above.iter().all(|l| l.len() <= 100), "{above:?}");
    assert_eq!(text.matches("word").count(), 30);
}

// Catches a mend that would lose a value or a comment, or write into a string.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn what_a_comment_could_not_hold_is_left() {
    for says in [
        r#""{x}""#,
        r#""{{{x}}}""#,
        r#"r"{x}""#,
        r#""\x7bx}""#,
        r#""\q""#,
        r#"concat!("a", "b")"#,
        "r_name",
        "\"a\", x.len()",
        "// why\n        \"a\"",
        "\"a\" // why",
    ] {
        assert_eq!(mend(&split(says)), None, "{says}");
    }
    let in_string = "let s = \"a\nb\", assert!(\n    ok,\n    \"a\"\n);\n";
    assert_eq!(mend(in_string), None);
}

// Catches a binding that changes what is asserted or said, takes a name its function uses (in a message's braces too, or by another
// binding of the same run), or numbers a name for a word of another function.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn a_condition_is_bound_so_that_a_value_shares_its_line() {
    let text = "fn t() {\n    // why\n    assert!(\n        a.iter()\n            .all(|x| x > 1),\n        \"{a:?}\"\n    );\n    assert!(\n        !b,\n        \"{} {}\",\n        b.len(),\n        c,\n    );\n}\nfn u(n: usize) {\n    let held = n;\n    if n > 1 {\n        assert!(\n            ok,\n            \"{held_2}\"\n        );\n    }\n}\n";
    let want = "fn t() {\n    // why\n    let held = \n        a.iter()\n            .all(|x| x > 1);\n    assert!(held, \"{a:?}\");\n    let held_2 = \n        !b;\n    assert!(held_2, \"{} {}\", b.len(), c);\n}\nfn u(n: usize) {\n    let held = n;\n    if n > 1 {\n        let held_3 = \n            ok;\n        assert!(held_3, \"{held_2}\");\n    }\n}\n";
    assert_eq!(mend(text), Some((want.to_owned(), [0, 3])));
    assert!(scan(want).is_empty());
    // an assert inside the condition of another is mended with it
    let nested =
        "{ assert!(\n a.all(|x| {\n assert!(\n x,\n \"{x}\"\n );\n true\n }),\n \"{a}\"\n); }";
    let both = "{ let held = \n a.all(|x| {\n let held_2 = \n x;\n assert!(held_2, \"{x}\");\n true\n });\nassert!(held, \"{a}\"); }";
    assert_eq!(mend(nested), Some((both.to_owned(), [0, 2])));
}

// Catches a `let` written where no statement can stand, a comment lost, a condition cut at a comma of its types, and a rewrite that
// leaves the message on a line of its own all the same.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn a_condition_that_cannot_be_bound_is_left() {
    let room = "m".repeat(49);
    for (ahead, args, bound) in [
        ("{", format!("ok,\n\"{room}{{x}}\""), true),
        ("{", format!("ok,\n\"{room}m{{x}}\""), false),
        ("{", "ok,\nr#\"{x}\"#".to_owned(), true),
        ("x => ", "ok,\n\"{x}\"".to_owned(), false),
        ("#[cfg(unix)]", "ok,\n\"{x}\"".to_owned(), false),
        ("{", "f::<A, B>(x),\n\"{x}\"".to_owned(), false),
        ("{", "ok,\nconcat!(\"{x}\", \"b\")".to_owned(), false),
        ("{", "ok, // why\n\"{x}\"".to_owned(), false),
        ("{", "// why\nok,\n\"{x}\"".to_owned(), false),
        ("{", "ok,\n\"{x}\" // why\n".to_owned(), false),
        ("{", "ok,\n\"{x} \\\n b\"".to_owned(), false),
    ] {
        let text = format!("{ahead} assert!(\n{args}\n); }}");
        assert_eq!(mend(&text).is_some(), bound, "{text}");
    }
    // the same message, too far to the right for one line
    let far = " ".repeat(40);
    let text = format!("{{\n{far}assert!(\nok,\n\"{room}{{x}}\"\n);\n}}");
    assert_eq!(mend(&text), None);
}

const TREE: &str = "fn t() {\nassert!(\nok,\n\"the words\"\n);\n}\n";
const MENDED: &str = "fn t() {\n// fails with: the words\nassert!(\nok\n);\n}\n";
const SAID: &str = "rust-checks: rust/a/src/lib.rs: 1 assert message(s) of words alone moved into a `// fails with:` comment above the assert\n";

// Catches a builder's checks still ending red on a message they could have moved, or moving it unsaid.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn a_changed_run_moves_the_words_says_so_and_is_green() {
    let (root, ..) = two_crates();
    held(&root);
    commit(&root, "base");
    let lib = root.join("rust/a/src/lib.rs");
    std::fs::write(&lib, TREE).unwrap();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let changed = words(&["format", "--changed", "--crate", "rust/a"]);
    let done = dispatch(&world, &changed);
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    assert!(done.stdout.starts_with(SAID), "{}", done.stdout);
    assert!(done.stdout.ends_with("rewrote rust/a/src/lib.rs\n"));
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), MENDED);
    // a message that formats a value: its condition is bound, and the run is as green
    std::fs::write(&lib, TREE.replace("the words", "{x}")).unwrap();
    let done = dispatch(&world, &changed);
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    let told = "rust-checks: rust/a/src/lib.rs: 1 assert condition(s) bound to a local (`let held = ...;`), so the message shares its line\n";
    assert!(done.stdout.starts_with(told), "{}", done.stdout);
    let bound = "fn t() {\nlet held = \nok;\nassert!(held, \"{x}\");\n}\n";
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), bound);
    // beside an assert_eq! that formats a value: the words are moved, and the run is red for the other alone
    let both = TREE.to_owned() + "fn u() {\nassert_eq!(\nok,\nb,\n\"{x}\"\n);\n}\n";
    std::fs::write(&lib, both).unwrap();
    let done = dispatch(&world, &changed);
    assert_eq!(done.code, 1);
    assert!(done.stderr.starts_with(SAID), "{}", done.stderr);
    assert_eq!(done.stderr.matches("! message ").count(), 1);
    let left = done
        .stderr
        .contains("lib.rs:11: assert_eq! message \"{x}\"");
    assert!(left, "{}", done.stderr);
}

// Catches `make format FILE=` naming what a builder's checks move, and a run cut short before its second format leaving a tree that the
// next run ends red on or moves again.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn a_file_format_moves_the_words_and_a_run_after_one_cut_short_is_green() {
    let (root, ..) = two_crates();
    held(&root);
    commit(&root, "base");
    let lib = root.join("rust/a/src/lib.rs");
    // this route judges only a message the pass itself put on its own line
    let one_line = "fn t() { assert!(ok, \"the words\"); }\n";
    std::fs::write(&lib, one_line).unwrap();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let one_file = words(&["format", "--file", "rust/a/src/lib.rs"]);
    give(&world.path_dir.join("rustfmt"), move |c| {
        says(0, if c.input == one_line { TREE } else { c.input })
    });
    let done = dispatch(&world, &one_file);
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    assert!(done.stdout.starts_with(SAID), "{}", done.stdout);
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), MENDED);
    // as a cut run leaves it: the words moved, the text not formatted since
    std::fs::write(&lib, MENDED.replace("fn t()", "fn  t()")).unwrap();
    rustfmt(&world);
    let changed = words(&["format", "--changed", "--crate", "rust/a"]);
    let done = dispatch(&world, &changed);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), MENDED);
}

// Catches `make format` over a crate naming what the one-file format moves, and a red of cargo's own passed over.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn a_crate_format_moves_the_words_and_formats_again() {
    let (root, ..) = two_crates();
    let lib = root.join("rust/a/src/lib.rs");
    std::fs::write(&lib, "fn t() { assert!(ok, \"the words\"); }\n").unwrap();
    let at = lib.clone();
    let world = world_of(&root, move |c| {
        let text = std::fs::read_to_string(&at).unwrap();
        if c.opens("fmt") && !text.contains("fails with") {
            std::fs::write(&at, TREE).unwrap();
        }
        says(0, "")
    });
    let one_crate = words(&["format", "--crate", "rust/a"]);
    let done = dispatch(&world, &one_crate);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), MENDED);
    let calls = std::fs::read_to_string(world.path_dir.join("calls")).unwrap();
    assert_eq!(calls.lines().filter(|l| l.starts_with("fmt")).count(), 2);
    give(&world.path_dir.join("cargo"), |_| {
        says(3, "cargo's own words")
    });
    assert_ne!(dispatch(&world, &one_crate).code, 0);
}

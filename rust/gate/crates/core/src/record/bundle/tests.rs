// Tests of the bundles' shared helpers, and the scratch record every bundle test builds on: the record of `testkit` and a check
// state.

use std::path::Path;

#[cfg(test)]
use serde_json::json;

#[cfg(test)]
use super::*;
use crate::record::testkit::{self, put, record};

// The testkit's record with what the modal bundles read besides: the style guide, the variant index, the knob registry and the
// choices table.
pub fn scratch(tag: &str) -> l7r_base::tempdir::TempDir {
    let root = record(tag);
    read_besides(&root);
    root
}

// The day a bundle made in a repository of [`held`] is told it is.
const TODAY: &str = "2026-12-24";

// [`scratch`], its repository held in memory and the day given ([`TODAY`]): no process is started for either.
pub fn held(tag: &str) -> l7r_base::tempdir::TempDir {
    crate::spawn::answering(Some(std::rc::Rc::new(|cmd, _| {
        let day = cmd.get_program() == "date" && cmd.get_args().eq(["+%F"]);
        day.then(|| std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: format!("{TODAY}\n").into_bytes(),
            stderr: Vec::new(),
        })
    })));
    let root = testkit::held(tag);
    read_besides(&root);
    root
}

fn read_besides(root: &Path) {
    put(root, "research/STYLE.md", "# Style\n");
    put(
        root,
        "docs/guidance/research/source-tags.md",
        "- `kind=primary` - **Primary**\n",
    );
    put(
        root,
        "research/assets/glossary-variants.txt",
        "wells\twell\n",
    );
    put(root, "l7r/diagram/knobs.json", "{\"knobs\": {\"winter_crop\": {\"forms\": [\"none\", \"wheat\"], \"default\": \"none\", \"typing_rule\": \"def rule():\\n    pass\\n\"}, \"empty\": {}}}\n");
    put(
        root,
        "l7r/diagram/interactive/assets/choices.json",
        "{\"choices\": []}\n",
    );
}

// Writes `value` as the check state of `root`, `checks-open.json` in its git directory.
pub fn state(root: &Path, value: &serde_json::Value) {
    std::fs::write(
        root.join(".git").join("checks-open.json"),
        value.to_string(),
    )
    .unwrap();
}

#[must_use]
pub fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn paths_are_spelled_as_pathlib_spells_them() {
    assert_eq!(py_path("./a//b/"), PathBuf::from("a/b"));
    assert_eq!(py_path("."), PathBuf::from("."));
    assert_eq!(relative(Path::new("/r/a/b"), Path::new("/r")), "a/b");
    assert_eq!(relative(Path::new("/x/a"), Path::new("/r")), "/x/a");
    let mut ps = vec![PathBuf::from("a/b/c"), PathBuf::from("a/b-c")];
    sort_paths(&mut ps);
    assert_eq!(ps[0], PathBuf::from("a/b/c"));
    assert!(resolve("no/such/dir").is_absolute());
    assert!(resolve("/").is_absolute());
    assert_eq!(resolve("/no/such"), PathBuf::from("/no/such"));
}

#[test]
fn names_slugs_and_numbers() {
    assert_eq!(slug("--Stra\u{df}e 12__X--"), "strasse-12-x");
    assert_eq!(dash_runs("A/b c", char::is_ascii_alphanumeric), "A-b-c");
    assert_eq!(thousands(12_000), "12,000");
    assert_eq!(thousands(999), "999");
    assert_eq!(thousands(1_234_567), "1,234,567");
    assert_eq!(rstrip("a \n\u{3000}"), "a");
    assert_eq!(head("\u{57a3}\u{6839}x", 2), "\u{57a3}\u{6839}");
    assert_eq!(head("ab", 5), "ab");
    assert_eq!(today().len(), 10);
}

#[test]
fn reprs_are_pythons() {
    assert_eq!(py_repr("it's"), "\"it's\"");
    assert_eq!(py_repr("a'b\"c"), "'a\\'b\"c'");
    assert_eq!(
        py_repr("\\\n\t\r\u{1}\u{a0}\u{3000}\u{e0001}x\u{57a3}"),
        "'\\\\\\n\\t\\r\\x01\\xa0\\u3000\\U000e0001x\u{57a3}'"
    );
    assert_eq!(py_str(&json!(null)), "None");
    assert_eq!(py_str(&json!(true)), "True");
    assert_eq!(py_str(&json!(false)), "False");
    assert_eq!(py_str(&json!(3)), "3");
    assert_eq!(py_str(&json!(2.5)), "2.5");
    assert_eq!(py_str(&json!("s")), "s");
    assert_eq!(py_str(&json!(["a", 1, null])), "['a', 1, None]");
    assert_eq!(py_str(&json!({"k": ["v"]})), "{'k': ['v']}");
}

#[test]
fn patterns_read_as_python_reads_them() {
    let p = pyre(r"a\sb[\s,]\S\Z");
    assert!(hit(&p, "a\u{1c}b\u{1d}x"));
    assert!(!hit(&p, "a b,  "));
    assert!(hit(&pyre(r"[]x]\d"), "]1"));
    assert!(hit(&pyre(r"[^]x]"), "y"));
    assert!(hit(&pyre(r"\\"), "\\"));
    assert_eq!(
        findall(&pyre(r"(a)|b"), "ab", 1),
        vec!["a".to_owned(), String::new()]
    );
    assert_eq!(split_on(&pyre(r",\s*"), "a, b,c"), vec!["a", "b", "c"]);
}

#[test]
fn files_are_written_and_copied_or_fail() {
    let root = crate::checks::scratch("bundle-files");
    write(&root.join("a/b.txt"), "x").unwrap();
    assert!(write(&root.join("a/b.txt/c"), "x").is_err());
    assert!(write(&root.join("a"), "x").is_err());
    assert_eq!(
        copy(&root.join("a/b.txt"), &root.join("o"), None).unwrap(),
        "b.txt"
    );
    assert_eq!(
        copy(&root.join("a/b.txt"), &root.join("o"), Some("s/k.html")).unwrap(),
        "s/k.html"
    );
    assert!(copy(&root.join("none"), &root.join("o"), None).is_err());
    assert!(copy(&root.join("a/b.txt"), &root.join("a/b.txt"), Some("x")).is_err());
    assert!(remove_tree(&root.join("never")).is_err());
    assert_eq!(usage("v", "c").code, 2);
}

#[test]
fn a_run_replies_as_the_python_exited() {
    let mut run = Run::new(Path::new("/nonexistent"));
    run.say("out");
    run.warn("err");
    let r = run.reply(Ok(3));
    assert_eq!(
        (r.stdout.as_str(), r.stderr.as_str(), r.code),
        ("out\n", "err\n", 3)
    );
    let r = Run::new(Path::new("/nonexistent")).reply(Err("boom".to_owned()));
    assert_eq!((r.stderr.as_str(), r.code), ("boom\n", 1));
    let r = Run::new(Path::new("/nonexistent")).reply(Err("boom\n".to_owned()));
    assert_eq!(r.stderr, "boom\n");
}

#[test]
fn every_unprintable_range_is_escaped() {
    for c in [
        '\u{fff9}',
        '\u{110bd}',
        '\u{110cd}',
        '\u{13430}',
        '\u{1bca0}',
        '\u{1d173}',
        '\u{e0001}',
        '\u{e0020}',
        '\u{f0000}',
        '\u{600}',
        '\u{61c}',
        '\u{6dd}',
        '\u{70f}',
        '\u{890}',
        '\u{8e2}',
        '\u{1680}',
        '\u{180e}',
        '\u{2028}',
        '\u{205f}',
        '\u{2066}',
        '\u{e000}',
        '\u{feff}',
        '\u{ad}',
    ] {
        assert!(py_repr(&c.to_string()).starts_with("'\\"));
    }
    // the repr is the guards' own; it is tested here too, as this crate's callers read it
    assert_eq!(py_repr(" \u{57a3}"), "' \u{57a3}'");
    assert!(hit(&pyre("a\\"), "a\\"));
}

#[test]
fn a_path_with_no_parent() {
    assert!(write(Path::new(""), "x").is_err());
    assert!(copy(Path::new("/no/such"), Path::new(""), Some("")).is_err());
}

// `f`'s answer, or a failure once it runs past 20 s, so that a search that has turned quadratic, or a scan that repeats an error
// for ever, fails its test and does not hang it.
#[cfg(test)]
fn within<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel();
    let _run = std::thread::spawn(move || tx.send(f()));
    rx.recv_timeout(std::time::Duration::from_secs(20))
        .expect("the search ran past its bound")
}

// A search past a million steps, about one a character: at `fancy_regex`'s default limit it errs there, and built with no limit, as `pyre`
// builds it, it reads to the end. One long word, so that no step tries more than the word boundary.
#[test]
fn a_scan_past_a_million_steps_reads_to_the_end() {
    let text = format!("{} x7 end", "a".repeat(1_000_000));
    let got = within(move || findall(&pyre(r"\bx(\d)\b"), &text, 1));
    assert_eq!(got, ["7"]);
}

// Would catch a scan that skips a search's error, which the library repeats without advancing: it would spin for ever.
#[test]
fn a_scan_whose_search_errs_ends_there() {
    let short = |pattern: &str| {
        let mut b = l7r_base::regex::builder(pattern);
        b.backtrack_limit(5).build().unwrap()
    };
    let text = "x7 plain words x8 end";
    let got = within(move || {
        (
            findall(&short(r"\bx(\d)\b"), text, 1),
            split_on(&short(r"\bx\d\b"), text),
        )
    });
    assert_eq!(got, (vec!["7".to_owned()], vec!["", " plain words x8 end"]));
}

#[cfg(test)]
#[test]
fn the_scratch_record_holds_the_style_guide() {
    let root = scratch("core-scratch");
    let style = root.join("research/STYLE.md").exists();
    assert!(style);
}

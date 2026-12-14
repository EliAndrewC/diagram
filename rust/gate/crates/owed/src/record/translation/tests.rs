//! The translated quotations a delta owes, read in process by the `research` crate (feature 449 T145).

use super::{cli, language_of, owed, report};
use crate::record::testkit::{commit, edit_everything, git, put, record, PAGE};
use std::os::unix::fs::PermissionsExt as _;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

/// The notes a translated pair and a gloss are read from, in the record's own forms (feature 449 T145: read in process, where stubs of the
/// Python stood in).
const TRANSLATED: &str = "<li data-note=\"t\">\u{300c}the hedges\u{300d} (translated; original: \u{300c}\u{57a3}\u{6839}\u{300d})</li>\n<li data-note=\"m\">\u{300c}a run\u{300d} (translated from the Chinese by Legge; original: \u{300c}\u{4e00}\u{300d}\u{300c}\u{4e8c}\u{300d})</li>\n<li data-note=\"g\">\u{6728} (ki, \"tree\") is ours.</li>\n";

#[test]
fn a_new_pair_or_gloss_is_owed_and_a_kept_one_is_not() {
    let root = record("translation-owed");
    assert!(owed(&root).unwrap().is_empty());
    translated(&root);
    let rows = owed(&root).unwrap();
    assert!(rows
        .iter()
        .any(|r| r.1 == "t" && r.3 == "the hedges" && r.4 == "\u{57a3}\u{6839}"));
    assert!(rows
        .iter()
        .any(|r| r.1 == "a term's gloss" && r.3 == "tree (read ki)"));
    assert!(rows
        .iter()
        .any(|r| r.1 == "m" && r.2 == "the Chinese" && r.4 == "\u{4e00} ... \u{4e8c}"));
    assert!(owed(&root).unwrap() == rows);
    let r = root.to_string_lossy().into_owned();
    let all = cli(&args(&["--root", &r]));
    assert!(all.stdout.starts_with("translation-owed: ") && all.stdout.contains("  ORIGINAL:    "));
    assert!(cli(&args(&["--root", &r, "--q", "0094"]))
        .stdout
        .contains("TRANSLATION: the hedges"));
    assert!(cli(&args(&["--root", &r, "--q", "0095"]))
        .stdout
        .starts_with("translation-owed: 0 "));
    assert_eq!(cli(&args(&["--x"])).code, 2);
}

/// Every edit, a translated pair and a gloss among them, and a translation under `citations/` that owes none.
fn translated(root: &std::path::Path) {
    edit_everything(root);
    put(root, "research/questions/0094-trade.notes.html", TRANSLATED);
    put(
        root,
        "research/questions/citations/0001-x.notes.html",
        "<li data-note=\"c\">\u{300c}skip\u{300d} (translated; original: \u{300c}me\u{300d})</li>",
    );
}

/// A pair the merge base already holds is owed no more, an unreadable notes file fails the listing, and with no base every pair is
/// owed again, whatever the kept pairs say. Split from the test above on the same edits (feature 449 T164: one record listed eight
/// times took 131 ms, over FR-008's tenth of a second).
#[test]
fn a_pair_the_base_holds_is_owed_no_more() {
    let root = record("translation-kept");
    translated(&root);
    let rows = owed(&root).unwrap();
    let kept = commit(&root, "the pairs");
    git(&root, &["update-ref", "refs/remotes/origin/main", &kept]);
    assert!(owed(&root).unwrap().is_empty());
    let notes = root.join("research/questions/0094-trade.notes.html");
    std::fs::set_permissions(&notes, std::fs::Permissions::from_mode(0o000)).unwrap();
    let r0 = root.to_string_lossy().into_owned();
    assert_eq!(cli(&args(&["--root", &r0])).code, 1);
    std::fs::set_permissions(&notes, std::fs::Permissions::from_mode(0o644)).unwrap();
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    commit(&root, "no base");
    assert_eq!(owed(&root).unwrap().len(), rows.len());
    std::fs::write(
        root.join(".git/record-checks/translation-pairs.json"),
        "[1]",
    )
    .unwrap();
    assert_eq!(owed(&root).unwrap().len(), rows.len());
}

/// A translation changed after its check answered it is owed though the merge base already holds the change (feature 454 T15: the
/// Liu #1 pair's "by rough reckoning" landed on main between translation-check rounds 4 and 5, so `make translation-owed Q=0358` left it
/// out). Only the changed pair of the note is owed, and once its new wording is answered it is owed no more.
#[test]
fn a_pair_changed_since_its_answer_is_owed_though_the_base_holds_it() {
    use crate::record::owed::answers::{store, write_answer};
    use crate::record::owed::units;
    use l7r_gate_core::build::with;
    let root = record("translation-answered");
    translated(&root);
    // a notes file no question's: its pair owes no unit, so no answer is asked of it
    put(&root, "research/questions/zz.notes.html", "<li data-note=\"x\">\u{300c}a\u{300d} (translated; original: \u{300c}\u{4e00}\u{300d})</li>\n");
    let fp = |root: &std::path::Path, slug: &str| {
        units(root, None, None, &["translation"], "")
            .unwrap()
            .into_iter()
            .find(|u| u.slug == slug)
            .map(|u| u.fingerprint)
    };
    let (t, m, g) = (
        "translation-check:0094#t",
        "translation-check:0094#m",
        "translation-check:0094#gloss",
    );
    let (read, glossed) = (fp(&root, t).unwrap(), fp(&root, g).unwrap());
    commit(&root, "the pairs");
    let s = store(&root);
    // a gloss answered at the words committed: its unit reads the page beside the notes, so its walk reads three names
    write_answer(&s, g, &glossed, "1 pair: 1 FAITHFUL", None).unwrap();
    // the build an answer names is the gate's, not the record's (0018's answer named a commit without its note): it is not read
    let gate = format!("{{\"commit\": \"{}\", \"dirty\": {{}}}}", "1".repeat(40));
    with(Some(&gate), false, || {
        write_answer(&s, t, &read, "1 pair: 1 FAITHFUL", None)
    })
    .unwrap();
    // words no commit holds were answered (uncommitted, then changed): nothing more than the base is owed
    write_answer(&s, m, "0000000000000000", "1 pair: 1 FAITHFUL", None).unwrap();
    let notes = "research/questions/0094-trade.notes.html";
    let fixed = TRANSLATED
        .replace("the hedges", "the hedge rows")
        .replace("a run", "one run")
        .replace("\"tree\"", "\"timber\"");
    put(&root, notes, &fixed);
    // the gloss's unit reads its page's words: a gloss put on the page after its check makes its answer stale
    let page = std::fs::read_to_string(root.join(PAGE)).unwrap();
    put(
        &root,
        PAGE,
        &page.replace("More here.", "More \u{6728} (ki, \"timber\") here."),
    );
    let landed = commit(&root, "translations fixed after their check")
        .trim()
        .to_owned();
    git(&root, &["update-ref", "refs/remotes/origin/main", &landed]);
    let rows = owed(&root).unwrap();
    let mut got: Vec<(&str, &str)> = rows.iter().map(|r| (r.1.as_str(), r.3.as_str())).collect();
    got.sort_unstable();
    let want = [
        ("a term's gloss", "timber (read ki)"),
        ("t", "the hedge rows"),
    ];
    assert_eq!(got, want, "{rows:?}");
    let now = fp(&root, g).expect("the changed gloss owes its translation-check");
    write_answer(&s, g, &now, "1 pair: 1 FAITHFUL", None).unwrap();
    let now = fp(&root, t).expect("the changed note owes its translation-check");
    write_answer(&s, t, &now, "1 pair: 1 FAITHFUL", None).unwrap();
    assert!(owed(&root).unwrap().is_empty());
}

/// A pair whose note names no language (`(translated; original: ...)`, the record's usual form) is headed by the language its original's
/// script shows, never an empty `()` (feature 449 T345, found by translation-check 2026-11-22).
#[test]
fn a_pair_names_its_source_language() {
    assert_eq!(language_of("the Chinese", "\u{4e00}"), "the Chinese");
    assert_eq!(language_of("", "\u{5793}\u{6839}\u{306e}"), "Japanese");
    assert_eq!(language_of("", "\u{30ab}\u{30ca}"), "Japanese");
    assert_eq!(language_of("", "\u{d55c}\u{ae00}"), "Korean");
    assert_eq!(
        language_of("", "\u{5793}\u{6839}"),
        "Chinese characters, no kana"
    );
    assert_eq!(language_of("", "me"), "language not named");
    let rows = vec![(
        "n".to_owned(),
        "t".to_owned(),
        String::new(),
        "q".to_owned(),
        "\u{5793}\u{6839}\u{306e}".to_owned(),
    )];
    assert!(report(&rows).contains("== n - `t` (Japanese)\n"));
}

#[test]
fn a_tree_that_is_no_repository_and_a_root_that_is_not_there() {
    let plain = crate::checks::scratch("translation-plain");
    put(
        &plain,
        "research/questions/0001-a.notes.html",
        "<li data-note=\"a\">\u{300c}q\u{300d} (translated; original: \u{300c}o\u{300d})</li>",
    );
    assert_eq!(owed(&plain).unwrap().len(), 1);
    // a directory with no record owes nothing: the parse is keyed by the parser built in, where it read two `.py` files off the tree
    // and failed with them missing (feature 449 T145)
    let empty = l7r_shared::tempdir::TempDir::new("translation-empty-root");
    let e = empty.to_string_lossy().into_owned();
    let none = cli(&args(&["--root", &e]));
    assert_eq!((none.code, none.stdout.as_str()), (0, "translation-owed: 0 translated quotation(s) new or changed since the merge base - each owes a translation-check\n"));
    // a root that is no directory fails as the Python's first `git` failed, with `cwd=root` (feature 449 T145, failure parity)
    let gone = cli(&args(&["--root", "/nonexistent/at/all"]));
    assert_eq!(
        (gone.code, gone.stdout.as_str(), gone.stderr.as_str()),
        (1, "", "FileNotFoundError: [Errno 2] No such file or directory: PosixPath('/nonexistent/at/all')\n")
    );
    let file = empty.join("a-file");
    std::fs::write(&file, "x").unwrap();
    let f = file.to_string_lossy().into_owned();
    assert_eq!(
        cli(&args(&["--root", &f])).stderr,
        format!("NotADirectoryError: [Errno 20] Not a directory: PosixPath('{f}')\n")
    );
}

/// A quotation a note copies from another question is owed in its new place (477 T533: 487 C2's suzuki #2, #3 and #5 in 0362 and 0363
/// repeated 0361's passages word for word; the listing keyed a pair by its words across the whole record and kept its first place,
/// so `make translation-owed Q=0362` listed none of them). A gloss is still one across the record.
#[test]
fn a_quotation_copied_into_another_note_is_owed_there() {
    let root = record("translation-copied");
    translated(&root);
    let kept = commit(&root, "the pairs");
    git(&root, &["update-ref", "refs/remotes/origin/main", &kept]);
    assert!(owed(&root).unwrap().is_empty());
    let other = "research/questions/0095-other.notes.html";
    put(&root, other, "<li data-note=\"o\">\u{300c}the hedges\u{300d} (translated; original: \u{300c}\u{57a3}\u{6839}\u{300d})</li>\n<li data-note=\"p\">\u{300c}new\u{300d} (translated; original: \u{300c}\u{65b0}\u{300d})</li>\n<li data-note=\"q\">\u{300c}new\u{300d} (translated; original: \u{300c}\u{65b0}\u{300d})</li>\n<li data-note=\"g\">\u{6728} (ki, \"tree\") is ours.</li>\n");
    let rows = owed(&root).unwrap();
    let got: Vec<(&str, &str, &str)> = rows
        .iter()
        .map(|r| (r.0.as_str(), r.1.as_str(), r.3.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            (other, "o", "the hedges"),
            (other, "p", "new"),
            (other, "q", "new")
        ]
    );
    let r = root.to_string_lossy().into_owned();
    assert!(cli(&args(&["--root", &r, "--q", "0095"]))
        .stdout
        .starts_with("translation-owed: 3 "));
}

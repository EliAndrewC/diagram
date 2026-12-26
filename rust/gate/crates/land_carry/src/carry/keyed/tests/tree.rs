// The tree's own files, of every kind: each has a rule that merges it or a reason that none need, and each file merged by key
// comes back from its rule as its writer left it.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::git;

use super::super::super::{ident_json, refs_ident, words, PAGE};
use super::super::{is_keyed, merged};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

// The places whose files need no rule, each with why. A place that a tool rewrites whole is named by file and not by directory, so
// that a new file beside it is asked for its rule.
const NO_RULE_NEEDED: [(&str, &str); 16] = [
    (
        "docs/generated/placement-stages-frozen/",
        "nothing rebuilds it",
    ),
    (
        "docs/records/measurements/",
        "one run's own files, written once",
    ),
    (
        "docs/records/session-records/",
        "one session's own files, written once",
    ),
    (
        "docs/records/work-budget/",
        "one run's own file, named by its time",
    ),
    ("docs/records/review-ledger-r0.json", "a frozen record"),
    (
        ".settings/",
        "a person's decisions: two that differ must stop",
    ),
    ("docs/settings", "a link to .settings/"),
    ("l7r/diagram", "a link to map-data/"),
    ("research/questions/", "a page a person writes, a file each"),
    (
        "research/sources/",
        "a source a person writes up, a file each",
    ),
    ("research/archive/", "a source's own copy, a file each"),
    (
        "map-data/interactive/assets/glossary/",
        "a term a person writes, a file each",
    ),
    (
        "pool/",
        "a map's own roll: two rolls merge into none, so it is rolled again",
    ),
    ("legacy-hand-authored-pool", "a link to pool/legacy/"),
    (
        "rust/",
        "a crate's own table or a test's fixture, written by hand",
    ),
    ("tests/", "a test's fixture"),
];

// The other files a person writes, or a migration wrote once: named one by one.
const BY_HAND: [&str; 46] = [
    ".cargo/config.toml",
    ".claude/issue-watch.json",
    ".claude/settings.json",
    ".claude/workflows/check-wave.js",
    ".claude/workflows/close-out.js",
    ".gitattributes",
    ".gitignore",
    ".tooling/affects.json",
    "LICENSE",
    "clippy.toml",
    "map-data/buildings/types.json",
    "map-data/interactive/assets/choices.json",
    "map-data/interactive/assets/page-text.json",
    "map-data/interactive/assets/page.css",
    "map-data/interactive/assets/page.js",
    "map-data/interactive/assets/place.json",
    "map-data/interactive/assets/siblings.json",
    "map-data/knobs.json",
    "research/assets/money-conversions.json",
    "research/assets/money-eras-awaiting.json",
    "research/assets/record.css",
    "research/assets/record.js",
    "research/assets/site.css",
    "research/assets/site.js",
    "research/assets/theme.js",
    "research/banned-citations.json",
    "research/blocked-domains.json",
    "research/confusables.json",
    "research/contents.json",
    "research/moved-303.json",
    "research/size-limits.json",
    "research/source-access.json",
    "research/source-sections.json",
    "research/source-tags.json",
    "research/tags.json",
    "research/to-download.state.json",
    "scripts/container/chromium.pin",
    "scripts/container/onnxruntime.pin",
    "scripts/container/sccache.pin",
    "scripts/gates/closed-before-375.txt",
    "scripts/gates/last-run/make",
    "scripts/gates/room_table.json",
    "scripts/git-hooks/pre-commit",
    "scripts/hooks/l7r-hook",
    "scripts/statusline-segment",
    "scripts/tool-registry.json",
];

// Whether a rule of the carry merges `path`, or writes it again: prose and Rust by words, records by key or by line.
fn ruled(path: &str) -> bool {
    is_keyed(path)
        // a shell program is a person's, merged as text or stopped
        || path.ends_with(".sh")
        || path.ends_with(".jsonl")
        || path == PAGE
        || refs_ident(path).is_some()
        || ident_json(path).is_some()
        || words::kind(path).is_some()
}

// A file of a feature's directory: its archive's index has the archive's rule, and the rest are its own runs' files. Of an
// ident's directory: a run's own files, under `measurements/` or `assessments/`.
fn ones_own(path: &str) -> bool {
    (path.starts_with("specs/") && path.matches('/').count() > 1)
        || (path.starts_with("docs/process/")
            && (path.contains("/measurements/") || path.contains("/assessments/")))
}

// The files of `paths` that have neither.
fn unruled(paths: &str) -> Vec<&str> {
    paths
        .lines()
        .filter(|p| !ruled(p) && !ones_own(p) && !BY_HAND.contains(p))
        .filter(|p| !NO_RULE_NEEDED.iter().any(|(place, _)| p.starts_with(place)))
        .collect()
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn every_file_has_a_rule_or_a_reason() {
    let paths = git(&root(), &["-c", "core.quotePath=false", "ls-files"]);
    let left = unruled(&paths);
    assert_eq!(
        left,
        Vec::<&str>::new(),
        "give each a rule in keyed.rs and .gitattributes, or a reason here"
    );
    // the check itself: a file of a kind none names is found, wherever a tool puts it
    for new in [
        "docs/generated/new.json",
        "docs/process/new.json",
        "docs/records/new.tsv",
        "research/new.js",
        "scripts/new.bin",
    ] {
        assert_eq!(unruled(new), [new]);
    }
}

// Catches a rule with no driver: a merge that is no carry would then take the file as text.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn gitattributes_names_the_driver_of_each_keyed_file() {
    let paths = git(&root(), &["ls-files"]);
    let keyed: Vec<&str> = paths.lines().filter(|p| is_keyed(p)).collect();
    assert!(keyed.len() > 9, "{keyed:?}");
    let mut ask = vec!["check-attr", "merge", "--"];
    ask.extend(&keyed);
    let said = git(&root(), &ask);
    let other: Vec<&str> = said
        .lines()
        .filter(|l| !l.ends_with(": merge: keyed"))
        .collect();
    assert_eq!(other, Vec::<&str>::new());
    // by the settings folder's own name, and by its old one, which a tree on an older base still merges
    for seeds in [".settings/known-seeds.txt", "docs/settings/known-seeds.txt"] {
        let said = git(&root(), &["check-attr", "merge", "--", seeds]);
        assert!(said.ends_with(": merge: union"), "{said}");
    }
}

// Catches a rule that writes a file otherwise than its writer does, which every merge would then leave stale.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn each_file_comes_back_as_its_writer_left_it() {
    for path in git(&root(), &["ls-files"]).lines().filter(|p| is_keyed(p)) {
        let text = std::fs::read_to_string(root().join(path)).unwrap();
        let back = merged(path, [&text, &text, &text]).unwrap();
        assert!(
            back.as_ref() == Ok(&text),
            "{path}: {:?}",
            back.map(|t| t.len())
        );
    }
}

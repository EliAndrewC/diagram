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
const NO_RULE_NEEDED: &[(&str, &str)] = &[
    (
        "docs/generated/placement-stages-frozen/",
        "nothing rebuilds it",
    ),
    (
        ".tooling/logs/work-budget/",
        "one run's own file, named by its time",
    ),
    (".tooling/logs/review-ledger-r0.json", "a frozen record"),
    (
        ".settings/",
        "a person's, edited by hand; the two that commands write have a rule",
    ),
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
    (
        "rust/phases/known-seeds.txt",
        "git's union merge has it, by .gitattributes",
    ),
    (
        "rust/guard/questions/src/guards/escalation_hooks/",
        "a real message a test reads, a file each",
    ),
    ("tests/", "a test's fixture"),
    (
        "scripts/git-hooks/",
        "a hook of git's a person writes, a file each",
    ),
];

// The files of `rust/` that no list below or above names one by one: a crate's manifest, a person's, and what a test reads, a file each.
fn of_a_crate(path: &str) -> bool {
    path.starts_with("rust/") && (path.ends_with("/Cargo.toml") || path.contains("/fixtures/"))
}

// The other files a person writes, or a migration wrote once: named one by one.
const BY_HAND: &[&str] = &[
    ".cargo/config.toml",
    ".claude/issue-watch.json",
    ".claude/own-wakeup-guard",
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
    "scripts/gates/last-run/make",
    "scripts/hooks/l7r-hook",
    "scripts/statusline-segment",
    // lists and tables read by the code beside them
    "rust/gate/crates/archive/src/mimetypes.tsv",
    "rust/gate/crates/checks/tool-registry.json",
    "rust/gate/crates/claims/claims-deferred.json",
    "rust/maps/landing/room-table.json",
    "rust/gate/crates/core/make-forms.json",
    "rust/gate/crates/lane/src/segment/format/built_in.jinja",
    "rust/gate/crates/measure/src/measure/bug_origins/reader.txt",
    "rust/gate/crates/measure_session/src/measure/standard_change/task.txt",
    "rust/gate/crates/record/src/record/html5_entities.tsv",
    "rust/gate/crates/research/src/pyre/casefold.tsv",
    "rust/gate/crates/research/src/verbatim/codecs.tsv",
    "rust/gate/crates/tree/ratchets.json",
    "rust/gate/crates/trials/work-budget.json",
    "rust/guard/session/src/guards/agent_model_rule.txt",
    "rust/guard/shared/hooks/src/guards/house_style_words.tsv",
    "rust/phases/rust-toolchain.toml",
    // what a test holds its code to, made once
    "rust/building_maps/src/diagnostics/image/pil.json",
    "rust/building_maps/src/page/held/python.json",
    "rust/gate/crates/plan/src/plan/sections/digests/pinned.txt",
    "rust/gate/crates/research/src/citations/expected.json",
    "rust/gate/crates/research/src/glossary/source/expected.json",
    "rust/gate/crates/research/src/record/money/expected.json",
    "rust/gate/crates/research/src/record/site/cases.json",
    "rust/gate/crates/rustc/src/rustc/tests/again_check_4003.txt",
    "rust/gate/crates/rustc/src/rustc/tests/reach_scope.txt",
    "rust/gate/crates/semantic/src/npz/sample.npz",
    "rust/gate/crates/wait_reply/src/wait_reply/close_out_dry/harness.js",
    "rust/guard/command_rules/src/guards/context_cap_hooks/payloads.json",
    "rust/guard/shared/base/src/difflib_cases.json",
    "rust/guard/shared/check_rounds/src/checks/reply_p7_modal_form.txt",
];

// Whether a rule of the carry merges `path`, or writes it again: the blocks both sides added to prose or Rust, records by key or by line.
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
        .filter(|p| !ruled(p) && !ones_own(p) && !of_a_crate(p) && !BY_HAND.contains(p))
        .filter(|p| !NO_RULE_NEEDED.iter().any(|(place, _)| p.starts_with(place)))
        .collect()
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
#[test]
fn every_file_has_a_rule_or_a_reason() {
    let paths = git(&root(), &["-c", "core.quotePath=false", "ls-files"]);
    let mut left = unruled(&paths);
    // a file the tree has deleted and git's index still holds, as a hand-in's work stands on `staging`, needs no rule; nor does a
    // link, which holds a path alone and whose files have their rules where they stand
    left.retain(|p| {
        root()
            .join(p)
            .symlink_metadata()
            .is_ok_and(|m| !m.is_symlink())
    });
    assert_eq!(
        left,
        Vec::<&str>::new(),
        "give each a rule in keyed.rs and .gitattributes, or a reason here"
    );
    // the check itself: a file of a kind none names is found, wherever a tool puts it
    for new in [
        "docs/generated/new.json",
        "docs/process/new.json",
        ".tooling/logs/new.tsv",
        "research/new.js",
        "scripts/new.bin",
        "rust/gate/crates/rustc/src/rustc/new_standing.txt",
        "rust/gate/crates/checks/new.json",
        "rust/phases/new.txt",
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
    let seeds = "rust/phases/known-seeds.txt";
    let said = git(&root(), &["check-attr", "merge", "--", seeds]);
    assert!(said.ends_with(": merge: union"), "{said}");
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

// An ident's `untested_by_design` list changed on both sides: main added one entry for a new test file while `staging` took out its
// neighbors. A conflict in the ident's `ident.json` and `refs.json` would keep main from being taken until a repair merged it by hand.
// So the list is merged by whole entry, the rest of the file as text, and the ident's `refs.json` is written again.

use std::path::PathBuf;

use super::{git, repo, take_main, write, TempDir, World, NOW};
use crate::take_main::Took;

pub(super) const JSON: &str = "docs/process/TICK_RULE/ident.json";
pub(super) const REFS: &str = "docs/process/TICK_RULE/refs.json";
const WHY: &str = "the runner's mechanics, {braces} and \\\"quotes\\\" in it";

fn entry(tests: &str) -> String {
    format!("    {{\"tests\": \"{tests}\", \"why\": \"{WHY}\"}}")
}

// The ident's `ident.json`, its summary `summary` and its list the entries of `tests`.
pub(super) fn json(summary: &str, tests: &[&str]) -> String {
    let list: Vec<String> = tests.iter().map(|t| entry(t)).collect();
    format!(
        "{{\n  \"summary\": \"{summary}\",\n  \"values\": [],\n  \"untested_by_design\": [\n{}\n  ]\n}}\n",
        list.join(",\n")
    )
}

// A world holding the new-layout ident with `base` its `ident.json`.
fn world(tag: &str, base: &str) -> World {
    world_in(repo(tag), base)
}

// The same in a repository given: the real git's (`e2e`) or one held in memory.
pub(super) fn world_in(made: (TempDir, PathBuf), base: &str) -> World {
    World::of(
        made,
        &[
            ("docs/process/TICK_RULE/CLAUDE.md", "the summary\n"),
            ("docs/process/TICK_RULE/why.md", "Why.\n"),
            (JSON, base),
            (REFS, "{\n  \"names\": []\n}\n"),
        ],
    )
}

// `staging` at `ours` and main at `theirs`, each with its own `refs.json`, main taken: `staging`'s `ident.json` after it.
fn taken(tag: &str, base: &str, ours: &str, theirs: &str) -> (World, String) {
    let w = world(tag, base);
    w.on_staging(&[(JSON, ours), (REFS, "{\n  \"names\": [1]\n}\n")]);
    let main = w.on_main(&[(JSON, theirs), (REFS, "{\n  \"names\": [2]\n}\n")]);
    let took = take_main(&w.tree, NOW).unwrap();
    let resolved = vec![
        format!("{JSON} (the list of untested tests by entry)"),
        format!("{REFS} (regenerated)"),
    ];
    let to = w.staging();
    assert_eq!(took, Took::Merged { main, to, resolved });
    assert_eq!(write::repairs(&w.common()).len(), 0);
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
    let text = w.text(JSON);
    (w, text)
}

#[test]
fn an_entry_main_added_among_entries_staging_took_out_is_kept_and_files_no_repair() {
    // neither side's added lines hold the other's, so only the rule for this list settles the file
    let base = json("s", &["a.rs", "b.rs", "c.rs", "d.rs"]);
    let (_w, text) = taken(
        "take-main-untested",
        &base,
        &json("s", &["a.rs", "d.rs", "form.rs"]),
        &json("s", &["a.rs", "b.rs", "c.rs", "seams.rs", "d.rs"]),
    );
    assert_eq!(text, json("s", &["a.rs", "d.rs", "form.rs", "seams.rs"]));
}

#[test]
fn an_entry_both_sides_changed_differently_stops_and_files_the_repair() {
    let of = |why: &str| json("s", &["a.rs"]).replace("the runner's mechanics", why);
    let w = world("take-main-untested-stop", &json("s", &["a.rs"]));
    w.on_staging(&[(JSON, &of("one reason"))]);
    let main = w.on_main(&[(JSON, &of("another"))]);
    let files = vec![format!(
        "{JSON} (both sides changed the untested_by_design entry a.rs, differently)"
    )];
    let repair = "r1".to_owned();
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main,
            files,
            repair
        })
    );
}

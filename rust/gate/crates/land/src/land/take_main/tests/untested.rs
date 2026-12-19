// AN IDENT'S `untested_by_design` LIST CHANGED ON BOTH SIDES (495 T29 (3)): lane-610's fix-up r642 added one entry for a new test file
// on main while `staging` had taken out its neighbors, so taking main stopped on TASK_TICK_BRANCH's `ident.json` and `refs.json`,
// `develop` did not take main from 13:19Z on 2026-12-19 and no tree was handed out until a repair (r643, ff7261ef17) merged it by
// hand. The list is merged by whole entry, the rest of the file as text, and the ident's `refs.json` written again.

use super::{git, take_main, write, World, NOW};
use crate::land::take_main::Took;

const JSON: &str = "docs/process/TICK_RULE/ident.json";
const REFS: &str = "docs/process/TICK_RULE/refs.json";
const WHY: &str = "the runner's mechanics, {braces} and \\\"quotes\\\" in it";

fn entry(tests: &str) -> String {
    format!("    {{\"tests\": \"{tests}\", \"why\": \"{WHY}\"}}")
}

// The ident's `ident.json`, its summary `summary` and its list the entries of `tests`.
fn json(summary: &str, tests: &[&str]) -> String {
    let list: Vec<String> = tests.iter().map(|t| entry(t)).collect();
    format!(
        "{{\n  \"summary\": \"{summary}\",\n  \"values\": [],\n  \"untested_by_design\": [\n{}\n  ]\n}}\n",
        list.join(",\n")
    )
}

// A world holding the new-layout ident with `base` its `ident.json`.
fn world(tag: &str, base: &str) -> World {
    World::new(
        tag,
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
    // RED FIRST: stopped as a file whose one rule - one side's added lines holding the other's - does not hold, repair r1 filed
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
fn the_rest_of_the_file_is_merged_as_text_and_a_refs_json_git_merged_is_written_again() {
    // neither side touched refs.json: it lists what ident.json names, so the merged list's paths are written into it
    let w = world("take-main-untested-rest", &json("s", &["docs/a.md"]));
    w.on_staging(&[(JSON, &json("s", &["docs/b.md"])), ("docs/b.md", "b\n")]);
    w.on_main(&[
        (JSON, &json("new", &["docs/a.md", "docs/c.md"])),
        ("docs/c.md", "c\n"),
    ]);
    let took = take_main(&w.tree, NOW).unwrap();
    assert!(matches!(took, Took::Merged { .. }), "{took:?}");
    assert_eq!(w.text(JSON), json("new", &["docs/b.md", "docs/c.md"]));
    let refs = w.text(REFS);
    assert!(
        refs.contains("docs/b.md") && refs.contains("docs/c.md"),
        "{refs}"
    );
    assert_eq!(git(&w.tree, &["status", "--porcelain"]), "");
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

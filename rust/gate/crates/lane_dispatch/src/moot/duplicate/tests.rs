// One failing test filed twice as a red merge, by the correctness tier and by the lane's batch, beside an entry that is no red merge.

use karo_gate_core::ci::fixtures::put;
use karo_gate_task_tree::told::repo;
use karo_lane::lane_log::{lines_of, mooted};
use karo_queue::builder_queue::repairs::open;

use super::{owes_nothing, same_red, SAID};

const NOW: &str = "2026-12-03T15:56:49Z";

fn entry(id: &str, batch: &str, units: &str) -> String {
    format!(
        r#"{{"utc": "2026-12-03T15:56:33Z", "repair": "{id}", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "{batch}", "why": "main", "units": [{units}], "attempt": "/a/{id}.log"}}"#
    )
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.same_red_kept_once.
#[test]
fn a_red_merge_filed_while_an_earlier_one_is_open_is_mooted_as_its_duplicate() {
    let dir = repo("lane-moot-duplicate");
    let common = dir.join(".git");
    let entries = [
        entry(
            "r197",
            &format!("main-{}", "c".repeat(40)),
            r#""rust-changed""#,
        ),
        entry(
            "r198",
            &format!("main-{}", "9".repeat(40)),
            r#""rust/gate/crates/rustc/src/rustc/tests/room.rs test""#,
        ),
        // the lane's unmerged snapshot (its two ends) is no red merge: never a duplicate of one
        entry(
            "r199",
            &format!("main-{}-{}", "d".repeat(40), "e".repeat(40)),
            "",
        ),
    ]
    .join("\n");
    put(
        &dir,
        ".git/karo-lane/repairs.jsonl",
        &format!("{entries}\n"),
    );
    // the first stands alone: nothing written
    assert_eq!(same_red(&common, "r197", NOW).unwrap(), None);
    assert_eq!(same_red(&common, "r199", NOW).unwrap(), None);
    // the second is the first's duplicate: mooted, naming it
    assert_eq!(
        same_red(&common, "r198", NOW).unwrap().as_deref(),
        Some("r197")
    );
    let pool = lines_of(&common.join(karo_text::names::POOL_LOG));
    assert_eq!(pool.len(), 1);
    assert_eq!(pool[0]["duplicate_of"], "r197");
    assert!(mooted(&pool, "r198").is_some_and(|m| m.contains("the same red as r197")));
    let ids: Vec<String> = open(&common).into_iter().map(|r| r.id).collect();
    assert_eq!(ids, ["r197", "r199"]);
    // asked again (a resumed runner): its moot line answers, nothing more written
    assert_eq!(
        same_red(&common, "r198", NOW).unwrap().as_deref(),
        Some("r197")
    );
    assert_eq!(lines_of(&common.join(karo_text::names::POOL_LOG)).len(), 1);
    // the first answered: a later red merge stands alone again
    put(
        &dir,
        ".git/builder-pool.log",
        &format!(
            "{}\n{}\n",
            pool[0],
            r#"{"utc": "2026-12-03T16:10:00Z", "event": "done", "repair_of": "r197", "commit": "abc"}"#
        ),
    );
    let more = format!(
        "{entries}\n{}\n",
        entry(
            "r200",
            &format!("main-{}", "f".repeat(40)),
            r#""rust-changed""#
        )
    );
    put(&dir, ".git/karo-lane/repairs.jsonl", &more);
    assert_eq!(same_red(&common, "r200", NOW).unwrap(), None);
}

#[test]
fn a_batch_end_owes_nothing_only_unsaid_or_for_a_duplicate_mooted() {
    assert!(owes_nothing(None));
    assert!(owes_nothing(Some(&format!(
        "lane: batch lane-147 ... repair r198 {SAID}; the batch ends"
    ))));
    assert!(!owes_nothing(Some(
        "lane: batch lane-147 ... filed as integrate repair r198"
    )));
}

#[test]
fn a_duplicate_whose_moot_line_cannot_be_written_says_so() {
    let dir = repo("lane-moot-duplicate-unwritable");
    let common = dir.join(".git");
    let entries = [
        entry(
            "r197",
            &format!("main-{}", "c".repeat(40)),
            r#""rust-changed""#,
        ),
        entry(
            "r198",
            &format!("main-{}", "9".repeat(40)),
            r#""rust-changed""#,
        ),
    ]
    .join("\n");
    put(
        &dir,
        ".git/karo-lane/repairs.jsonl",
        &format!("{entries}\n"),
    );
    // the pool's log a directory: the moot line cannot be appended
    std::fs::create_dir_all(common.join(karo_text::names::POOL_LOG)).unwrap();
    let err = same_red(&common, "r198", NOW).unwrap_err();
    let said = err.starts_with("repair-moot: ") && !err.ends_with('\n');
    assert!(said, "{err}");
}

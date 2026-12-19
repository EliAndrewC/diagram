// A FIRST-PASS ROW ON FILES NO CHANGE HOLDS (feature 468 T11; batches lane-63, lane-67 and lane-68 on 2026-12-01): a snapshot
// batch's first pass refused on a row naming no change of it, but naming files the session filed, ends the batch - nothing landed
// or ejected, ONE `owed` line naming each file, its owner and the command, the runner going on - and re-forms on `develop`'s next
// snapshot; the same files refusing again on that snapshot say nothing new; the fix lands the changes.

use super::*;

// The fixture's spec defect (`tests.rs`'s `specs/*/archive/refuse.md`): its text the first pass's refusal while the tree holds it.
const PART: &str = "specs/461-x/archive/refuse.md";
const ROW: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  push-checks: /specs/461-x/archive/refuse.md:3: task id T01 is taken (030-T01-T01.md:3) - file a task with `make task-add F=<n> TITLE=...`, which takes the next free id
";

impl World {
    // The session's fix on `develop`: `file` removed in one filing commit, `staging` and `develop` moved to it.
    pub(super) fn removed_on_develop(&self, file: &str) -> String {
        let tree = self.dir.path().join("fix-on-develop");
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        let at = tree.to_string_lossy().into_owned();
        git(
            &self.clone,
            &["worktree", "add", "-q", "--detach", &at, &tip],
        );
        git(&tree, &["rm", "-q", file]);
        git(&tree, &["commit", "-qm", "file-staged: the part removed"]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        sha
    }
}

#[test]
fn a_row_on_a_filed_spec_ends_the_batch_once_says_it_once_and_the_fix_lands_the_changes() {
    let w = world("lane-unowned");
    w.staged();
    let filed = w.filing(PART, ROW);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(owed[0].contains(PART), "{owed:?}");
    assert!(
        owed[0].contains(&format!("the session's filing {}", &filed[..10])),
        "{owed:?}"
    );
    assert!(
        owed[0].contains("`make task-add F=<n> TITLE=...`"),
        "{owed:?}"
    );
    assert!(w
        .lane()
        .iter()
        .all(|x| x["event"] != "eject" && x[crate::lines::STOPPED] != true));
    // develop unmoved: no batch forms again on the snapshot it froze, its `declines` line (477 T314) saying why
    assert_eq!(step(&l), Ok(false));
    let why = w.lane().pop().unwrap()["why"].to_string();
    assert!(why.contains("a first-pass row on files no change"), "{why}");
    // develop moves by another hand-in, the part still there: lane-2 refuses the same, and wakes no one again
    let two = w.on_develop("T02", "b.txt", "b\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.owed().len(), 1, "{:?}", w.owed());
    let landed: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "landed")
        .collect();
    assert_eq!(landed.len(), 2);
    assert_eq!(landed[1]["batch"], "lane-2");
    // the fix moves develop: lane-3 lands both changes
    w.removed_on_develop(PART);
    assert_eq!(step(&l), Ok(true));
    let last = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(
        (&last["batch"], &last["landed"]),
        (&json!("lane-3"), &json!([one, two]))
    );
    assert!(w.holds_main("refs/heads/staging"));
}

// Lane-254's row (477 T35; `l7r-lane/attempts/lane-254-1.log`, 2026-12-07): the push's `closing` row, naming a feature by its
// directory's name alone - `449-rust-codebase owes ...`, 449's closing a filing that reached `develop` - and no path.
const CLOSING: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  push-checks: sync-with-main: REFUSED: a feature this push closes owes what closing owes (feature 375) - the reasons above; a case that is genuinely exempt: CLOSE_OK=\"<reason>\" (recorded) - it said: 461-x owes its implementation check (feature 378): 0028: cite it in the `Research:` claim of the code that decides it (then its impl-drift check), or, only if NO code decides it, add `- 0028: no code implements it - <why>; searc... | (+4 more line(s)) | 461-x owes its implementation check (feature 378): 0229: cite it\n";

#[test]
fn a_closing_row_on_a_filed_closing_ends_the_batch_naming_its_feature_s_spec_and_the_filing_never_stops(
) {
    let w = world("lane-unowned-closing");
    w.staged();
    let filed = w.filing(PART, CLOSING);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(
        owed[0].contains(" ended - nothing landed, nothing ejected"),
        "{owed:?}"
    );
    assert!(
        owed[0].contains(&format!(
            "the session's filing {} (\"file-staged: a filing\"): specs/461-x/",
            &filed[..10]
        )),
        "{owed:?}"
    );
    assert!(w
        .lane()
        .iter()
        .all(|x| x["event"] != "eject" && x[crate::lines::STOPPED] != true));
    // the owes paid on develop: the next snapshot lands the change
    w.removed_on_develop(PART);
    assert_eq!(step(&l), Ok(true));
    let last = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(last["landed"], json!([one]));
}

// Lane-256's batch (477 T50; f325 on c56326e0b9): a change of the batch writes under the closing feature's directory (a0bc8d71e1,
// 477 T36, `specs/449-rust-codebase/noted.jsonl`), so it is the last commit there - the owed line still names the filing.
#[test]
fn a_closing_row_names_the_filing_not_a_change_of_the_batch_that_wrote_under_its_feature_last() {
    let w = world("lane-unowned-closing-batch");
    w.staged();
    let filed = w.filing(PART, CLOSING);
    let one = w.on_develop("T01", "specs/461-x/noted.jsonl", "{}\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(
        owed[0].contains(&format!(
            "the session's filing {} (\"file-staged: a filing\"): specs/461-x/",
            &filed[..10]
        )),
        "{owed:?}"
    );
    // the change is the snapshot it froze, never its owner
    assert!(
        owed[0].contains(&format!("snapshot {})", &one[..10])),
        "{owed:?}"
    );
    assert!(!owed[0].contains("461 T01: work"), "{owed:?}");
}

// Lane-280's record gate (477 T127; `l7r-lane/attempts/lane-280-5.log`, 2026-12-07): a unit answered only at `develop`'s content -
// the 0359 originals page with the comma fix the batch's snapshot lacks - refused attempts 3-5, the runner stopping each time and the
// session asking the round arbiter (`ask:lane-280-stale-originals`: end it). The gate's listing now names the page beside the words
// `record-owed` writes for it, so the batch ends at once, saying the answer stands at develop's content and nothing is the session's.
const STALE: &str =
    "research/questions/0359-what-did-a-teapot-cost-in-edo-japan-plain-to-fine.originals.html";

#[test]
fn a_record_row_answered_only_at_develop_s_content_ends_the_batch_naming_no_hand_step() {
    let w = world("lane-unowned-at-develop");
    w.staged();
    w.filing(STALE, "<ol><li>the batch's older words</li></ol>\n");
    let row = format!(
        "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: 1 unit(s) owed | {}: {STALE} (1 unit(s)) - the answer stands for content this tree does not hold | (+7 more line(s)) | RECORD_CHECKS_OK=\"<why>\" every unit.\n",
        l7r_gate_core::record::units::AT_DEVELOP
    );
    w.filing(PART, &row);
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(
        owed[0].contains(" ended - nothing landed, nothing ejected"),
        "{owed:?}"
    );
    assert!(
        owed[0].contains(&format!(
            "answered only at develop's content, not the snapshot's ({STALE})"
        )),
        "{owed:?}"
    );
    assert!(
        owed[0].contains("nothing is the session's to do"),
        "{owed:?}"
    );
    assert!(!owed[0].contains("make file-staged"), "{owed:?}");
    assert!(w
        .lane()
        .iter()
        .all(|x| x["event"] != "eject" && x[crate::lines::STOPPED] != true));
}

// The record gate's row of `owed` unit(s), `m` of them answered only at `develop`'s content (`owed`'s `at_develop::said`).
fn record_row(owed: usize, m: usize) -> String {
    format!(
        "  entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: {owed} unit(s) owed | {}: {STALE} ({m} unit(s)) - the answer stands for content this tree does not hold | (+7 more line(s)) | RECORD_CHECKS_OK=\"<why>\" every unit.\n",
        l7r_gate_core::record::units::AT_DEVELOP
    )
}

// The owed line of a batch whose first pass refused on `rows`, the stale page in its batch's older words.
fn owed_on(tag: &str, rows: &str) -> String {
    let w = world(tag);
    w.staged();
    w.filing(STALE, "<ol><li>the batch's older words</li></ol>\n");
    let text = format!(
        "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n{rows}"
    );
    w.filing(PART, &text);
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(w
        .lane()
        .iter()
        .all(|x| x["event"] != "eject" && x[crate::lines::STOPPED] != true));
    owed[0].clone()
}

// The tier review of lane-283 (477 T138; finding f359 on 51345e5a15): 3 units owed, 1 answered at `develop`'s content - the other 2
// are owed anywhere, so the batch ends with the session's stop, naming the one answered at develop beside the rest.
#[test]
fn a_record_row_owing_more_units_than_develop_answered_keeps_the_session_s_stop_naming_both() {
    let owed = owed_on("lane-unowned-at-develop-part", &record_row(3, 1));
    assert!(!owed.contains("nothing is the session's to do"), "{owed}");
    assert!(owed.contains("make file-staged"), "{owed}");
    assert!(
        owed.contains(&format!(
            "1 of the record gate's 3 owed unit(s) answered only at develop's content ({STALE}), the other 2 owed at any content"
        )),
        "{owed}"
    );
}

// The same finding's other case: every owed unit answered at `develop`'s content, but another refusal row stands beside it - the
// session's stop, naming the record units answered at develop.
#[test]
fn a_record_row_answered_at_develop_beside_another_row_keeps_the_session_s_stop() {
    let rows = format!("{}{}", ROW.split_once('\n').unwrap().1, record_row(1, 1));
    let owed = owed_on("lane-unowned-at-develop-beside", &rows);
    assert!(!owed.contains("nothing is the session's to do"), "{owed}");
    assert!(owed.contains("make file-staged"), "{owed}");
    assert!(owed.contains(PART), "{owed}");
    assert!(
        owed.contains(&format!(
            "1 of the record gate's 1 owed unit(s) answered only at develop's content ({STALE})"
        )),
        "{owed}"
    );
}

// Lane-292's refusal (477 T153; `l7r-lane/attempts/lane-292-1.log`, 2026-12-07): the record gate's row, naming no change and no
// file, stops the runner; the push's process-idents row beside it names a file of a change (454 T17's `client.rs:25`), which
// attribution places - the stop line names that change, which the session read as placed nowhere.
#[test]
fn a_stop_on_a_pathless_row_names_the_change_a_row_beside_it_names() {
    let w = world("lane-unowned-beside");
    w.staged();
    let text = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: 4 unit(s) owed | translation-check:0018#wuhurec-wanchun-5  - a translated quotation is new or changed | (+13 more line(s)) | RECORD_CHECKS_OK=\"<why>\" every unit.
  push-checks: sync-with-main: a process ident's directory is incomplete (above) - it said: check-process-idents: a.txt:25: the setting WHOLE cites no process decision | (+1 more line(s)) | check-process-idents: 2 problem(s)
";
    w.filing(PART, text);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    let stop = step(&l).unwrap_err();
    assert!(
        stop.contains("a row naming no change of the batch (first-pass entry-gate.sh"),
        "{stop}"
    );
    assert!(
        stop.contains(" - beside it, first-pass push-checks: sync-with-main: a process ident's"),
        "{stop}"
    );
    assert!(
        stop.contains(&format!(
            " names the batch's {} (461 T01), routed to it once the row(s) naming no change clear - the runner stopped",
            &one[..10]
        )),
        "{stop}"
    );
    assert!(w.lane().iter().all(|x| x["event"] != "eject"));
}

// 468 T284: a preflight md-size red on a file two changes of the batch grew ends the batch as a file no change holds does, the
// owed line saying how many of its changes hold it - never routed to each of them as a refusal.
#[test]
fn an_md_size_row_on_a_file_two_changes_hold_ends_the_batch_naming_them() {
    let w = world("lane-unowned-md-size-shared");
    w.staged();
    let text = "md-size: docs/shared.md is 33,443 bytes, past its recorded 25,108: its tool does not roll over yet - build that roll-over now.\nGATE FAILED: preflight\n";
    w.filing(PART, text);
    w.on_develop("T01", "docs/shared.md", "a\n");
    w.on_develop("T02", "docs/shared.md", "a\nb\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(owed[0].contains("(docs/shared.md md-size)"), "{owed:?}");
    assert!(
        owed[0].contains("docs/shared.md is held by 2 of the batch's changes"),
        "{owed:?}"
    );
    assert!(w
        .lane()
        .iter()
        .all(|x| x["event"] != "eject" && x[crate::lines::STOPPED] != true));
}

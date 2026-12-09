//! The landing's first pass killed under a red review (464 T67), its own file to keep review.rs under the file-scale bar (464 T155).

use super::*;

/// The landing's first pass killed at a red reply's step (464 T67): no exit code - the runner stopped with the batch open, the first
/// pass named.
#[test]
fn a_first_pass_killed_under_a_red_review_stops_the_runner_naming_it() {
    let w = review_world_with("lane-snapshot-first-killed", "");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let kill =
        "\t@if [ -f \"$$(git rev-parse --git-common-dir)/kill\" ]; then kill -9 $$PPID; fi\n";
    let first = format!("ifdef L7R_LAND_FIRST_PASS\n{kill}");
    let makefile = makefile.replacen("ifdef L7R_LAND_FIRST_PASS\n", &first, 1);
    put(&w.clone, "Makefile", &makefile);
    git(&w.clone, &["commit", "-qam", "the first pass killed"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    std::fs::write(w.common.join("kill"), "").unwrap();
    let finding = format!(
        "FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n",
        &two[..10]
    );
    record(&w, "lane-1", &finding);
    let said = step(&l).unwrap_err();
    assert!(said.contains("make land's first pass ended with no exit code at attempt 1"));
    assert!(open(&w).open());
}

/// lane-63's first pass (2026-12-01, `lane-63-1.log`), its batch id the world's: its own review row beside a `push-checks` row red
/// in spec-lint alone, cut so it names no path.
const LANE_63: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  plan-gate.sh: GATE: a feature with ticked tasks has no current CLEAR plan review.\u{1b}[0m | lane batch lane-1 (tier-review-red) | batch lane-1 has tier review findings open (review f1 scope) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-1 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28) | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.\n  push-checks:  that measured it, or label it as a one-shot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)` | spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply). | audit-register: 77 entries well formed; the delta's 0 mechanism(s) each named by one | conflict-markers: none in 22343 tracked file(s) | record: builds cleanly (4426 page(s)) | money-candidates: 0 amount(s) owed a decision | glossary: in sync (2889 terms) | sync-with-main: spec-lint found something a review round would otherwise spend itself on (above) - feature 236, the GM: mistakes caught early and cheaply - it said: ot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)` | spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply).\n";

/// A FIRST-PASS REFUSAL A FIX-UP CAN FIX OWES IT (462 T627; batch lane-63, 2026-12-01: its first pass refused on spec-lint in
/// 358 T05's own research.md beside its open finding f99, a row naming no change, so the runner stopped twice and no fix-up was
/// owed - `make builder-next` printed no repair - for 89 minutes until the session's direct route): such a row joins the review's
/// units in the batch's ONE fix-up, its entry carrying the row whole for the brief; a second refusal so, the fix-up spent, stops
/// the runner as before.
#[test]
fn a_first_pass_refused_on_spec_lint_beside_a_red_review_owes_the_one_fix_up_its_row_whole() {
    let w = review_world_with("lane-snapshot-first-spec-lint", "");
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let finding = format!(
        "FINDING {} | scope | dependent: no | occurred: yes | taken out of order\nVERDICT: FINDINGS\n",
        &two[..10]
    );
    record(&w, "lane-1", &finding);
    std::fs::write(w.common.join("refuse"), LANE_63).unwrap();
    assert_eq!(step(&l), Ok(true), "{:?}", w.owed());
    let owed = w.owed();
    assert!(
        !owed.iter().any(|x| x.contains("the runner stopped")),
        "{owed:?}"
    );
    assert!(owed.last().unwrap().contains("KIND=fixup"), "{owed:?}");
    let units = of(&w, "fixup")[0]["units"].clone();
    let units: Vec<&str> = units
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(units.len(), 2, "{units:?}");
    assert!(units[0].starts_with("first-pass push-checks:"), "{units:?}");
    assert_eq!(units[1], "review f1 scope");
    assert!(of(&w, "eject").is_empty());
    assert!(of(&w, "push").is_empty());
    let entries = crate::repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["kind"], "fixup");
    let whole = entries[0]["refused"].as_str().unwrap_or_default();
    assert!(
        whole.starts_with("push-checks:  that measured it"),
        "{whole}"
    );
    assert!(
        whole.ends_with("mistakes caught early and cheaply)."),
        "{whole}"
    );
    assert!(open(&w).open());
}

/// lane-68's first pass (2026-12-01, `lane-68-1.log`), its batch id and spec paths the world's: the review gate red on two features'
/// specs the session filed with no review history, beside the batch's own review row.
const LANE_68: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  review-gate.sh: consistency, which a wrong spec passes), and record the verdict | in a \"## Review history\" section. | \u{1b}[1mreview-gate FAILED: specs/467-a/spec.md specs/468-b/spec.md\u{1b}[0m | If a case is genuinely exempt - a superseded spec, a mechanical sweep across every map - | set REVIEW_GATE_OK=\"<reason>\" so the reason ships with the push.\n  plan-gate.sh: h ticked tasks has no current CLEAR plan review.\u{1b}[0m | lane batch lane-1 (tier-review-red) | batch lane-1 has tier review findings open (review f1 scope; review f2 scope) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-1 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28) | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.\n";

/// A FIRST-PASS ROW ON FILES THE SESSION FILED ENDS THE BATCH, NAMING THEM (468 T11; batch lane-68, 2026-12-01: its first pass
/// refused in the review gate on eight specs the session filed, a row naming no change, so the runner stopped and owed nothing until
/// the session's direct route): the batch ends, nothing landed or ejected, ONE `owed` line naming each file, its owner and the
/// command - no stop; no batch forms again on the same snapshot; once the session's fix moves `develop`, the next snapshot forms.
#[test]
fn a_first_pass_refused_on_specs_the_session_filed_ends_the_batch_naming_them_and_the_next_snapshot_forms_on_the_fix(
) {
    let w = review_world_with("lane-snapshot-first-unowned", "");
    w.on_develop("T01", "a.txt", "a\n");
    let one = w.filing("specs/467-a/spec.md", "# 467\n");
    let other = w.filing("specs/468-b/spec.md", "# 468\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let finding = format!(
        "FINDING {0} | scope | dependent: no | occurred: no | the empty case\nFINDING {0} | scope | dependent: no | occurred: yes | taken out of order\nVERDICT: FINDINGS\n",
        &two[..10]
    );
    record(&w, "lane-1", &finding);
    std::fs::write(w.common.join("refuse"), LANE_68).unwrap();
    assert_eq!(step(&l), Ok(true), "{:?}", w.owed());
    let owed = w.owed();
    let last = owed.last().unwrap();
    assert!(
        !owed.iter().any(|x| x.contains("the runner stopped")),
        "{owed:?}"
    );
    assert!(w.lane().iter().all(|x| x[crate::wake::STOPPED] != true));
    for said in [
        "specs/467-a/spec.md",
        "specs/468-b/spec.md",
        &format!("the session's filing {}", &one[..10]),
        &format!("the session's filing {}", &other[..10]),
        "make file-staged MSG=",
        "develop's next snapshot",
        "lane-1-1.log",
    ] {
        assert!(last.contains(said), "{said}: {last}");
    }
    assert!(of(&w, "fixup").is_empty());
    assert!(of(&w, "eject").is_empty());
    assert!(of(&w, "push").is_empty());
    let landed = of(&w, "landed");
    assert_eq!(landed.len(), 1);
    assert_eq!(landed[0]["landed"], json!([]));
    assert!(log::batches(&w.lane()).pop().is_some_and(|b| !b.open()));
    // develop unmoved: no batch forms again on the snapshot it froze, its one `declines` line (477 T314) said
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before + 1);
    let why = w.lane().pop().unwrap()["why"].as_str().unwrap().to_owned();
    assert!(
        why.starts_with("a first-pass row on files no change holds"),
        "{why}"
    );
    // the session's fix moves develop: the next snapshot forms there, both changes in it
    std::fs::remove_file(w.common.join("refuse")).unwrap();
    // (another path: the fixture's filing makes one worktree a path)
    let fixed = w.filing("specs/467-a/reviews.md", "## Review history\n");
    assert_eq!(step(&l), Ok(true));
    let batches = of(&w, "batch");
    assert_eq!(batches.len(), 2);
    assert_eq!(batches[1]["batch"], "lane-2");
    assert_eq!(batches[1]["snapshot"], json!(fixed));
    assert_eq!(batches[1]["changes"].as_array().map(Vec::len), Some(2));
}

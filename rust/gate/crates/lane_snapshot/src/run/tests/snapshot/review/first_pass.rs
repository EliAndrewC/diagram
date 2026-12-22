// The landing's first pass killed under a red review (464 T67), its own file to keep review.rs under the file-scale bar (464 T155).

use super::*;

// The landing's first pass killed at a red reply's step (464 T67): no exit code - the runner stopped with the batch open, the first
// pass named.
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

// lane-63's first pass (2026-12-01, `lane-63-1.log`), its batch id the world's: its own review row beside a `push-checks` row red
// in spec-lint alone, cut so it names no path.
const LANE_63: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  plan-gate.sh: GATE: a feature with ticked tasks has no current CLEAR plan review.\u{1b}[0m | lane batch lane-1 (tier-review-red) | batch lane-1 has tier review findings open (review f1 scope) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-1 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28) | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.\n  push-checks:  that measured it, or label it as a one-shot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)` | spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply). | audit-register: 77 entries well formed; the delta's 0 mechanism(s) each named by one | conflict-markers: none in 22343 tracked file(s) | record: builds cleanly (4426 page(s)) | money-candidates: 0 amount(s) owed a decision | glossary: in sync (2889 terms) | sync-with-main: spec-lint found something a review round would otherwise spend itself on (above) - feature 236, the GM: mistakes caught early and cheaply - it said: ot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)` | spec-lint: 1 finding(s). Each is a thing a review round would otherwise spend itself on (feature 236, the GM: mistakes caught early and cheaply).\n";

// A FIRST-PASS REFUSAL A FIX-UP CAN FIX OWES IT (462 T627; batch lane-63, 2026-12-01: its first pass refused on spec-lint in
// 358 T05's own research.md beside its open finding f99, a row naming no change, so the runner stopped twice and no fix-up was
// owed - `make builder-next` printed no repair - for 89 minutes until the session's direct route): such a row joins the review's
// units in the batch's ONE fix-up, its entry carrying the row whole for the brief; a second refusal so, the fix-up spent, stops
// the runner as before.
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
    let entries = l7r_gate_lane_base::repairs::read(&w.common);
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

// 494 T74, red first: under a red review too a failing line in a file two changes wrote blames the one that wrote it last alone.
#[test]
fn a_failing_line_under_a_red_review_blames_the_change_that_last_wrote_its_file() {
    let w = review_world_with("lane-snapshot-first-last-wrote", "");
    w.on_develop("T01", "f/a.md", "1\n");
    let two = w.on_develop("T02", "f/a.md", "1\n2\n");
    let three = w.on_develop("T03", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let finding = format!(
        "FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n",
        &three[..10]
    );
    record(&w, "lane-1", &finding);
    let text = l7r_gate_lane_batch::run::bare::row("push-checks: f/a.md:2: found wrong");
    std::fs::write(w.common.join("refuse-T02"), text).unwrap();
    let _ = step(&l);
    let refused: Vec<Value> = of(&w, "eject")
        .iter()
        .filter(|x| x["why"] == "refusal")
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(refused, [json!(two)], "{:?}", w.lane());
}

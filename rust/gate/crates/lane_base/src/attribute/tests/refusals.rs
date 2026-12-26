// A gate's or a landing's refusal goes to the change that answers it: a guard message, an audit entry, a filing, an arbiter's fix.

use super::*;

// Two real wordings a gate named as unreviewed, and the third form, one whose review failed.
const LANE_42: &str = "\u{1b}[1m== hooks-test ==\u{1b}[0m\n\
GUARD MESSAGE NEW OR CHANGED, NOT REVIEWED: no-branch-hooks refuse, key 36ecfd27bbce1891, 642 characters, budget 1800 (a GUESS, suite_tools/messages.rs):\n\
  | BLOCKED (no-branch): the guard cannot read what `git update-ref --stdin` moves `staging` to, so cannot tell whether it\n\
  fix: make guard-messages BUNDLE=1, dispatch message-check on its unit, then record the verdict: make guard-messages KEY=36ecfd27bbce1891 VERDICT=PASS BY=\"<the agent's id>\"\n\
\n\
GUARD MESSAGE NEW OR CHANGED AND OVER BUDGET: no-branch-hooks notice, key 43140ba85aff3a84, 1901 characters, budget 900 (a GUESS, suite_tools/messages.rs):\n\
  | BLOCKED (no-branch): `git push origin HEAD:refs/heads/staging` pushes `staging`.\n\
GUARD MESSAGE FAILED ITS REVIEW: review-gate refuse, key 97006cc2c4e7d582, 715 characters, budget 1800 (a GUESS, suite_tools/messages.rs):\n\
  | BLOCKED (review-gate): ...\n\
guard-messages: 3 of 410 wordings owe a review or a cut (451 T170)\n\n\u{1b}[1mhooks-test FAILED: guard-messages\u{1b}[0m\n";

// A guard message the gate names is a unit, naming its change as its guard's suite does. Where no change holds the guard, its
// wordings are the base's and are placed on no change.
#[test]
fn a_guard_message_the_gate_names_is_a_unit_naming_the_change_that_carries_its_guard() {
    let read = reds(&[], SPAN, &at("/lane"), LANE_42);
    let named: Vec<&str> = read.iter().map(|r| r.unit.as_str()).collect();
    assert_eq!(
        named,
        [
            "guard-message 36ecfd27bbce1891 no-branch-hooks refuse: NEW OR CHANGED, NOT REVIEWED",
            "guard-message 43140ba85aff3a84 no-branch-hooks notice: NEW OR CHANGED AND OVER BUDGET",
            "guard-message 97006cc2c4e7d582 review-gate refuse: FAILED ITS REVIEW"
        ]
    );
    // a wording no review has ruled on rides to the fix-up, one pass's; one its review failed is its change's
    let rides: Vec<bool> = read.iter().map(Red::rides).collect();
    assert_eq!(rides, [true, true, false]);
    let one_pass: Vec<bool> = read.iter().map(Red::one_pass).collect();
    assert_eq!(one_pass, [true, true, false]);
    let changes = [
        change(&["rust/guard/src/guards/no_branch_hooks.rs"], &["T52"]),
        change(&["tests/hooks/test-review-gate.sh"], &["T53"]),
        change(&["specs/464/tasks.md"], &["T54"]),
    ];
    assert_eq!(
        attribute(&read, &changes),
        Verdict::Placed(vec![
            (0, vec![named[0].to_owned(), named[1].to_owned()]),
            (1, vec![named[2].to_owned()])
        ])
    );
    // no change of the set carries the guard
    let lane_42 = [change(&["rust/gate/crates/land_run/src/lib.rs"], &["T69"])];
    assert_eq!(attribute(&read[..1], &lane_42), Verdict::Unplaced);
    // a line of another form is no unit
    assert!(units(&[], "GUARD MESSAGE: nothing\nGUARD MESSAGE X: y z\n").is_empty());
}

// A real push-checks row: the audit register's refusal cut to its last 600 characters, the entry's skeleton with `covers: TRIES`
// and no path.
const LANE_42_AUDIT: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  push-checks: <the measurement that would show it costs more than it saves> | threshold: <the falsifier's number (GUESS where no record states one)> | cost: <where make task-time books its cost> | last-audited: <YYYY-MM-DD, or never> | cadence-days: <a whole number of days between audits> | covers: TRIES | --- | <the reasoning: why it exists, what was weighed> | audit-register: an optimization or procedure that costs time or tokens arrives with its measurement and its falsifier (451 T259, the GM 2026-11-25); `make audits` lists the register. A thing this misreads as one: AUDIT_ENTRY_OK=\"<reason>\" (recorded) | sync-with-main: a guard module, threshold, gate-chain make target or agent file this push adds has no audit entry, or an entry is malformed (above) - 451 T259; write the entry the lines above give (docs/process/audits/<slug>.md), or AUDIT_ENTRY_OK=\"<reason>\" (recorded)\nmake: *** [Makefile:729: land] Error 2\n";

// An audit-register row is routed to the change adding its item: a refusal that ends with the item's line names the file adding
// it, where one cut to a template names no path and so no change.
#[test]
fn an_audit_register_row_naming_its_file_routes_to_the_change_adding_it() {
    let changes = [
        change(
            &["rust/gate/crates/lane_batch/src/fixup_carry.rs"],
            &["T69"],
        ),
        change(&["specs/464/tasks.md"], &["T70"]),
    ];
    // the cut row: a template naming no change
    let r = reds(&[], SPAN, &at("/lane"), LANE_42_AUDIT);
    assert_eq!(r.len(), 1);
    assert!(matches!(refusal(&r, &changes), Refusal::Unnamed(rows) if rows.len() == 1));
    // the row as the refusal now ends: the item's line with its file
    let now = LANE_42_AUDIT.replace(
        " | sync-with-main:",
        " | audit-register: REFUSED - this delta adds a numeric constant `TRIES` (rust/gate/crates/lane_batch/src/fixup_carry.rs) that no entry under docs/process/audits/ names in a `covers:` line | sync-with-main:",
    );
    let r = reds(&[], SPAN, &at("/lane"), &now);
    assert!(
        matches!(refusal(&r, &changes), Refusal::Named(named) if named.len() == 1 && named[0].0 == 0)
    );
}

// A real first pass's rows, verbatim: a closing tick with no report.md and a claim owed its check with none in flight, both
// answered by a filing of the session's. The plan gate's row is the batch's own tier review's, dropped before the refusal is
// read.
const LANE_65: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  358:T15: tick: refused - this tick would close the feature, and:
      358-found-feature280-settlement-reviews-measured-fixed has no report.md - `make feature-report F=358 WRITE=1` writes it (FR-009)
  claims-gate.sh: a claim is owed a check and none is in flight - owed (code changed): rust/phases/src/field/polder.rs::ditches#a creek's mouth on the ring canal. Run `make claims-triage` / `make claims-bundle OWED=1`, dispatch the agent on its MANIFEST, record its reply (`make claims-triaged` / `make claims-checked`) - then run make land again
  plan-gate.sh: ATE: a feature with ticked tasks has no current CLEAR plan review.\u{1b}[0m | lane batch lane-65 (tier-review-red) | batch lane-65 has tier review findings open (review f102 prose) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH=lane-65 COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28) | The reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on | each one that narrows what was asked. If a case is genuinely exempt, set | PLAN_REVIEW_OK=\"<reason>\" so the reason ships with the push.
make: *** [Makefile:729: land] Error 2
";

// A refusal whose every row naming a change is a filing (the feature's report owed at its closing tick, a claim owed its check
// with none in flight) holds that change, the rows' commands named, and never ejects it. A closing tick owing anything else
// beside the report, a change another row also names, and a claims refusal a check cannot cure are routed to the change.
#[test]
fn a_refusal_a_filing_answers_holds_its_change_with_the_commands_named() {
    let batch = [
        change(
            &["rust/gate/crates/lane_base/src/attribute.rs"],
            &["462:T627"],
        ),
        change(
            &[
                "rust/phases/src/field/polder.rs",
                "specs/open/features/358-found-feature280-settlement-reviews-measured-fixed/tasks.md",
            ],
            &["358:T08", "358:T15"],
        ),
    ];
    let read = |out: &str| {
        let mut r = reds(&[], SPAN, &at("/lane"), out);
        assert!(drop_own_review_row(&mut r, "lane-65"));
        r
    };
    let r = read(LANE_65);
    assert_eq!(r.len(), 2);
    assert_eq!(
        refusal(&r, &batch),
        Refusal::Held {
            rows: vec![r[0].unit.clone(), r[1].unit.clone()],
            commands: [
                "make feature-report F=358 WRITE=1",
                "make claims-triage",
                "make claims-bundle OWED=1",
                "make claims-triaged",
                "make claims-checked",
            ]
            .map(str::to_owned)
            .to_vec(),
            waiting: vec![1],
        }
    );
    // a closing tick owing a carried measurement too is no filing: the change is routed with both rows
    let carried = LANE_65.replace(
        "writes it (FR-009)\n",
        "writes it (FR-009)\n      357's SC-002 is carried here and `k` is not in 358-x/measurements.json (FR-014)\n",
    );
    assert!(
        matches!(refusal(&read(&carried), &batch), Refusal::Named(n) if n.len() == 1 && n[0].0 == 1 && n[0].1.len() == 2)
    );
    // a change another row also names is routed with every row, the filing's among them
    let stub = LANE_65.replace(
        "  claims-gate.sh",
        "  358:T08: tick: refused - its plan section is a stub\n  claims-gate.sh",
    );
    assert!(
        matches!(refusal(&read(&stub), &batch), Refusal::Named(n) if n.len() == 1 && n[0].0 == 1 && n[0].1.len() == 3)
    );
    // a claims finding no check in flight can cure is no filing
    let cure = LANE_65.replace(
        "claims-gate.sh: a claim is owed a check and none is in flight",
        "claims-gate.sh refuses on a finding no check in flight can cure",
    );
    assert!(matches!(refusal(&read(&cure), &batch), Refusal::Named(n) if n[0].1.len() == 2));
}

// The heads of two real ticks' rows, refused while the round arbiter's tooling fix was open. A row of that kind is a refusal like
// any other, routed to the changes it names with its text whole.
const LANE_170: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  463:T151, 463:T150: tick: refused - the round arbiter's tooling fix is open - make it, with its test, in this feature before going on (feature 379
        ask:tier-463-T149-T153-T155-stuck: In the lane's correctness tier (rust/gate/crates/lane, its check attribute/eject path)
      made:     make arbiter-fix-done ID=\"<trigger>\" NOTE=\"<what was built>\" TEST=<its test under tests/> F=<feature> TICK=<the task>
  468:T153: tick: refused - the round arbiter's tooling fix is open - make it, with its test, in this feature before going on (feature 379
        ask:468-lane-169-stopped: The lane runner (rust/gate/crates/lane)
make: *** [Makefile:784: land] Error 2
";

#[test]
fn a_tick_refused_for_an_open_arbiter_fix_is_routed_to_its_changes_never_held() {
    let batch = [
        change(&["rust/a.rs"], &["470:T108"]),
        change(&["rust/b.rs"], &["463:T151"]),
        change(&["rust/c.rs"], &["463:T150"]),
        change(&["rust/d.rs"], &["468:T153"]),
    ];
    let r = reds(&[], SPAN, &at("/lane"), LANE_170);
    assert_eq!(r.len(), 2);
    let row = |i: usize| vec![r[i].row_text().unwrap_or_default().to_owned()];
    assert_eq!(
        refusal(&r, &batch),
        Refusal::Named(vec![(1, row(0)), (2, row(0)), (3, row(1))])
    );
}

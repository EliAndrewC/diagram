Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t15.md`
- `tasks/02-t16-to-t32.md`
- `tasks/03-t33-to-t49.md`
- `tasks/04-t50-to-t52.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T53 [kind: local/tooling] procedure close's findings() (rust/gate/crates/plan/src/plan/procedure/close.rs) reads a WORDS line quoting two passages ("a" and "b", as 490 T01's format run 1 wrote for remeasured) as one string, found in no bundle, so new_ground classes text an earlier run saw as new ground and make procedure-close and builder-brief's opening check pass it without the round arbiter: class each quoted passage alone
      research: rendering
- [ ] T55 [kind: mechanism/tooling] make builder-checks (Makefile) never runs the whole-tree source scans of rust/gate/crates/checks on a builder's delta unless CRATE= names that crate: 490 T51's hand-in changed the plan and task crates alone, and its regex split followed by .flatten() (rust/gate/crates/plan/src/plan/procedure/close.rs:217) was first refused by checks::documents::regex_scans at the correctness tier (check-3113, 2026-12-18, 1 of 527 tests), costing an ejection and repair r619 - run regex_scans over the delta's .rs files in builder-checks, as file-scale and comment-form run there
      research: rendering
- [ ] T75 [kind: local/tooling] rust/guard/shared/src/tree/unsure.rs over-reads a cd's failure through an if, a loop or a case (found by T73): 'cd <tree> && for f in a; do touch rel; done' and 'if ! cd <tree>; then exit 1; fi; touch rel' are placed where the shell stood too, so builder-confine refuses a safe write, against WHO_MAY_WRITE_WHERE.git_writes_placed ('a cd whose failure the command does not stop'); read a compound command's separators as its own, as T73 did a brace group's
      research: rendering
- [ ] T76 [kind: local/tooling] rust/guard/shared/src/tree/written.rs leaves out a directory a file tool names (found by T73): 'rm -r docs' or 'cp x docs/' in the coordinator's tree names no file, so coordinator_hooks.rs passes it, against COORDINATOR_ONLY_ORCHESTRATES.other_writes; builder-confine reads such a directory itself since T73 (builder_confine_hooks/stray.rs)
      research: rendering
- [ ] T78 [kind: local/tooling] WHO_MAY_WRITE_WHERE, the 2 DRIFTED claims of T03's second process-drift run (/diagram/.git/l7r-close-out/490-T03-drift2.md; ask:WHO_MAY_WRITE_WHERE-drift accepted T03's close with them filed here), both in one pass: (1) rust/guard/shared/src/tree/unsure.rs never clears `g.branches` when the branch closes, so after `cd X || { if y; then echo m; fi; exit 1; }` the next line is still placed where the shell stood and a safe write is refused, where why.md has only a branch or loop that may skip the stop leave the doubt - T73's text stands, the code is fixed, beside T75's over-reads; (2) the refusal of rust/guard/src/guards/builder_confine_hooks.rs gives the brief's `BUILDER_CONFINE_OK:` line for the Edit and Write tools alone, where the card and the code take it for the job's shell writes too - T73's card stands, the message is fixed. Red-first on (1)
      research: rendering
- [ ] T97 [kind: local/tooling] State the card rules of the suite cases T98's reader first reads: 1,082 (ident, case) pairs in 16 suites, 21 rows of docs/settings/tested-behaviors-baseline.jsonl (490 T98, 2026-12-19, its final reader; /diagram/.git/l7r-reports/490-T98.md), a suite or a few to a builder, split at its briefing; among them, by 490 T96's earlier count of 515: set-down 46 for BUILDER_SCHEDULING_POLICY and 46 for WAIT_BOUNDED_BY_PRODUCER, escalation 122, review-round 91 twice, static-runs 41, ledger 25, event-log 23, blocked-fetch 22, builder-stop 8 - each case's section citing its rule or listed untested_by_design with why, T98's baseline rows then taken out
      research: rendering
- [ ] GM review (make gm-reviewed F=490) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)

# 526-lane-builder-followups-16 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-24 -->
### T11 (promotion held on 2026-12-24 by a repair ejected though `develop` held it)

- **Approach**: in `rust/gate/crates/lane_tier/src/snapshot/waits.rs`, a later hand-in that was ejected still answers a dependent's
  wait where no `revert` line on `staging` names it and `develop` holds it (`Logs::stands`). Read in `lane.jsonl` and
  `builder-pool.log`, 2026-12-24: 97a933c358 ejected and reverted (r711); its repair 8ee807abfa handed in and taken by `develop`;
  8ee807abfa ejected at 16:43:49Z with no revert, "develop holds it"; at 16:52:59Z a hand-in built on 97a933c358 waits on r711; lifted by
  `make repair-moot C=` at 17:21:56Z.

### T11 Approach (checklist part A)

1. **The goal, in the world.** A hand-in waits only while the work it was built on is missing from the branch.
2. **The constraints.** An eject never reverts what `develop` holds (`land_carry/src/eject_revert/develop.rs`); a dependent is never
   charged for its dependency's absence (`waits.rs`'s head comment).
3. **Where each comes from.** O: the log lines above.
4. **Do they describe the world here?** Yes: the sequence is read from the live logs.
5. **The cause.** `later()` dropped every ejected hand-in, taking "ejected" for "taken out". That holds only where the eject made a
   revert; since an eject fixes on top what `develop` holds, an ejected change can stand.
6. **The exits.** Green: the new test, `a_repair_ejected_but_never_reverted_answers_once_develop_holds_it`, drives the tier through
   every case of the rule. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through
   `make arbiter-ask`.
7. **The rule.** Ejected and reverted: answers nothing, as before. Ejected, not reverted, `develop` lacks it: answers nothing, since a
   prefix short of it lacks the work; the snapshot before the dependent carries it to `develop`, or `unreverted.rs` holds the chain for
   its mend. Ejected, not reverted, on `develop`: answers. The two older conditions stay (the snapshot's tip holds the repair, X's revert
   does not).
8. **The other sites sharing the cause.** Every reader of a repair in `lane_tier` that drops an ejected one was read. `repaired` (same
   file), `carry.rs`'s `repair_after` and `unreverted.rs`'s `answer` look for a repair on the chain, `develop` exclusive, so one `develop`
   holds is never among them and they keep the plain test; `red/stands.rs` asks for a hand-in past the snapshot, `red/fixed.rs` for a
   mend of the red itself, which an ejected one is not. `first.rs` and `red.rs`'s charge ask through `waits.rs` and take the fix.
9. **The search smell.** None.
10. **The budget.** One landing.
11. **Before any fix.** `develop` stands still for every hand-in behind the wait until a person answers it by hand.

**Found and left?**

- Where a repair keyed `main r<n>` is itself ejected and mended by one keyed `main r<m>`, the second answers no dependent of the first
  change, which waits until `make repair-moot`. Not fixed here: another cause (the next repair is never looked up, whatever became of the
  first), and the bisection's `repaired` needs its own rule for it, while this task blocks. Filed as T27; lands before T12.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T30 (the round arbiter's accept in 524 T45's close-out orders these passages of why.md put right)

- **Approach**: documents alone, `docs/process/RESEARCH_CLAIMS_CHECKED/why.md`. (1) `every_decision_claimed` says that the push refuses a claim out of form, and names the fault of the code 526 T28 holds: `delta_form_problems` drops a malformed module-level claim, so the push passes it where each of the file's units still holds a claim. (2) `known_drift_recorded` says both sides of the accepted drift's case, cites the approved proposal that lists each drift naming its open task, and says no source gives a reason for asking the record of an accepted one. No rule changes.

### T30 Approach (checklist part A)

1. **The goal, in the world.** A reader of the page is told what the push does, and which boundary has no sourced reason.
2. **The constraints.** `docs/process/process-format.md`; no task id in why.md; the code is 526 T28's.
3. **Where each comes from.** O: the closing format verdict, `report.rs` `coverage` and `delta_form_problems`, `carry.rs` `known_drifts` and `gate`; G: 430's request, item 6, as he approved it.
4. **Do they describe the world here?** Yes: each function read in this tree, 2026-12-24.
5. **The order.** n/a.
6. **The exits.** Green: `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Both passages read against the code and the sources.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks two rules of the format check: `old_rules_kept` and `scope_and_reason`.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T30 Filing checklist (in place of the plan review)

1. **Every figure the line names.** no figures: two passages, each corrected in why.md
2. **The population and the share sampled.** no figures: both findings of the closing format run (524-T45-format-close.md in the git common dir's l7r-close-out) are named; read for the work: carry.rs known_drifts, report.rs delta_form_problems, and the sources history.md cites
3. **What it must run before.** nothing waits for it, and it waits for nothing
4. **What is left and where filed.** Nothing left.


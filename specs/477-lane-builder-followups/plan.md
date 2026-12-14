# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/04-t312-to-t319.md`
- `plan/10-t338.md`
- `plan/11-t340-to-t339.md`
- `plan/13-t344-to-t348.md`
- `plan/14-t349.md`
- `plan/18-t350-to-t355.md`
- `plan/21-t364-to-t369.md`
- `plan/24-t374-to-t378.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/34-t403-to-t406.md`
- `plan/41-t421-to-t425.md`
- `plan/46-t434.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/50-t450-to-t453.md`
- `plan/53-t456-to-t459.md`
- `plan/54-t460-to-t461.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
- `plan/58-t477.md`
- `plan/59-t479-to-t475.md`
- `plan/60-t459.md`
- `plan/61-t461-to-t440.md`
- `plan/62-t464-to-t480.md`
- `plan/63-t453-to-t482.md`
- `plan/64-t484-to-t486.md`
- `plan/65-t487-to-t491.md`
- `plan/66-t483.md`
- `plan/67-t485-to-t492.md`
- `plan/68-t493.md`
- `plan/69-t496-to-t499.md`
- `plan/70-t500-to-t476.md`
- `plan/71-t495-to-t501.md`
- `plan/72-t503-to-t502.md`
- `plan/73-t494.md`
- `plan/74-t504-to-t507.md`
- `plan/75-t506-to-t508.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T509 (the stall watchdog marked a headless builder's stall on the GM's own pane, %0, for 4h38m)

- **Approach**: two halves, each red first. (1) `rust/guard/src/guards/stall_watchdog_hooks/pass.rs`: a registry entry whose
  `entrypoint` starts `sdk` (`claude -p`, the SDK) is `headless`; its `tmux` names the pane it was started from, never its own,
  so `host_pane` neither reads it as the session's own pane nor offers it as a host's (`with_pane`). Such a session falls to the
  host rules alone (its dispatcher's pane by `L7R_DISPATCHER`, a parker's, an interactive session of its tree), and with none
  holding, as for 59455a97, its stall is logged `no tab, logged only; resume: ...`, never marked and never nudged. Measured
  2026-12-13 by reading `~/.claude/sessions/*.json`: the live runner-started builder `b5-c0` (pid 2797118) reads
  `"entrypoint":"sdk-cli"`, `"tmux":"0:@0.%0"`, `"agent":"builder"` - the same `%0` as the GM's interactive session
  (`"entrypoint":"cli"`). (2) `rust/gate/crates/lane/src/dispatch/run.rs`: the run list's sweep first ends each run-list builder
  that still lives and whose report file is written (or whose output holds its final message, `reap::ran_out`), past the reap's
  grace (`LANE_AGENT_REAP_S`, 900 s, a GUESS knob) after the later of that write and its output's, by `reap::Sweep::end` (TERM to its group and
  tree, KILL 60 s on), its `reap` moves keyed by its output file (`outlived`); `ended` then reads its end as before and its line
  adds `its process outlived its report and the runner ended it`. `reap::written` is made `pub(crate)` for it.
- Red first, the old code: `make rust-test CRATE=rust/guard ONLY=guards::stall_watchdog_hooks::pass` 22 passed, 1 failed
  (`a_headless_session_is_never_marked_on_the_pane_it_inherited`: `host_pane` gave `("%0", true)`); `make rust-test
  CRATE=rust/gate/crates/lane ONLY=dispatch::run` (with `outlived` a stub returning nothing, the old behavior) 18 passed, 1
  failed (`a_run_builder_that_outlives_its_report_is_ended_and_its_end_says_so`). Green after: `make builder-checks
  CRATE="rust/guard rust/gate/crates/lane"` clean (guard 1,088 passed; lane 1,131 passed); `make guard-messages
  SUITE=stall-watchdog-hooks` green, no message changed. The lane test signals only the stand-ins it started (fix.md, 468 T190).

### T509 Approach (checklist part A)

1. **The goal, in the world.** The GM's own tab is retitled only for his own session's stall; a headless builder's stall is
   logged with its resume command; a runner-started builder that has written its report is gone within the grace, its tree
   free and its end said on the lane's line.
2. **The constraints.** Feature 295's FR-005c and plan D6 (a stall lands on the session's own pane, else its host's; typing only
   into its own); 477 T05, T12 (the reap: grace, TERM then KILL, one `reap` move a signal); 477 T416 (the run list's end read from
   its report); fix.md 468 T190 (signals only to a test's own children).
3. **Where each comes from.** G: the task line (the coordinator's record of the GM's tab reading `STALLED 4h38m - b1-db`); O: the
   registry entries read 2026-12-13; R: none (tooling).
4. **Do they describe the world here?** Yes: the registry entry of a live runner-started builder carries the inherited `%0`
   with `entrypoint` `sdk-cli`, measured 2026-12-13 (a read of `~/.claude/sessions/*.json`); the run list's `DISPATCHED` move already holds the pid, marker, output and report path the reap
   needs.
5. **The order.** None: both halves stand alone.
6. **The exits.** Green: the two red-first tests pass with the crates' suites. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first tests above, and `make builder-checks` over both crates.
10. **Before moving a constant.** n/a: the reap's grace is reused, not moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The GM saw his own tab retitled `STALLED 4h38m - b1-db` for a session that was not his; a builder held
    its pool tree 4 h 46 min after its work ended, observed 2026-12-13, method: the task line's record of session 59455a97. After it, his tab is untouched and the tree is freed within the reap's grace (`LANE_AGENT_REAP_S`, a GUESS knob of 15 minutes).

Decision (not dictated by the task line): a headless session is still marked on a host's pane where a host rule holds (its
dispatcher's, by `L7R_DISPATCHER`; a parker's; an interactive session of its tree) - that is FR-005c's design (feature 295, plan D6), and the task line's words, never marked on another's pane, are read as the inherited pane, the one the defect showed;
what a host rule finds is a session the stalled one works for, not a pane it merely started under.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T510 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T510 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T511 (the round arbiter's ruling ask:lane-465-stale, 2026-12-14: lane-465 stopped all 3 attempts on a plan-gate row naming no change of the batch while develop had moved past its snapshot, ended by hand; lane-444 the same, 11.5 minutes observed 2026-12-13, method: its lane log's batch and landed lines)

- **Approach**: `unowned.rs`'s `read` stopped the runner "as before" on rows naming no change and no file of the batch whenever 477 T151's wait on develop did not take them - and T151 passes over a refusal with a row beside naming a change of the batch (lane-465's 483 T59 tick row on 485 T20 and T18), so each resume ran the frozen snapshot again into the same stop (lane log lines of lane-465, attempts 1-3, read 2026-12-13). New `runner/run/unowned/past.rs`: on that stop, for a snapshot batch (no shared md-size row, and no bisection prefix - see the decision below), where `develop`'s tip is not the snapshot and the snapshot is its ancestor (`git merge-base --is-ancestor`), the batch ends as `make lane-end` would - nothing landed or ejected, `Attempt::Unowned` with the end line, so `snapshot.rs` writes the `landed` line and one `owed` line; `landed.rs`'s `ended_batch` marks it `info` by its `PAST` words, so no wake - and a `reformed` line (`past: true`) names the rows, the frozen snapshot and develop's tip. ONCE: a batch `develop::rebuilt` reads as the re-form of the one before (its `reformed` line, T151's own guard, now `pub(super)`) is the session's stop as before, as the ruling's "a new make arbiter-ask, not another lane-end" asks.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T511 Approach (checklist part A)

1. **The goal, in the world.** A snapshot batch stopped on a row naming none of its changes, once develop holds newer work, ends by itself and its changes re-form on develop's tip - no arbiter ask, no hand `make lane-end`.
2. **The constraints.** The task line (477 T511); the ruling ask:lane-465-stale (its `tooling_fix` and its `what`: one end per stale stop, a second stop of the re-formed batch the session's); 477 T151 (the develop wait, untouched where it takes the refusal; its `reformed` event and `rebuilt` guard reused); 468 T284 (a shared md-size row stays the session's stop); `make lane-end`'s end form (`landed.rs`'s `landed_line`, nothing landed or ejected).
3. **Where each comes from.** G: the task line; R: the ruling in 477's arbiter.jsonl; O: lane-465's lines in `l7r-lane/lane.jsonl` (3 `run` and 3 stopped `owed` lines, 2026-12-13T23:57Z to 2026-12-14T00:19Z).
4. **Do they describe the world here?** Yes: the red-first test builds lane-465's refusal (the plan gate's pathless row and a row beside naming the batch's change) and reproduced its attempt-2 stop on the old code (measured 2026-12-13, `make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests::snapshot::stale"`: 1 failed, 1 passed - the control).
5. **The order.** After 477 T151 and T153 (landed); before nothing.
6. **The exits.** Green: `runner::run::tests::snapshot` 166 of 166 (measured 2026-12-13, `make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests::snapshot"`) and `make builder-checks CRATE="rust/gate/crates/lane"`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none: the stop has one writer for a snapshot batch (`unowned::read`'s pathless branch); `run.rs`'s origin batches never carry a snapshot.
8. **The budget.** One landing.
9. **Done, measured.** `stale.rs`: the stop with develop at the snapshot stands; develop moved, the next attempt ends the batch (landed empty, one info owed line naming the plan-gate row and develop's newer commit, one `reformed` line); the re-formed batch stopped the same way after develop moves again stops as before, one `reformed` line in all (measured 2026-12-13, 2 of 2 green). T151's `a_row_beside_naming_a_batch_change_is_refused_as_today_with_no_wait_on_develop` pinned the old resume-stops tail with develop moved; its tail now reads the end (no wait, no re-check pass, `reformed` `past`).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding it breaks: lane-444 and lane-465 each held every waiting hand-in behind an arbiter ask and a hand lane-end (lane-444 11.5 minutes observed 2026-12-13, method: the lane log's batch line at 11:18:04Z and landed line at 11:29:35Z; lane-465 43 changes held, observed 2026-12-13, method: the `set` of its `run` lines in the lane log).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

A DECISION (the record silent): the end runs only on the stop that stays the session's (a row beside naming a change of the batch, `beside` non-empty); T151's own wait still takes a refusal with no row beside, since its re-check on develop's tip answers more cheaply than a whole re-formed batch. A DECISION: a bisection prefix's stop is left as it is, for it cannot be one an old snapshot caused. A snapshot batch is bisected only from `Attempt::Red` (`snapshot.rs`'s `Attempt::Red` arm, `red::bisect`), a red gate after a first pass the whole snapshot passed; a first-pass refusal of the whole is `Refused`, `Held` or `Unowned`, never bisected. So the same frozen snapshot, of the same age, already passed the first pass whole, and a prefix refused on a row naming no change is refused by its cut (a later commit of the batch holding the answer, 465 T16's `spec_taken::fixed_later`), not by develop's newer work, and `red::bisect` reads a prefix's refusal as no red prefix (464 T12: "the whole snapshot passed its first pass"). Ending the batch there would discard a bisection that is finding a real red.

A DECISION: "moved past" is develop's tip a strict descendant of the snapshot, so a develop reset elsewhere never ends a batch.


### T512 (488's pass copies, committed by a spec cycle on 2026-12-13, kept three British spellings in our own prose; lane-467's preflight `make quick` failed on them, its bisection ending on 483 T59 and landing nothing; 33ed389713 and 27f42b8f4c corrected them by hand)

- **Approach**: the guard that already reads every `spec-amend` and `spec-cycle` commit, `rust/guard/src/guards/spec_commit_hooks.rs` (467 T32, its own-paths rule), reads a commit whose paths are its own once more, in a new module `spec_commit_hooks/style.rs`: the lines it adds (`git diff -U0` against `HEAD`, or the index for a commit with no pathspec and no `-a`) are searched for the house-style table's words, and a word outside a quotation is refused, each named `path:line: word -> house form`. Only a quotation keeps another's spelling: the spans are read by a new public `house_style_hooks::british_outside_quotes` (`rust/guard/shared`), the spans `checks/house_style_delta.rs` holds (code span, 「」, 『』, curly quotes, `<q>`, `<blockquote>`, a `SOURCE: GM NOTES` block, a one-line straight quote in a prose file). The GM's `request.md` and its parts are never read. `SPEC_COMMIT_OK="<reason>"` escapes, as for the paths. `spec-amend.md` step 4 names the check. Red-first: the Rust test `a_spec_agent_commit_of_a_british_spelling_outside_a_quotation_is_refused`, 1 of 1 failed on the old guard (observed 2026-12-13, method: `make rust-test CRATE=rust/guard ONLY=` on the test before the guard change); the suite `test-spec-commit-hooks.sh` gains 3 cases (observed 2026-12-13, method: counted in its T512 block); the refusal's wording PASS from `message-check` (round 2, after its brevity cuts).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the commit's style check | the Rust test and the suite's T512 cases | n/a (a guard, no map) | none | `SPEC_COMMIT_OK` |

### T512 Approach (checklist part A)

1. **The goal, in the world.** A spec agent's commit never carries a British spelling of its own prose onto a lane, so `make quick` never fails a preflight on one.
2. **The constraints.** The house style (American spellings; a quotation keeps its own); the GM's request.md is never corrected; 467 T32's own-paths rule stands first.
3. **Where each comes from.** G: the house style (CLAUDE.md, "both stop at a quotation"); O: lane-467's failed preflight and the two hand fixes 33ed389713, 27f42b8f4c.
4. **Do they describe the world here?** The 488 pass notes' words (`neighbours`, `catalogue`, `catalogued`) were outside any quotation, which the delta check refused measured 2026-12-13 (`git show 33ed389713 27f42b8f4c`); the new check refuses the same shape (the test's first case is that pass note's line).
5. **The order.** After the own-paths check: a commit carrying a stray path is refused for that first.
6. **The exits.** Green: the Rust test, the crate tests and the suite green, the message PASS. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard rust/guard/shared"` green (1,093 and 1,255 tests, observed 2026-12-13, method: its `test result` lines), `make guard-messages SUITE=spec-commit-hooks` green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: a lane's preflight red, nothing landed, on text a spec cycle wrote; after it, the cycle's commit is refused naming each word.

**Found and left?** none. The delta check's two other holds - a line the base already held and the middle of a proper name - are not taken: the task line says only text inside quotation marks keeps another's spelling, so a name that keeps one is quoted, or escaped with its reason.

**Performance work?** no.

**Decided by a measurement?** no.


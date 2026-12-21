# Implementation Plan: feature 497

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
- `plan/03-t06-to-t09.md`
- `plan/04-t10.md`
- `plan/05-t13-to-t15.md`
- `plan/06-t16-to-t17.md`
- `plan/07-t18-to-t21.md`
- `plan/08-t23-to-t26.md`
- `plan/09-t27-to-t34.md`
- `plan/10-t35.md`
- `plan/11-t36-to-t33.md`
- `plan/13-t41-to-t44.md`
- `plan/14-t39-to-t45.md`
- `plan/15-t46-to-t48.md`
- `plan/16-t52-to-t53.md`
- `plan/17-t54-to-t50.md`
- `plan/18-t55-to-t58.md`
- `plan/19-t60-to-t09.md`
- `plan/20-t56-to-t64.md`
- `plan/21-t65-to-t67.md`
- `plan/22-t68-to-t71.md`
- `plan/23-t72-to-t73.md`
- `plan/24-t75-to-t78.md`
- `plan/25-t79-to-t80.md`
- `plan/28-t87-to-t88.md`
- `plan/30-t92-to-t94.md`
- `plan/31-t97-to-t99.md`
- `plan/32-t26.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T92 to T92 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->

### T59 (lane-621: 496 T12 handed in owing impl-drift on 2 claims, said only in its report, and the batch's first attempt met them at claims-gate.sh after 14.3 minutes with 11 changes in it, observed 2026-12-20, method: lane.jsonl lines 37502-37537)

- **Approach**: one reading of what a change still owes - `l7r_gate_claims::claims::owed_in(root, files)` (`claims/src/claims/owed_in.rs`): the claims gate's own owed reading (`index::owed` over the rows now, the index and the page store a landing reads, as `carry::classified` asks it), narrowed to the claims the files bear on - the claim's unit file (the way the lane's attribution places a gate's `owed (<why>): <key>` row) or a question page its check reads (`bundle::read_pages`: its cited pages and those their pointers reach), each claim returned with the files it is owed through. Its callers, observed 2026-12-20, method: the edits below, are two. (1) The hand-in (`land_hand_in/src/hand_in/claims_owed.rs`, called from `committed.rs`'s keep step): the commit's files against its base read before the keep releases the tree; once the keep holds, ONE `owed` line of the lane's log, no `info` (so `make lane-wait` and the prompt hook show it at once, as a repair's), naming the change, its claims and the round's commands, and a NOTICE to the builder - never a refusal, the round being the session's. (2) The snapshot batch (`lane_batch/src/run/snapshot/claims_owed.rs`): before the gate, after the pending-fix hold (`pending.rs`, 477 T196) and through the same `held_out`, each change an owed claim bears on is held out unless a claims check in flight judges that claim (`claims::in_flight_keys`: the keys each live bundle of `claims_flight.live` names, impl-drift's `units.json` or claims-triage's `triage.json`), the round's commands its hold's, its rows in `<id>.claims-<k>.log`; it stays on `staging` and `develop` for the next snapshot. `make claims-owed` over the whole tree took 1.65 s warm and 5.16 s cold, measured 2026-12-20 (`/usr/bin/time` in tree b3), so one reading at a hand-in and one at a batch's attempt cost seconds against the 14.3-minute attempt, observed 2026-12-20, method: lane.jsonl line 37509.
- `committed` past the function-length bar (107 lines with the keep's new lines, measured 2026-12-20 (`make builder-checks`' fn-length)) split by its steps (497 T37): `unmarked` (the markers), `written` (the records before the first pass), `first_asked`, `made` (stage, tick, commit), `kept` (the notices and the keep), the swap left in `committed`.
- Decisions:
  - A claim a check in flight judges does not hold its change: the gate waits for that check (`land_run`'s `claims_wait.rs`), which may record it, and holding the change would hold out the very change the round is answering. A claim no check in flight judges holds its change though other checks are in flight: the gate's `wait_for_claims` loops until its deadline while any check is in flight and then refuses with the claim still owed, so the attempt is spent at the gate (read from `claims_wait.rs`, 2026-12-20). A bundle whose claim keys cannot be read covers no claim, so an owed claim no readable bundle names still holds its change - holding it costs one snapshot's wait at most, where letting it through spends the attempt.
  - A claim is a change's by its unit file or by a question page its check reads that the change edited, at the hand-in and at the batch alike, so a claim owed because its page moved reaches the session and the hold too.
  - The owed claims are read once a batch attempt, over every change's files together, then split by change: one reading, not one per change.
  - The hand-in's owed line is written only after its keep holds, so a hand-in that fails writes no line saying it was handed in; a line that cannot be written is said in the notice, the builder asked to name the claims in FOR THE SESSION.
  - A line names 3 claims and counts the rest (`NAMED`, a GUESS knob) so the owed line stays one line.
- Tests with the code: `owed_in/tests.rs` (a claim whose code moved owed to its file's change alone; one whose page moved owed to the change that edited the page; specs alone and a tree with no engine owe nothing; the checks in flight cover the keys their bundles name, a bundle whose keys cannot be read none), `snapshot/claims_owed/tests.rs` (lane-621's world: T12 held, the change beside it not; every change an owed claim bears on held, by its file or its page; a claim a check in flight judges holds nothing while one no check judges still holds; the owed reading asked once), `snapshot/tests.rs` (the pending fix holds first; a claims hold's file and commands), `hand_in/claims_owed/tests.rs` (one owed line, no `info`, its fields and words; nothing owed writes nothing; an unwritable line said) and the flow case `lane/src/flow/tests/claims_owed.rs` (486 T17): the real hand-in of an engine file with a new claim says the notice and writes the line `take_unread_split` reads as owing an action; the lane's candidate holds the change out; the round recorded (`claims bundle`, `claims record`), nothing is held. The bug was seen happening (lane-621's run and held-out lines, `lane.jsonl` 37509-37537), so no red-first run.

### T59 Approach (checklist part A)

1. **The goal, in the world.** A hand-in owing a claims check reaches the session as a lane owed line the moment it is handed in, and a lane batch never spends an attempt to meet those claims at its gate: the change is passed over before the gate while they stay owed, the rest landing.
2. **The constraints.** The task line; the STOP POINT (a builder dispatches no claims round, so the hand-in tells, never refuses); `CLAIMS_REFUSAL_ROUTED_EARLY` (`claims_wait.rs`: no wait cures an owed claim with none in flight); 468 T176's hold-out (held changes and those built on them, the rest run); 486 T17's flow test.
3. **Where each comes from.** O: lane-621's `run`, `held-out` and `owed` lines (`lane.jsonl` 37502-37537) and 496 T12's report (`l7r-reports/496-T12.md`, its CLAIMS and FOR THE SESSION lines); R: the task line; O: the claims-owed timing above.
4. **Do they describe the world here?** Yes: lane-621's first attempt's red is `first-pass claims-gate.sh: a claim is owed a check and none is in flight - owed (code changed): rust/phases/src/field/landuse.rs::o...`, and 496 T12's commit holds both units' files.
5. **The order.** After 497 T62 (the hold-out keeps the filings before the held change), which this hold reuses; before nothing.
6. **The exits.** Green: the first tier's checks of claims, lane_batch, land_hand_in and lane, the flow case among them. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The flow case: hand-in notice and owed line, the candidate's hold, and no hold after the round is recorded.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it answers: a batch refused at its gate for claims known owed at the hand-in (lane-621), and the session told only through a report it may put off.

**Found and left?** none.

**Performance work?** no - a wrong outcome (a known owed claim met only at the gate, a whole batch's attempt spent on it), not a speed task; it saves that attempt.

**Decided by a measurement?** no.


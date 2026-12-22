<!-- plan-archive: T01 to T02 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t03-to-t06.md`
- `plan/02-t08-to-t10.md`
- `plan/03-t16-to-t17.md`
- `plan/04-t18-to-t19.md`
- `plan/05-t33-to-t36.md`
- `plan/06-t38-to-t41.md`
- `plan/07-t42-to-t39.md`
- `plan/08-t43-to-t46.md`
- `plan/09-t47-to-t51.md`
- `plan/10-t52-to-t58.md`
- `plan/12-t62-to-t65.md`
- `plan/13-t73.md`
- `plan/13-t65-to-t68.md`
- `plan/14-t68-to-t76.md`
- `plan/15-t77-to-t79.md`
- `plan/16-t80-to-t82.md`
- `plan/17-t82-to-t83.md`
- `plan/18-t69-to-t75.md`
- `plan/19-t70-to-t74.md`
- `plan/20-t84-to-t86.md`
- `plan/21-t87-to-t88.md`
- `plan/22-t89-to-t92.md`
- `plan/23-t90-to-t93.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T97 to T97 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
### T99 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T99 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T94 to T94 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->

### T97 (500 T60 and T61's rows for one ledger part, merged past the size bar, stopped the next filing)

- **Cause, the size bar**: the ledger's append keeps a part within 20,000 bytes in its own tree, and the merge of two trees' appends
  (`carry/ledger.rs`, `merged`) wrote one part and never rolled over, so the class is every merge, not that part: 9 of the ledger's parts
  stood past the bar in this tree (`docs/records/review-ledger/*.md`, measured 2026-12-22 (`wc -c`)), the largest 26,281 bytes.
- **Built**: `folder::roll` (`rust/guard/shared/records/src/ledger/folder.rs`, beside `append`) moves a part's newest rows past the bar
  to the month's last part or a new one, written there before they leave the first. `carry::ledger::rolled` stages it, asked at two
  places: the end of the carry's conflict rules (`resolve_parts`: a pick, a hand-in, a filing's replay, the taking of main), and the
  filing's one writer (`file_staged/settled.rs`) for a part a pull's merge brought past the bar in the clone.
- **Decided: a pull's driver rolls nothing.** Git gives a merge driver one path to write (`%A`), so a second part it wrote would be in no
  commit; the pulled part keeps md-size's one-time allowance (`MERGED`) until the clone's next filing rolls it over.
- **Decided: a part both sides started is merged by row.** Rolling makes two trees starting one next part common, and with no base the
  row rule did not apply; their shared opening is now read as the base, so a row both hold is kept once.
- **Decided: the replay's dropped-change check leaves out a ledger part a rule wrote** (`replay.rs`, `dropped`): the clone's own new part
  takes the rolled rows, so its text is rightly not the clone's.
- **Left as they stand**: the 9 parts past the bar already. The next merge or filing that changes one rolls it over.
- **Cause, the folded task (claims bundles)**: every claims verb with no `OUT=` wrote to one directory for all trees and removed it whole
  first. `commands.rs`'s `default_out` names the tree in it, for every caller of the claims crate: `claims-<slug>`, `claims-triage`,
  `process-triage`, `process-claims`. The path is printed and the close-out workflow reads it from there, so no reader names the old one.
- **Tests**: `file_staged/tests/ledger.rs` (two trees' rows for one part, a third filing on both parts and `check md-size` after it; a clone
  that started the next part; a pull's part), `folder/tests.rs`, `carry/ledger/tests.rs`, `process/tests.rs` (two trees' default bundles).
  The fault was seen on 500 T60 and T61, so no run on the old code is owed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T97 Approach (checklist part A)

1. **The goal, in the world.** Two close-outs file their ledger rows and neither is stopped or moved by hand; one tree's claims bundle never deletes another's.
2. **The constraints.** Every ledger part within the size bar (484 FR-009); a row kept once by a merge (461 T149); one writer onto `staging` rolls over (477 T588).
3. **Where each comes from.** G: the bar (484 request.md, "The size bar"); O: 21,533 bytes merged and 9 parts past the bar here (observed 2026-12-22, method: the task line, and `wc -c` of the parts).
4. **Do they describe the world here?** Yes: the parts' sizes read by `wc -c`, 2026-12-22; the two writers read in the code.
5. **The order.** The roll-over beside the append, then its callers, then the bundles' directory.
6. **The exits.** Green: `file_staged/tests/ledger.rs` and `two_trees_default_bundles_never_share_a_directory`.. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Both trees' rows stand once each, every part within the bar, and a third filing and `check md-size` pass.
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks `check md-size`, which refused the next filing, and deleted a recorded triage reply (500 T61).

**Found and left?**
- Found by reading, never seen to lose a file: the arbiter's and the modal checks' batch bundles (`arbiter-batch`, `modal-batch-<check>`) are one directory for every tree too, and the question, key and intro bundles one a subject; a second tree's can delete the one a check is reading. Not fixed here: the ledger's readers take the subject from those paths, so the names cannot take the tree without changing four readers. `make task-add` refused it in 500 and in 501 (each at its 99th task, TASK_CAP), so it is handed to the session in the report to file.

**Performance work?** no

**Decided by a measurement?** no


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
- `plan/15-t352.md`
- `plan/18-t350-to-t355.md`
- `plan/19-t356.md`
- `plan/21-t364-to-t369.md`
- `plan/22-t370-to-t372.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T374 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T374 Approach (checklist part A)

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

### T375 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T375 Approach (checklist part A)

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

### T377 (T371 left: the readers' log-derived facts, recomputed from the kept lines each Stop)

- **Approach**: a reader's facts are folded over a log's appended lines by `lane_log::kept::folded`
  (`rust/guard/shared/src/lane_log/kept.rs`): the state a fold makes of the log's lines holding a token, kept at
  `<common>/l7r-cache/fold-<log>-<name>-<stamp>.json` with the log's device and inode, the offset folded to and the hash of the
  bytes before it (T371's `TAIL`), each reading folding only the complete lines appended since. A rewrite, a torn or foreign state
  (its `name` carries the state's version) is folded afresh; an unended last line is folded into the state returned and never
  kept. The pool's hand-ins are the first fact folded: `lane_log::DoneLines` keeps each `done` line a hand-in's or a repair's with
  the kind its builder was briefed as, the briefs folded line by line, and `hand_ins`/`hand_ins_and_fix_ups` are its two readings
  (over a whole log they fold it whole, the same code). `Reading::done_lines` serves it to the rules' hand-ins, the ranking's reads
  (`Reads::hand_ins`, `Reads::fix_ups`), the owed tick (`on_main::read_from` takes them) and the remembered states
  (`remember::HandIns`). `POOL_READ` drops `take`, `make`, `adopt` and `brief` (T356's `POOL_RULES` retired): no reader of a
  reading parses those lines now.
- **Decision (a deviation from the task line, its rest filed)**: this task folds the pool's hand-ins and the lines read for their
  kinds alone, and not the lane's facts (batches, `Mentions`, ejects by repair, take-mains, spans) or the pool's other done-line
  readers (`Reads::answered`, `Reads::dones`, `open_in`'s done lines). Those readers take `serde_json::Value` lines through a
  dozen helpers (`open_in` alone passes them to `fixup`, `tasks_of`, `by_repair`, `done_of`), and their kept lines are parsed for
  the rules too, so the parse goes only when every reader of a log folds. Filed as T378 with their after-figures. The fold itself
  is the mechanism each of them takes. Measured 2026-12-10 (callgrind, the sandbox free-tree Stop warm, T371's method):
  `lane_log::objects` 230M to 183M, `done_lines` 55M gone (the fold 11M and its two readings 9M), `on_main::read_from` 100M to 69M,
  `lines_kept` 62M to 48M.
- **Decision**: the fold's state is serde JSON of typed values, not a line index: a typed read of ~2,250 hand-ins (11M) costs a
  fraction of parsing their lines into `Value`s, and a state of another shape fails to parse and is folded afresh.
- **Decision**: the folded hand-ins keep every qualifying `done` line and choose one a commit at the reading, each reading's own
  way: `hand_ins` keeps a commit's first hand-in line and `hand_ins_and_fix_ups` its first hand-in or repair line. A fold that
  deduplicated would answer one of the two wrongly.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the pool's hand-ins folded by its growth, its brief lines parsed by none | `lane_wake::stop_tests::a_reading_folds_the_hand_ins_and_parses_no_brief_line` (red: 3 pool lines parsed where 1 is right) | n/a | n/a | the log folded afresh, when the state is foreign or the log rewritten |
| the fold over the appended lines | `kept::tests::a_fold_folds_only_what_was_appended`, `a_rewrite_or_a_torn_state_is_folded_afresh` (new function, not run red) | n/a | n/a | none |

### T377 Approach (checklist part A)

1. **The goal, in the world.** The coordinator's free-tree Stop folds the pool's hand-ins over only what was appended since the
   last Stop and parses none of the lines read only for them, with the same answers.
2. **The constraints.** The rules' and the ranking's answers unchanged; logs append-only (a rewrite folded afresh); 100% line
   coverage of the new code.
3. **Where each comes from.** G: the GM's ask for an index consulted for what is new since the last time (477#1, 2026-12-10).
   O: T371's after-figures and this task's callgrind profile.
4. **Do they describe the world here?** Measured on the live pool log (2026-12-10, `grep -o` of each event): of its 7,291 kept
   lines, 2,490 `take` and 2,410 `brief` lines were read for the kinds alone; 2,244 `done` and 142 `moot` lines remain read.
5. **The order.** After T371 (its kept index and `TAIL`); before T378, T373, T374 and T375.
6. **The exits.** Green: the callgrind drop with identical answers, measured. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** Measured 2026-12-10 (callgrind instructions, one run a cell), `l7r-guard --only pool-idle-hooks Stop` in
   T371's sandbox copy of the common directory, the coordinator transcript's last 30 MB; T371's binary against this task's (its
   base 433c6a9c21 with the change), the Stop's answer identical but for its minute count (all figures below measured 2026-12-10 by that method):

   | reader | T371 (warm) | T377 (warm) |
   |---|---|---|
   | the free-tree Stop | 1,857M | 1,751M (1,866M the first fold, once) |
   | `lane_log::objects` | 230M | 183M |
   | `lane_log::done_lines` | 55M | gone; `kept::folded` 11M, `DoneLines::hand_ins` 9M |
   | `on_main::read_from` | 100M | 69M |
   | `kept::lines_kept` | 62M | 48M |

   The totals mix the bases (T376 between them); the readers' rows are this change's.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on the map; the coordinator's Stop hook answers sooner. Not a defect: a speed task.

**Found and left?**
- The lane log's facts and the pool's other done-line readers, still read from the parsed kept lines each Stop: `objects` 183M,
  `offer_in` 183M, `facts_in` 100M, `on_main::read_from` 69M. Not fixed here: each reader's fold is its own rewrite of the
  `Value`-taking helpers. Filed as T378; lands before T375.

**Performance work?** yes - a `[perf]` task on the builders' loop (the coordinator's pool-idle Stop hook), not the engine; no
engine-speed checklist owed.

**Decided by a measurement?** no.

### T378 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T378 Approach (checklist part A)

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


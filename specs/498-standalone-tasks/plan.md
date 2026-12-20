# Implementation Plan: feature 498

## Decisions

**D1 - a feature's task is a file** (FR-001, FR-002, FR-004, FR-005; the dispatch of 2026-12-19, the details this plan's choices).
`F498.T06.md` stands in the feature's `tasks/open/`, beside today's parts, `tasks/<nn>-*.md`, until the move. One parser reads it and a
standalone task's file. Where each thing a filing writes today goes:

| today | then |
|---|---|
| the line in `tasks.md` or its part: title, tags, `(waits: ...)`, the `research:` line | the header: title, type, waits-on, and one field for each other tag |
| the plan stub in `plan.md` or its part | the text under the header |
| the queue entry in `queue.txt`: waits, files; its place | waits-on, touches; its place goes out of git (FR-013, T08) |
| the GM's words for the one task, where a filing adds them to `request.md` | quoted in the text under the header |

`plan.md` keeps the feature's decisions, `tasks.md` what is no task, such as the box for the GM's review. T01 lists every tracked file a
filing or a claim of a feature writes today beyond these, and each is taken out of the filing, since one is enough to send it through
`staging`.

**D2 - a number is never given twice** (FR-001). Two locks do this today and both stay, each shared by every tree of the clone. A
feature's task: `make task-add` takes the next number under the feature's lock, past those in its files here and on the branches it
reads, and past those recorded in `task-ids.txt` in the git common directory, where it records its own before it writes
(`task_add/id.rs`). A feature: `make claim` does the same with its ledger (`author/src/claim.rs`). A standalone task takes its number as a
feature's task does, with one lock and one record for all of them. Two changes: the search for numbers in use reads the new files, open
and closed, beside the old lines; and a file that already stands under the id, in the tree or on `develop` or `staging`, refuses the
filing. The limit: one clone on one machine, as the pool is today. Two clones that gave one number would add two files of one name, which
git stops on and never merges into one.

**D3 - the way onto `develop`** (FR-014). `fast_track.rs` (468 T192) lays a filing onto `develop` today by a text merge, where that does
not conflict, whatever under `specs/` it changes. It then asks one thing of a filing: does every path it changes come new, and is each a
new task's file or in a directory of a feature `develop` and `staging` do not hold? Yes: onto `develop` at once, `staging` taking it by a
merge, as now. No: `staging`, and `develop` with the next promotion, so a spec-only change of what stands no longer goes the quick way.
497 T45, which puts a filing's additions into `develop`'s own copy of the shared files, is the stopgap until then: it and the text merge
are removed in the same change. That change waits until the tools work a feature's task from its file (T07), since only then does no
filing add to a shared file.

**D4 - the order**. New tasks of a feature are files once T07 stands, before the move, so this part does not wait for the GM's
review of the types of work (495 T43), which holds T13. The open lines of real features become files in the move itself (T12, T13), and
the reading of lines goes with the old layout's (T14), but for the archives of tasks closed before the move.

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t03.md`
- `plan/02-t04-to-t07.md`
- `plan/03-t08-to-t11.md`
- `plan/04-t12.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T13 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T13 Approach (checklist part A)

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

### T14 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T14 Approach (checklist part A)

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

### T15 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T15 Approach (checklist part A)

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

### T15 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none: the guidance names commands and one decision, its numbers copied from 498 request.md
2. **The population and the share sampled.** root CLAUDE.md, docs/process/feature-work, scripts/container/builder/ and process-decisions part-1, read in full for what still says a task lives in a feature
3. **What it must run before.** the move waits for nothing here; it waits for the script of T12
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>


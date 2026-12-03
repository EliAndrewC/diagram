# Tasks - feature 470, builder throughput: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 15 boxes, the pool trees, pre-warm, build slots, briefs and handouts, renumbered T01 to T15 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 470 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `470 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T59 the coordinating session's context grows past 400k-590k tokens re-read on every call (2026-12-02: cache reads 87-93% of its input-equivalent cost; reviewer notes' fiftieth entry): a handover at a context threshold - make coordinator-handover writes the state a fresh session needs (open owed items, builders in flight with their briefs, lane batches and repairs, the GM's standing directions) and the session restarts from it; the threshold a GUESS knob (start 200k), measured by cost per closed task before and after
      research: rendering
- [ ] T73 Owed 99's trigger (10 workspace coverage builds under T48, then step builders 4 to 5) has no command that counts it: two read-only agents on 2026-12-02 counted the same window from the lane's event log and got 6 builds and 0. Add make cover-builds [SINCE=]: each workspace cover-build (T51's definition) with its wall time, the window's peak memory and its memguard or oom kills, so the step-up is decided from one counted answer; a test on a fixture log
      research: rendering
- [ ] T82 Re-read 470 T69's REFUSE_FRAC 0.7 handout line now that 470 T76 frees the second wide slot (rust/gate/crates/rustc/src/rustc/cover.rs EVERY_SLOT default 0): T69's entry in docs/process-decisions.md names this as its reopening - the workspace build's holders now add to the same peak (T76: 7.70 GiB max in 67 samples of a cold build beside a tool build); rerun T69's price.py over a window after T76 lands
      research: rendering
- [ ] T85 [bugfix] a task whose own build half was handed in long ago cannot be handed out again: 470 T73's build half (refs/l7r/done/470-T73, 5f9ccd8e15, 2026-12-02 23:02Z) was never carried onto staging; on 2026-12-03 ~13:25Z make builder-brief T=T73 F=470 (KIND=build-half and closing-half) carried it onto the new tree, stopped in conflict (rust/gate/CLAUDE.md a table row both sides added; rust/gate/crates/measure/src/measure.rs both sides added lines at one place; Makefile, docs/make-targets.html its rules would resolve), put the tree back and refused - so no builder can be given the tree to resolve it. Hand the tree out with the conflict left in it for the builder to resolve (as an integrate repair does), or offer a carry-only brief
      research: rendering
- [ ] T86 T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T87 after /clear the fresh coordinator gets the latest handover file (<git common dir>/l7r-handover/<utc>.md) injected by a SessionStart hook in place of the GM pasting the line make coordinator-handover prints (T59 left it manual: rust/guard/src/guards/pool_idle_hooks/handover.rs, rust/gate/crates/measure/src/measure/handover.rs)
      research: rendering

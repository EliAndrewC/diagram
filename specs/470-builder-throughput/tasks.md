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
- [ ] T83 make plan-section T= waits on a cargo build slot held by pre-warm and make done builds (~3 min, 474 T21's builder 2026-12-03 ~04:25Z) though a read needs no compile, then printed an empty stub for a task with no plan section; serve plan-section from a prebuilt binary or without the build lock, and say 'no plan section for T<n>' plainly
      research: rendering
- [ ] T84 470 T20's evidence (2026-12-03 06:36Z, session): a pre-warm cargo hung 37 h 11 m - pid 2879791 'cargo test --no-run --quiet --message-format=json-render-diagnostics --manifest-path /diagram/.clones/diagram-backlog-t270/rust/guard/Cargo.toml', orphaned (PPid 1), state S, wchan futex_wait_queue, RSS 1.4 MB, no children, no lock files; fd1 a pipe (its JSON reader's), fd2 the tree's prewarm.log; no prewarm- record was written under alive/. Likely cause: the reader of its JSON pipe went away without closing it, so cargo blocked on a full pipe. The session ended it (state in scratchpad hung-cargo-2879791.txt). Close T20 with this; make the pre-warm read its JSON to a file (or kill on its tree's release) so a lost reader cannot strand it, and have alive/ record a pre-warm older than its ceiling
      research: rendering

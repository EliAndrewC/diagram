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
- [ ] T86 T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T87 after /clear the fresh coordinator gets the latest handover file (<git common dir>/l7r-handover/<utc>.md) injected by a SessionStart hook in place of the GM pasting the line make coordinator-handover prints (T59 left it manual: rust/guard/src/guards/pool_idle_hooks/handover.rs, rust/gate/crates/measure/src/measure/handover.rs)
      research: rendering
- [ ] T88 the tier review of batch lane-143: the fix-up 213eea3cda's own finding f201 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The new pool condition in `judge_handover` (`read_all(c).iter().any(|t| !t.coordinator())`) cannot tell the coordinator from other sessions in the live layout. Every worktree shares `/diagram/.git`, whose `builder-pool.json` always holds b1-b6, check and land. So a top-level session started by hand in another tree (`/diagram/.worktrees/review`, `/diagram/.worktrees/pages` without the runner, a builder tree) is still treated as the coordinator: noted into `session.json` and held past handover-at. That leaves the second half of f199 ("any other session that is not the coordinator") met only in test clones. The Decisions line is also inaccurate twice. It says "a builder's tree", but `!t.coordinator()` also matches the lane and check trees. And the pool rule's `judge` identifies the coordinator only by `agent_id` and the clone, not by the pool. Fix: where the pool has a `COORDINATOR` entry, treat the session as the coordinator only when its tree (`session.clone_dir()` / `POOL_IDLE_ROOT`) is that entry's tree. Keep the current rule for old-layout clones. Add a test for a session in a non-coordinator tree of a pool that has a coordinator entry.
      research: rendering
- [ ] T89 the tier review of batch lane-143: the fix-up 213eea3cda's own finding f202 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - Some GM directions still reach no later handover: those given to session N after its handover was written and before /clear. Once handed over, session N is not held again and can keep working. A later handover only carries the last log line's `gm` (frozen when N's handover was written) plus the new session's own transcript, so the words in between are lost. This is the outcome f200 names, in a smaller window, and it already existed at a9104c663a. Fix: record the transcript path in each log line. When the last log line belongs to a different session, also read that transcript from the line's `utc` on, and carry those messages after its `gm`. Add a case to the two-session fixture where s1 speaks after its handover.
      research: rendering

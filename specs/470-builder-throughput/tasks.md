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

- [ ] T86 T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T87 after /clear the fresh coordinator gets the latest handover file (<git common dir>/l7r-handover/<utc>.md) injected by a SessionStart hook in place of the GM pasting the line make coordinator-handover prints (T59 left it manual: rust/guard/src/guards/pool_idle_hooks/handover.rs, rust/gate/crates/measure/src/measure/handover.rs)
      research: rendering
- [ ] T88 the tier review of batch lane-143: the fix-up 213eea3cda's own finding f201 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The new pool condition in `judge_handover` (`read_all(c).iter().any(|t| !t.coordinator())`) cannot tell the coordinator from other sessions in the live layout. Every worktree shares `/diagram/.git`, whose `builder-pool.json` always holds b1-b6, check and land. So a top-level session started by hand in another tree (`/diagram/.worktrees/review`, `/diagram/.worktrees/pages` without the runner, a builder tree) is still treated as the coordinator: noted into `session.json` and held past handover-at. That leaves the second half of f199 ("any other session that is not the coordinator") met only in test clones. The Decisions line is also inaccurate twice. It says "a builder's tree", but `!t.coordinator()` also matches the lane and check trees. And the pool rule's `judge` identifies the coordinator only by `agent_id` and the clone, not by the pool. Fix: where the pool has a `COORDINATOR` entry, treat the session as the coordinator only when its tree (`session.clone_dir()` / `POOL_IDLE_ROOT`) is that entry's tree. Keep the current rule for old-layout clones. Add a test for a session in a non-coordinator tree of a pool that has a coordinator entry.
      research: rendering
- [ ] T93 the tier review of batch lane-160: the fix-up f216bf13f9's own finding f210 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - `from` takes `log[i+1].utc` whether or not that later handover read this session's transcript, but `carried` reads it only when `log[i]` has a `transcript` field, which every line written before T89 lacks (both lines in this clone's log.jsonl, session c6fd72d1, lack it). Resuming such a session after another session's handover drops its GM words between `log[i].utc` and `log[i+1].utc`, which the read from `since` before this fix-up kept. Fix: use `log[i+1].utc` only when `log[i]["transcript"].as_str() == Some(transcript.as_str())`, otherwise `since`, and add a fixture case with an own line that has no `transcript`.
      research: rendering
- [ ] T94 the tier review of batch lane-160: the fix-up f216bf13f9's own finding f211 (scope, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The commit adds an empty `468-t147-done.log` at the repo root (another task's marker file, not part of this fix and unused). Fix: `git rm 468-t147-done.log`.
      research: rendering
- [ ] T95 [bugfix] make lane (l7r-gate lane status) takes 4-6 s for a read of the lane's state (the GM, 2026-12-04: 'Running time make lane takes almost 6 seconds, which is surprising'; measured 4.24 s, make's own overhead 0.005 s): profile where it goes (git calls over done refs and origin/main, the pool log and lane.jsonl reads, the wrapper's tool-freshness check), and cut it to well under a second, or say what floor it has and why
      research: rendering
- [ ] T96 the tier review of batch lane-161: the fix-up cc8c6ada24's own finding f213 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - In `rust/guard/src/guards/pool_idle_hooks/handover.rs`, the last assertion of `a_fresh_coordinator_after_clear_is_handed_the_latest_handover_once` ("a handover whose file is gone is handed to no one") still logs the gone file under session `"s2"`. The new session check in `take` (`session.json` notes `s1`) now returns `None` before the file is ever looked at, so the assertion passes without testing a missing file. The shared test was fixed for the same reason (s2 became s1); this one was not. Fix: log that line as `{"session": "s1", "tokens": 252_000, "file": gone}` so the missing file is what it rejects.
      research: rendering

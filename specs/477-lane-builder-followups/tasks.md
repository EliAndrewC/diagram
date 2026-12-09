# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (470 T86) T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after 470 T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T31 a snapshot batch whose red is the base's (477 T30's base_red, rust/gate/crates/lane/src/runner/run/snapshot/red.rs) still lands nothing: its changes wait on the main-<tip> repair (snapshot.rs quiet) rather than land past a red origin/main already carries; landing them needs the gate to excuse a red the base shows in the same units, as 464 T150 excuses base lint debt (lane-253: 3 changes held 24.4 min, red in rust/guard/shared/src/speckit/tasks.rs cover-run from dd2ebaec16)
      research: rendering
- [ ] T122 a declared read reruns its whole crate: give the tests that read the tree a key of their own so a moved read reruns only them - 3,488 test runs over compiled-nothing builds, 32,844 s since 2026-11-27 (checks 9,072 s, task 8,414, lane 4,217, guard/shared 4,147, guard 2,646); price per-test reads before building (dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T151 lane: T146's other half, left on the round arbiter's ruling ask:lane-292-record-gate (no tooling fix for one occurrence) - a first-pass row naming no change and no file (lane-292's record gate, runner/run/unowned.rs's stop) leaves the batch open and every later hand-in restarts the runner into the same refusal (lane-292 attempts 1-3, 22:49-23:02, /diagram/.git/l7r-lane/attempts/lane-292-{1,2,3}.log; then 13 min of lane-hold, lane-end, lane-release); keep such a batch waiting until record-owed answers the units its row named - ask the arbiter again with this measured cost first
      research: rendering
- [ ] T238 roll-over for specs/*/tasks.md and specs/*/plan.md (moved from 484 T63, outside 484's Scope: no tool roll over outside docs/ and dev/): make task-add and the tick's late split append to both, declared rolls:false in docs/settings/md-rolling.jsonl (lane-345 f416); the appending tools start the next part at the 20,000-byte bar so a baselined file with no finished text left is not refused (484 T56's filing was); about 120 reader and writer files, guards among them; also put this task's id in md-rolling.jsonl rows 7-8 in place of 'for lane-345 f416 (not yet filed)'
      research: rendering
- [ ] T246 name the tree-reading tests (readers) of the other crates with declared reads, as T122 did for checks (rustc/kept/readers.rs): task, lane, rust/guard/shared, rust/guard, rustc - their compiled-nothing reruns since 2026-11-27 were 773/316/345/277/211 runs, 8,414/4,217/4,147/2,646/1,865 s (docs/records/measurements/2026-12-07/477-t120-binary-key/record.md; task's specs/ read gone by T121, so price it again); price each crate's readers against its whole run first, as T122 did (checks: 75 of 407 tests, 2.69 s against 5.47 s median wall)
      research: rendering
- [ ] T257 the pool-idle Stop still costs 2.58G instructions (2.7-10.8 s wall, median 6.4 s, load 37-108 on 22 cores, 2026-12-09) after T249: keep its parsed state across Stops keyed by builder-pool.log's and l7r-lane/lane.jsonl's size and mtime and the refs it reads (callgrind: policy::ranked::ranked_in 1.09G, board_in 0.49G, repairs::runner::runners_open 0.43G, lane_log::objects parse 0.42G, heartbeat::standing_in 0.29G; rust/guard/shared/src/lane_wake/reading.rs is per Stop), decisions held identical by the pool-idle-hooks suite; target under 2 s
      research: rendering
- [ ] T264 an eject after a develop tick leaves the task ticked with its work reverted and no repair: 477 T241 ticked at promotion 9c4bc70f34 (check-2051, 22:46 -0500), ejected 5 min later by 026e6863aa (lane snapshot daa5072481, refusal), archived done in archive/tasks-done/051-T241-T241.md, its long_runs fix gone from main - found only because 477 T262's builder saw the test red (T263 restores it); the ask:lane-ejects-develop-ticks fixes (477 T227, T229) did not catch it: an eject of a ticked task must untick it or open its repair, and a check should list ticked tasks whose last commit is reverted
      research: rendering
- [ ] T266 stop.rs's stop_groups ends a shell's process group with a single TERM, the race 477 T241 mended only in land's stop_cohort (long_runs.rs): a TERM landing on a member between its fork and its exec, while the shell's trap is still its handler, is swallowed and the member outlives the stop (T241's test failed 34 of 400 loaded runs before its mend) - send TERM until the group is empty, then KILL, as stop_cohort now does (restored by 477 T263, 18a6c1daf7); unfiled FYI in 477 T241's and T263's reports
      research: rendering
- [ ] T265 the pool-idle Stop after T257 is 1.61G instructions (median 2.35 s wall at load 30-38 on 22 cores, 2026-12-09; target under 2 s): lane_log::objects' parse of l7r-lane/lane.jsonl (5.5 MB) and builder-pool.log (3.1 MB) is 424M every Stop and grows with the logs; a cache keyed on their size and mtime would have served 3 of 16 coordinator Stops of 2026-12-09 (the lane log moved between the rest), so the parse wants an append-aware reading (only bytes past a kept offset) or typed per-consumer indexes; then repairs::runner::runners_open 267M, set_down_hooks::open_unqueued 123M, policy::on_main::read_from 137M (rust/guard/shared/src/lane_wake/reading.rs, lane_log.rs)
      research: rendering
- [ ] T267 an audit of ticked tasks whose work is not on main, over every feature (the GM, 2026-12-09: 'An audit of ticked tasks not on main seems good'): for each [x] task in every specs/*/tasks.md and archive/tasks-done, find its hand-in commit(s) and report any whose change origin/main does not hold (reverted by an eject, as 477 T241's was by 026e6863aa, or never landed); run it once and file each finding - builds on 477 T264's check of today's reverted ticks
      research: rendering
- [ ] T269 the handover-at rule is silent for a session's life after its first handover (shared::handover::handed_over keys on the session id; rust/guard/src/guards/pool_idle_hooks/handover.rs): under the autocompact the GM chose the session never /clears, so 17 compactions past 200k from 2026-12-04T05:40Z to 2026-12-09 drew 0 holds - decide: re-arm per compaction (key on the latest compact_boundary) or retire the restart half (docs/records/measurements/2026-12-09/477-t01-handover-cost/results.md)
      research: rendering
- [ ] T270 T01's rest (470 T86): the coordinator's cost per closed task before and after a handover, measured once <git common dir>/l7r-handover/log.jsonl holds at least 3 handovers each followed by a /clear restart (a like window either side), or closed moot if T269 retires the restart half; on 2026-12-09 it held 2 handovers, 0 restarts (docs/records/measurements/2026-12-09/477-t01-handover-cost/results.md)
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)

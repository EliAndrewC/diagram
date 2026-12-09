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
- [ ] T249 the Stop hook takes 10-33 s (the GM saw >45 s), almost all pool-idle-hooks: alone 22.4-60.7 s wall (9.8 s user + 7.1 s sys) against 1.2 s for the other six Stop guards (measured 2026-12-09 ~05Z under load 33-66 on 22 cores); it parses /diagram/.git/builder-pool.log (3.07 MB) and /diagram/.git/l7r-lane (~6 MB) on every turn and runs one git merge-base --is-ancestor per waiting hand-in (rust/guard/shared/src/lane_wake.rs:242); cache the parsed state keyed by the files' size and mtime and the refs it reads, answer the ancestry questions with one git rev-list call, and record each Stop guard's seconds in a timing row so the next regression shows; target under 2 s
      research: rendering
- [ ] T250 make arbiter-fix-done cannot settle a round-arbiter fix made in another feature: ask:report-over-size-bar's ruling stands in 484 (closed) and its fix is 477 T245 (b363a7d990); the hand-in refused ARBITER_FIX ('no open tooling fix in 477') and LANDING=T245 F=484 refused ('T245 is no open task of 484'), leaving only the plain form once the test is on main - let LANDING name another feature's task (F:T) or the hand-in take a fix from the ruling's feature
      research: rendering
- [ ] T253 the pool-idle Stop guard repeats its 'hand it out before this turn ends' demand while the session's own make builder-brief for that tree is still running (a brief takes minutes when the gate tool rebuilds), so the GM sees the same block over and over and the session answers each with a SCHED_OK that sets the pick aside 4 h (477 T240); the guard should count a live make builder-brief process or a brief job started this turn as the handout and stay silent until it ends - seen 2026-12-09 ~05Z for 477 T246, T248, T250
      research: rendering
- [ ] T254 make builder-done ARBITER_FIX= finds no ruling whose feature directory make file-staged held back: 477 T245's pool tree at staging's tip lacked 484's arbiter.jsonl row of ask:report-over-size-bar (d1a44b8f3d, the clone's alone), so fix_home (rust/gate/crates/arbiter/src/arbiter/fixes.rs) fell back to the active feature and refused 'no open tooling fix in 477'; a pending entry's home must also stand in the landing's tree for row_of (rust/gate/crates/reviews/src/reviews/closing/landing.rs) to write its done row - read the ruling from the clone, or file a ruling's row onto staging though its directory is held back (left by T250, which fixed LANDING=)
      research: rendering
- [ ] T255 a handout's sync onto staging fails 'git rm -r -q --cached --ignore-unmatch -- specs/484-docs-dev-cleanup failed: the following file has staged content different from both the file and the HEAD: specs/484-docs-dev-cleanup/arbiter.jsonl (use -f to force removal)' - file-staged holds a closed feature's folder back while it owes an open arbiter fix (484, ask:report-over-size-bar, owe #217) and its unstaging lacks -f, so every builder-brief at start-base develop is refused (477 T254 twice, 2026-12-09 ~05:3Z, b3); unstage a held folder with --force or reset it from HEAD
      research: rendering
- [ ] T256 the tree-readers scan (477 T122's kept/readers.rs, as 477 T251+T252 b3ac8746e4 left it) leaves an inline 'mod tests { }' module out of a function's path, so a test named by its true path (crate::x::tests::name) is wrongly refused as unnamed - seen by T251+T252's builder
      research: rendering
- [ ] T257 the pool-idle Stop still costs 2.58G instructions (2.7-10.8 s wall, median 6.4 s, load 37-108 on 22 cores, 2026-12-09) after T249: keep its parsed state across Stops keyed by builder-pool.log's and l7r-lane/lane.jsonl's size and mtime and the refs it reads (callgrind: policy::ranked::ranked_in 1.09G, board_in 0.49G, repairs::runner::runners_open 0.43G, lane_log::objects parse 0.42G, heartbeat::standing_in 0.29G; rust/guard/shared/src/lane_wake/reading.rs is per Stop), decisions held identical by the pool-idle-hooks suite; target under 2 s
      research: rendering
- [ ] T258 record each Stop guard's seconds in a timing row (rust/guard's protocol::run, one row per guard a Stop) so a regression like T249's (pool-idle-hooks 22-60 s against 1.2 s for the other six) shows without a hand measurement
      research: rendering

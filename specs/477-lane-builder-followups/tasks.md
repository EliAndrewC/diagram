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

- [ ] T31 a snapshot batch whose red is the base's (477 T30's base_red, rust/gate/crates/lane/src/runner/run/snapshot/red.rs) still lands nothing: its changes wait on the main-<tip> repair (snapshot.rs quiet) rather than land past a red origin/main already carries; landing them needs the gate to excuse a red the base shows in the same units, as 464 T150 excuses base lint debt (lane-253: 3 changes held 24.4 min, red in rust/guard/shared/src/speckit/tasks.rs cover-run from dd2ebaec16)
      research: rendering
- [ ] T122 a declared read reruns its whole crate: give the tests that read the tree a key of their own so a moved read reruns only them - 3,488 test runs over compiled-nothing builds, 32,844 s since 2026-11-27 (checks 9,072 s, task 8,414, lane 4,217, guard/shared 4,147, guard 2,646); price per-test reads before building (dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T151 lane: T146's other half, left on the round arbiter's ruling ask:lane-292-record-gate (no tooling fix for one occurrence) - a first-pass row naming no change and no file (lane-292's record gate, runner/run/unowned.rs's stop) leaves the batch open and every later hand-in restarts the runner into the same refusal (lane-292 attempts 1-3, 22:49-23:02, /diagram/.git/l7r-lane/attempts/lane-292-{1,2,3}.log; then 13 min of lane-hold, lane-end, lane-release); keep such a batch waiting until record-owed answers the units its row named - ask the arbiter again with this measured cost first; second occurrence 2026-12-09: batch lane-369 (snapshot 46ad4b67d8) refused 8 times 16:02-17:41Z (about 100 min) on rows naming no change of the batch, 19 changes and 10 hand-ins held off main, ended by hand under ask:lane-369-stuck-on-rows-naming-no-change
      research: rendering
- [ ] T246 name the tree-reading tests (readers) of the other crates with declared reads, as T122 did for checks (rustc/kept/readers.rs): task, lane, rust/guard/shared, rust/guard, rustc - their compiled-nothing reruns since 2026-11-27 were 773/316/345/277/211 runs, 8,414/4,217/4,147/2,646/1,865 s (docs/records/measurements/2026-12-07/477-t120-binary-key/record.md; task's specs/ read gone by T121, so price it again); price each crate's readers against its whole run first, as T122 did (checks: 75 of 407 tests, 2.69 s against 5.47 s median wall)
      research: rendering
- [ ] T277 the pool-idle Stop after T265 is 1.55G instructions (main thread 1.12G; user CPU median 2.39 s, wall median 7.7 s at load 45-73 on 22 cores, 2026-12-09; target under 2 s): lane_log::objects' threaded parse 426M unchanged; open_in's per-entry passes of the done lines (own/later, 77M of index_into), alone::is's formed() pass of the lane per entry (23M), on_main::read_from's done_lines (41M) beside the reading's hand_ins, Mentions::new 37M, passed::held_over 54M (rust/guard/shared/src/builder_queue/repairs.rs, repairs/alone.rs, policy/on_main.rs); serde_json Value key lookups (SipHash over IndexMap, preserve_order) are 0.4G of every Stop
      research: rendering
- [ ] T304 the builder pre-review trial, part 3 - the first check-in, after 2 days or 25 landed tasks since T290's switch landed, whichever comes first: rerun the five figures of docs/process/BUILDER_PRE_REVIEW/measurements.jsonl's baseline command (HOURS=48, UNTIL the check-in, the window from the switch's landing; T296's make target once landed) against 477 T289's 0.62 follow-ups and 0.28 tier findings a landed change, 4.53 changes/h to main, median 10.6 min and 3.23 M tokens a task, run the ident's self-assessment, and keep review-tier at builder or put it back to develop-to-main on the figures
      research: rendering
- [ ] T305 the builder pre-review trial, part 4 - the second check-in, after 7 days or 100 landed tasks since T290's switch landed, whichever comes first: rerun the five figures of docs/process/BUILDER_PRE_REVIEW/measurements.jsonl's baseline command (HOURS=168, UNTIL the check-in, the window from the switch's landing; T296's make target once landed) against 477 T289's baseline and part 3 (T304)'s figures, run the ident's self-assessment, record the run as a measurements.jsonl line and move the label from GUESS to MEASURED, and keep review-tier at builder or put it back on the figures
      research: rendering
- [ ] T319 make tier-counts SINCE=168h still holds 2.25 GB resident and spends most of its 65 s (after T297, 2026-12-09, load 30-57) in task_time::gathered::gather's shared readers - columns::read_subagents (transcripts, 20-60 s) and load (8-30 s) over the window plus BACK=48h (rust/gate/crates/measure/src/measure/task_time/gathered.rs, where_time/columns.rs) - the same cost make task-time pays; measure by phase and cut, or state it in both targets' help
      research: rendering
- [ ] T340 escalation-hooks' Stop pays its fancy-regex compiles on every call: in-process first-call cost 36 ms for judge_ask's patterns and ~65 ms for promise::detect's and FILING (rust/guard/src/guards/escalation_hooks.rs ASK and kin, escalation_hooks/promise.rs DEFERRED, ON_THE_GM, STANDING, ITEM_*), against 18-37 ms of reads a Stop (turn 0.8-5 ms, the GM readers 1-3 ms each, kept_rows 3-4 ms; 477 T325's timing 2026-12-09, load 26-45) - gate them as shared::regex::Lazy does, on a literal the pattern cannot match without
      research: rendering
- [ ] T338 ledger-owed --brief still 0.16-0.21 s a commit after 477 T336 (median 0.167 s, load 21-23, 2026-12-09), 624M instructions (callgrind), all whole-file parses and their drops: settle::costed 192M (the 2.3 MB kept costs read as one serde Value, 77M, and dropped), load_passes 126M (7,186 log lines parsed to Value), unanswered 158M (measured_cells over the 4.3 MB ledger 75M, a key normalized and hashed per row 83M), drops of the passes and kept map about 100M - keep the brief's answer keyed by its inputs' sizes and mtimes, or the kept costs read borrowed (serde borrowed structs) (rust/gate/crates/reviews/src/reviews/ledger_passes/settle.rs)
      research: rendering
- [ ] T339 pool-idle Stop past 477 T335: a Stop whose inputs moved still ranks afresh (median 1.35 s at load 25-33, 2026-12-09, 477-t335-probe.sh), most of the day's Stops (only 72 of 222 consecutive pairs from 12:00Z saw no write to the pool log, lane log or refs between them); a ranking of parts kept apart - each board by its own feature's files (rust/guard/shared/src/builder_queue/policy/kept.rs, ranked.rs) - or a generation counter its writers bump would serve more of them
      research: rendering
- [ ] T342 a repair of a ticked, archived task gets no real plan review under review-tier builder: repair r437 (477 T295) was cleared by the round arbiter's accept because the review hook counted T295's earlier settled rounds and called this round 3, and repair r438 (477 T328) could not run make decide or plan-delta, which read only the open plan, not plan-done/archive (2026-12-09 night) - decide whether a repair owes its own review of its section (read from the archive) or the batch's tier review stands in, and count a repair's rounds from its own start
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)

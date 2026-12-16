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

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t31-to-t368.md`
- `tasks/02-t369.md`
- `tasks/03-t370-to-t406.md`
- `tasks/04-t421-to-t469.md`
- `tasks/05-t468-to-t476.md`
- `tasks/06-t477-to-t490.md`
- `tasks/07-t492.md`
- `tasks/08-t493-to-t509.md`
- `tasks/09-t514-to-t569.md`
- `tasks/10-t570.md`
- `tasks/11-t567-to-t612.md`
- `tasks/12-t621.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T622 [perf] [kind: local/tooling] [benefit: 400 min/day, GUESS] the reviews crate's tests take about 8.1 minutes in every correctness-tier snapshot since 2026-12-12, up from about 0.15 min through 12-11 (measured 2026-12-16 from the check-N.log 'finished in' lines; check-2921: reviews 8.12 min of a 12.0 min snapshot, the next slowest test crate 0.19 min; benefit: about 50 such snapshots a day x 8 min) - it alone took the tier's green run from a 5.5 min median (12-01..07) to 11.9 (12-15..16) and promotion's tail with it - find the tests that grew (likely wait_reply's timeouts or close_out_dry's node runs, 485 T133/T145/T156/T166) and bring the crate back under its old time without losing a case, measured before and after - FIRST (the GM, 2026-12-16 ~15:1xZ: 'what actually is making it take that long?'): time each of the crate's 345 tests (no test passed cargo's 60 s line in check-2921, so it is many slow tests or a serial lock - wait_reply's real WAIT 160 s / STEP 2 s, 477 T407 of 12-12, is the first suspect) and report the 10 slowest with seconds before changing any; THEN a per-crate test-time budget the tier reports against its last week (RN-193), filed if not built here
      research: rendering
- [ ] T623 [perf] [kind: local/tooling] [benefit: 60 min/day, GUESS] a hand-in's carry onto staging retries after a lost swap in 1 of 5 hand-ins and then takes about 6 minutes: 2026-12-15..16, 27 of 134 landed builder-done calls reported 'carried onto its new tip N time(s) after a lost swap' (median 5.9, p90 8.6 min, against 1.2 / 5.2 without), up from 10 of 103 at median 0.1 min in 12-03..07 (measured from builder transcripts' builder-done tool timings, scratchpad e.py-g.py) - staging moves under a carry more now (more builders, the session's filings); measure which carry step a retry repeats and why it costs minutes, then make a retry cheap (reuse the checked tree, re-carry only the new tip's delta) or serialize the carry so a swap is not lost, measured before and after
      research: rendering
- [ ] T624 [perf] [kind: local/tooling] [benefit: 400 min/day, GUESS] MEASURE every Rust test's own time, workspace-wide (the GM, 2026-12-16, request.md 'test speed'): run every crate's tests once on a quiet machine with per-test timing (libtest's --report-time under RUSTC_BOOTSTRAP=1 with --format json, or cargo-nextest if present), the hook suites' cases timed too, and report: the count of tests at >=1 s, >=100 ms, >=10 ms and their share of each crate's run; the 30 slowest with seconds and what each does that costs (a subprocess, git, a sleep or real timeout, the filesystem, a fixture build, a serial lock); each crate's total and its serial-vs-parallel wall; which of them the correctness tier runs; and a proposal: a tier of fast unit tests (a per-test budget the tier enforces, set from the measured spread, contention allowed for) and slow tests moved to validation - a measurement first, no code changed, its figures under docs/records/measurements/2026-12-16/test-speed/ - ALSO (the GM, 2026-12-16 ~15:1xZ, request.md 'unit tests apart from end-to-end tests'): classify each test as a unit test (pure, or behind a trait fake) or an end-to-end test (real git, a subprocess, the filesystem, a wait), with each class's count and time; for the hook suites, measure how the tier's hooks-changed step picks suites (what a change to one hook runs against what it needs) over a day's snapshots; and the proposal names, per crate and suite, where a trait seam would make its git/subprocess tests unit tests with full branch coverage plus one end-to-end test kept, and which end-to-end tests the hooks need at promotion (they run from develop) and which can move to validation - AND (the GM, 2026-12-16 ~15:2xZ): the proposal includes the builder's checklist step for each new or changed test and the first-tier check that refuses a test over the unit budget at hand-in unless marked end-to-end with a reason (RN-195)
      research: rendering
- [ ] T625 [kind: local/tooling] a lane attempt whose runner died is never ended: memguard killed the lane's runner at 2026-12-16 14:24Z; lane-551's gate ended 14:53Z with no runner to write its run line, so later.rs running() reads the attempt as live forever, the restarted runner holds the lock, and fix-up r573's hand-in was refused for good ('held on a gate that already ended'), main unmoved - the restarted runner adopts an orphaned attempt (its log ended, its pid gone): reads its result from the attempt log and writes the run line itself, or re-runs the gate; with a test that kills the runner mid-gate - THE ARBITER'S FIX (ask:lane-551-dead-attempt): in rust/gate/crates/land/src/land/hand_in/fixup/later.rs, running() treats a gate attempt as running only while that attempt's own runner (the pid that started it) lives and its attempt log has no gate-ended line, never because some runner holds the lane lock; its test: a runner restarted mid-gate, the gate then ending red, lets the fix-up hand in; cost measured: lane-551 deadlocked 14:53-15:2xZ, ended by make lane-end
      research: rendering
- [ ] T626 [kind: local/tooling] a task that closes a gap the session found by hand goes to the front at once (the GM, 2026-12-16, request.md 'a gap found by hand'): make task-add DETECTION=1 (and a builder's filing of one) tags its line [detection], which no filing hold holds and the scheduling policy ranks first after owed repairs; make lane and the morning summary list each open [detection] task with its age; tested - today's such tasks (477 T597, T606, T611, T613, T614, T617, T625) were each put first by hand, and several sat held as filed or behind the stall they detect
      research: rendering
- [ ] T627 [perf] [kind: local/tooling] [benefit: 30 min/day, GUESS] the coordinator's Stop hook grew from 0.13 s (median, 2026-11-17) to 10.2 s (2026-12-16, p90 52 s, maxima at the 60 s timeout; 8,615 stop_hook_summary records of the session transcript): l7r-hook Stop 14.1 s median / 54.7 s p90, with no per-check timing to say which check costs what - (1) the Stop guard logs each check's own milliseconds per turn (guard-log); (2) measure, under today's load (load1 ~41 on 22 cores) and on a quiet machine, which checks dominate (candidates: idle_tests' git status/rev-parse/pgrep/setsid, escalation's full parse of every specs/*/gm-review.jsonl, finished_run's log directory read, pool_idle's reads) and cut each over budget; (3) a Stop time budget the guard's own tests enforce (a check that pushes the Stop past it fails its builder's checks), set from the quiet-machine figure; the user-level hooks (wakeup-guard.py 5.2 s median hitting its 10 s timeout) are the GM's, reported to him, not changed
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)

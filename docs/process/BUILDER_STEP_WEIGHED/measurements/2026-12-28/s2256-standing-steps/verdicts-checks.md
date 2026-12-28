# S2256: what the reader said of each standing step, checks

The `builder-step-check` agent's six replies of 2026-12-28, as given, in its own words; "my count" is the reader's. The rows of
`rust/gate/crates/checks/builder-steps.json` hold each verdict and its `later`. What was asked and what follows: `results.md`.

## builder-checks: rust base: ADOPT

- **Later**: Every builder starts from a different commit, so only its own tree can say where its change begins. Read from develop's merge base instead, other tasks' staged work would count as its own, and every check after it would judge the wrong files.
- **Evidence**: rust/gate/crates/rustc/src/rustc/start.rs:1-6 (the reason). 0.8 min over 2,773 runs, mean 0.02 s, on 26 and 27 December (reds.txt, by reds.py).
- **Questions**: all hold
- **Reader**: `a54f09726edf69bb8`

## builder-checks: rust comments: REFUSE

- **Later**: The test run already reads the same delta and could answer this itself, only where CRATE= is named. With no CRATE= nothing compiles whatever the answer. The GM's wish of 2026-12-15 that comments compile nothing would still be met, and nothing is lost.
- **Evidence**: builder-checks.mk, the `case "$$k..."` line: `comments*` and `*-none` both run only the quick checks. In my partly complete count of builder transcripts of the last 2.5 days, 8 runs with CRATE= were told "change only comments", against 1,070 told "more". Cost: 48.0 min over 2,773 runs in two days (reds.txt).
- **Questions**: narrower FAILS (asked of every run, useful only with CRATE= and comments alone); done again FAILS (`test --reaching` reads the delta too); seen FAILS (8 runs found)
- **Reader**: `a54f09726edf69bb8`, acted on by S2274

## builder-checks: rust format: REFUSE

- **Later**: The commit hook already formats every staged Rust file at the hand-in, and validation runs format --check. Lost: a syntax error is told by the compile, after any slot wait, instead of in under a second, and the hook must format texts it now skips as known.
- **Evidence**: docs/process/RUST_FORMATTED_ON_COMMIT/CLAUDE.md, `staged_formatted` and `gate_check_kept`. The fault in the row, a red on format alone, cannot recur here, since builder-checks runs no `--check`. Cost: 40.8 min in two days, 167 red lines in 86 tasks (reds.txt); the few I could read were mostly unparsable or missing files.
- **Questions**: later FAILS (the row itself says promotion could do it); done again FAILS (the hook does it at the commit); seen FAILS (3 tasks on 2026-11-28, before the hook)
- **Reader**: `a54f09726edf69bb8`, acted on by S2274

## builder-checks: check spec-lint: REFUSE

- **Later**: Validation's make static already runs spec-lint --delta once for the batch, and the lane gives its findings to one fix-up instead of ejecting. Lost: an unlabeled figure stands on develop until then, and the mender must ask its writer how it was measured.
- **Evidence**: 3 red runs in 3 tasks of 6,064 from 23 to 28 December, none since the 25th (my count of the event log). Later stages: scripts/gates/static-run.sh, `check spec-lint --delta`; rust/gate/crates/lane_base/src/attribute.rs:130. Cost: 26.0 min in two days (reds.txt). The log shows no static run after 22 December.
- **Questions**: later FAILS ("it stopped whole batches at validation" is "validation found it", and one fix-up now mends it); seen FAILS (2 tasks on one day, 3 reds since)
- **Reader**: `a54f09726edf69bb8`, acted on by S2274

## builder-checks: check md-size: ADOPT

- **Later**: A page over the bar on develop refuses the next builder who touches it, for growth not its own. A page builders read that outgrew its row turned promotion red 6 times in under 5 days; this step now tells its writer first. Promotion does not ask the bar itself.
- **Evidence**: 63 red runs in 49 tasks over two days, 21.9 min, mean 0.46 s (reds.txt). rust/gate/crates/checks/src/checks/md_size.rs:37-38 (a part over the bar at the base is refused to whoever touches it). The 6 promotions: docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/s2208-promotion-reds/results.md (S2208).
- **Questions**: all hold
- **Reader**: `a54f09726edf69bb8`

## builder-checks: scripts/gates/builder-green.sh: ADOPT

- **Later**: Only the builder's own run knows which files its green was given on. Without the record the hand-in must run the checks again, a line that took 3,442 minutes of a day, or take work nobody checked.
- **Evidence**: `builder-done:ready`, which confirms the green, refused 45 hand-ins of 41 tasks in two days (reds.txt). The 3,442 is the row's figure (make builder-steps-cost, 2026-12-23). The row's 5 min a day is far too low: on 28 December I count 4.3 tree readings and 6.1 s a run over 104 logged runs, some 200 min a day at 2,150 runs (my estimate).
- **Questions**: all hold
- **Reader**: `a54f09726edf69bb8`

## builder-checks: check process-idents: ADOPT

- **Later**: Most tasks meet it, and much of the mend is the writer's own: which decision a setting rests on, which rule the work changed, what was weighed. Left to validation, about 290 red runs' faults a day would fall to one repairer without those reasons.
- **Evidence**: 580 red of 2,835 runs, in 270 tasks, over two days (reds.txt); before the step, 3 tasks were ejected on 2026-12-09 (builder-checks.mk, 477 T292). Cost: 626.3 min in two days, about 313 a day against the row's 40. It is mostly waited on: it ended after the test run's reading in 1,703 of 1,997 runs, median 7.8 s later (my count of the event log).
- **Questions**: all hold
- **Reader**: `a54f09726edf69bb8`

## builder-checks: check comment-form: REFUSE

- **Later**: Validation could run make comment-form-fix ALL=1 once for the batch, a mechanical rewrite that needs nobody's judgment; make static has no such step today and would need it. Lost: until then a marker written in a `///` comment is not seen by the tools that read `//` alone.
- **Evidence**: 21 red runs in 2 tasks of 6,053 from 23 to 28 December, 20 of them one task's (my count of the event log). Cost: 17.1 min in two days (reds.txt). The rewrite: `comment-form-fix` in scripts/make/builder-checks.mk.
- **Questions**: later FAILS (the row itself says promotion could rewrite them once for all); seen FAILS (2 tasks in five days)
- **Reader**: `a54f09726edf69bb8`, acted on by S2274

## builder-checks: rust test --reaching: ADOPT

- **Later**: A fault here breaks `develop` for all who start from it. Left to promotion, the reds builders now mend themselves would reach it: 147 tasks in two days, against 166 promotions. Each would turn a shared batch red and need a repair.
- **Evidence**: My count from the event log, 2026-12-26 and 27: 133 of 456 tasks' first compiling runs were red, as were 53 of 274 runs straight after a green `make rust-test` (flaky reds not separated out). `lane.jsonl` shows 10 changes ejected as red in those days. Promotion does run each changed crate whole (`rust/gate/crates/rustc/src/rustc/reaching.rs`, header). `reds.txt` gives 3,026 min of builds and 633 of tests as summed lines; the tests are 285 min with overlaps merged.
- **Questions**: all hold
- **Reader**: `a2b0e2c5c4d0cbd24`

## builder-checks: waits and builds: ADOPT

- **Later**: This is no check but the turn-taking for compilers, so there is nothing to ask afterward. It must act while builders compile, or together they pass the memory at which the guard kills. Its count of 8 places is a GUESS.
- **Evidence**: `docs/process/COMPILER_PLACES_SHARED/why.md:4` (its authors' fitted line): 3.83 GiB plus 0.235 a compiler, so 5.7 at eight, against kills at about 9.3. `reds.txt`: 628 min of slot-wait over 678 waits in two days, 40 of slot-tell, 15 of tool-build and 1.5 of link-heal. By my overlap count, 172 of the 628 also lie inside build lines, so they must not be added to step 1's.
- **Questions**: all hold
- **Reader**: `a2b0e2c5c4d0cbd24`

## make rust-test: ADOPT

- **Later**: It answers the builder while the code is being written, which no later stage can do. Without it each try would be a whole `make builder-checks`, or the fault would reach promotion. The builds it makes stay in the tree for the closing check.
- **Evidence**: My count from the event log, both days: 252 of 365 tasks met a red test in it (tests written red first are among them), over 1,323 runs that built or tested. It took 2,869 min with overlaps merged, 2,292 of them building. `docs/instructions/builder/common.md:109` asks for `ONLY=`, yet 1,104 of 2,121 test lines ran a crate whole. That costs little: a mean of 8.9 s against 6.9.
- **Questions**: all hold
- **Reader**: `a2b0e2c5c4d0cbd24`

## make crate-checks: ADOPT

- **Later**: Validation has already found the fault. Only a builder sent to mend coverage, or a fix-up, runs this, to see its lines covered before handing in. Without it each try would cost another validation round. Other builders never run it.
- **Evidence**: `docs/instructions/builder/fix.md:64` and `fixup.md:8` name who runs it. `cost-2026-12-26.txt` and `cost-2026-12-27.txt` show 0 calls. My log count finds its last run in a pool builder's tree on 2026-12-22, and four on 2026-12-24 in other trees. The row's 0.0 GB-min for 85 min of compiling cannot be right and should read as not measured.
- **Questions**: all hold
- **Reader**: `a2b0e2c5c4d0cbd24`

## builder-checks:shared-build: ADOPT

- **Later**: Part of `rust test --reaching` and of `make rust-test`, not a step: the life of the compiler cache's server during a run. Promotion already does the once-for-all part by filling the cache. Name it under their rows' `logged`, its minutes never added.
- **Evidence**: `rust/gate/crates/rustc/src/rustc/shared.rs:33-35`, one server and one line a run. My overlap count: of its 1,715 min in `builder-checks`, 1,435 lie inside build lines and 135 inside test lines; 115 lie under no other line. S1811's results: 78% of the unchanged libraries asked for were served, against a bar of 19%.
- **Questions**: all hold
- **Reader**: `a2b0e2c5c4d0cbd24`

## builder-checks:reach-pick: ADOPT

- **Later**: Part of `rust test --reaching`: it chooses which tests that step runs, so it must come before them in the builder's tree. Promotion runs the crates whole anyway. Without it builders would run every test of each changed crate.
- **Evidence**: `reaching.rs:220`. My count, machine's sleep left out: 346 min over 2,269 picks in two days, 198 of them beside no other step. Choosing saved only an estimated 68 to 83 min of tests, but part of the pick is tree reading a whole run needs too (4.2 s a run in `make rust-test`). S2225 (dc4ba6c729, landed 2026-12-27) cut a 46-crate pick from about 49 s to 4.5, by its author's timing.
- **Questions**: all hold, narrowly. If S2225's look finds wide picks still above its 5 s bar, `minutes_day` fails and running the crates whole is the cheaper choice.
- **Reader**: `a2b0e2c5c4d0cbd24`

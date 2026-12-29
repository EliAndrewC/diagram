# How we work, and why: the process decisions with their reasoning and numbers - part 10 of 11

Part 10 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## The host's io is reported, not deciding; its owed steps given back (470 T119, from 470 T118's measurement, 2026-12-05)

**DECIDED** (on the GM's ask, 2026-12-05, with the count held at 2 by "host io full avg300 over 5% for 10 min (13.6% now)", `F503/rulings-2026-12-05/part-2.md`, "The host's io is reported, not deciding; its owed steps given back (2026-12-05)"). 470 T118 measured that it is neither (`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-04/470-t118-host-io-line/`, the
sampler's 43.5 h, 2026-12-03T03:43Z to 2026-12-05T02:40Z): the host's io full avg300 is this container's own (0.93 of it where
over 5%; the other containers' avg60 max 3.4%), driven by the lane's gate and the tier, not builders (builder checks alone 0.25%
avg10 mean; 1.71 to 1.75 with 1 to 3 trees at work). It was over 5% in 4.0% of samples, and over it builder check spans ran 0.98
of their group's median against 1.00 under; task minutes have Spearman 0.02 with it over 170 tasks (median 9.4 min over 5%
against 9.3 under 1%). The three step-downs sampled left as many trees at work or more, and the io at 9.7-13.8% with none at work.
So the tiers' knob `host-io-report-only` (as 470 T106's `slot-wait-report-only`) is set **on** (the only way since 503 T70, with no switch): the
host's io still lands on each sample's row and in the step-up's words, but steps nothing down and holds no up, and an owed host
step is given back at the next sample past the step gap (`rust/gate/crates/measure_sampler/src/measure/sampler/adjust.rs`, `Deciding`).
Memory (the shared cap and the handout's line) and the process slots stay hard step-down reasons, and a busy other container
stays deciding (its io is not this container's). **Declined:** a raised line - no level of the reading predicted a slower
builder, so any line would be a GUESS standing in for one. **Reopens** if builder check spans or task minutes are measured slower
while the host's io is high, or a step-down is measured lowering it (`docs/process/audits/builder-count-auto.md`).

## A tier review's edge finding is carried as a task, not fixed in place (a prose one fixed in place while its guard reads tripped) - a trial (468 T165, the GM, 2026-12-05)

**DECIDED** (the GM, 2026-12-05, his fifty-fourth message, `F503/rulings-2026-12-05/part-1.md`, RN-073, and his follow-up, `F503/rulings-2026-12-05/part-1.md`, RN-074;
`docs/process/reviewer-notes.md`). A batch's own tier review finding of class `edge` (and `prose`, but for the guard
below, which holds it back) is carried when
`make tier-review DO=record` records the reply: filed as a task tied to its commit under its change's feature (a trivial one -
a prose title - folded into the next fix-up's list, 468 T152's rule), deferred to it, so it holds nothing and draws no fix-up.
`scope`, `redo` and `interface` findings, `prose` while its guard reads tripped, and every gate red, stay fix-in-place (`tier_review::CARRIED`,
`rust/gate/crates/lane_dispatch/src/review.rs`'s `record`). Over 2026-11-28 04:10Z to 12-05 04:10Z, 93 findings were fixed in place
(edge 56, prose 23, scope 11, redo 2, interface 1) and 3 carried; a fix-up build took a median 14 min and 21 of 47 checked fix-ups
drew new findings (the session's measurement, 2026-12-05, scratchpad `batches.csv`).

**The deciding metric** (the fifty-third message's rule): landing throughput, changes reaching main per hour through the lane.
**Before:** 240 changes landed by 146 lane batches in the 168 h of 2026-11-28 04:10Z to 12-05 04:10Z, **1.43 an hour** (74 of the
146 landed nothing, 3,031 of 5,071 batch minutes; `batches.csv`'s `landed` column, lane batches with changes).

**The guard** (the forty-ninth message's bar): the tooling class's filed-to-closed ratio, task boxes of features 461-475 on
`staging` (filed: a box first appearing in the window, open, on no tasks file before it; closed: its line ticked or removed; the
method of scratchpad `filed-closed-by-round.md`, script `468-t165/fc.py`). **Before:** **0.92** over the same week (1,104 filed,
1,194 closed, planned decompositions included), **1.53** over its last day (66 filed, 43 closed, 463 T148-T159's planned twelve
among them). Read as the GM set it: if the ratio nears 0.7, prose goes back to fix-in-place. It stands at 0.92, past 0.7, before
the trial begins, so the guard reads TRIPPED at the start: `prose` stays fix-in-place and `edge` alone is carried
(`tier_review::CARRIED = [Edge]`; the tier review's f239 on 01371dec82, which refused an earlier reading that loosened the bar to
"rising past 0.92" - a threshold neither the task line nor the GM set). Prose joins the carried classes only if the GM rules so.

**After:** owed - the same two numbers over the week after this lands, written here beside the before-figures.

## Validation's lint goes back to the small lane (468 T231, measured by its builder, 2026-12-06)

**DECIDED** (T231's line: "keep the width or set it 0"): **set it 0**, built by 468 T256. Measured
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-06/468-t231-lint-width/results.md`): in the lane's 15 validations since `LINT_OWN` (2026-12-05T20:16Z
to 2026-12-06T02:35Z, 8 one pass at a time, 7 wide) the static group's wall was `rust cover`'s in 14, the wide lint ending 109-449
s before the cover, so the width cannot shorten the group's wall while the cover runs; interleaved in a pool tree at matched load,
4 runs a side, the wide lint took 154.1 s mean (CPU 169.0 s, 84 units compiled, wide-slot waits 0-109 s) against the lane's 119.3 s
(CPU 60.0 s, 33 units). The cover build started a median 32 s into a wide validation against 12 s before - a reading, not
attributed to the lint's wide slot. **Declined:** a wider width or a shared place (each place re-checks a changed dependency; one
place serializes on cargo's lock). **Reopens** if the cover leaves the static group's critical path (the lint then setting the
wall in most validations).

## The hooks and guards run develop's copy, main's the fallback (477 T45, the GM 2026-12-07; candidate ident HOOK_AND_GUARD_BRANCH, 479)

**The question** (the GM, 2026-12-07), `F503/rulings-2026-12-07.md`, RN-101. The task line's reason: T33, T37
and T38 waited behind a 2h40m stall.

**What was already so** (read 2026-12-07 by T45's builder): the guard BINARY a hook runs has been develop's since 464 T62
(`scripts/hooks/karo-guard.sh`, "THE TOOLS FROM DEVELOP": `~/.cache/l7r-tools/good`, at develop's tip dcc4a69937 at the time,
`on` naming the coordinator's tree). T33's guard fix (953e14d2ed) reached develop at 01:13Z and main at 01:58Z, so a guard fix
waits for promotion to develop, not for main. What stayed main's: the launcher `scripts/hooks/karo-hook` and the dispatcher
`karo-guard.sh` (the `/karo` mirror's copies, 449 R6). A build that failed kept develop's last good build. A crash of develop's
guard had no fallback: `exec` handed the hook's exit to the harness, where it counted as a non-blocking error and the call went
through unguarded.

**DECIDED** (built by 477 T45):
- **The guards are develop's, the shell main's** (the shell too is develop's since 2026-12-24, below). The dispatcher stays main's because it IS the fallback: a develop copy with a
  syntax error exits 2, bash's own code for one. The harness reads exit 2 as a block, so every call of every session would be
  blocked: the lockout itself.
- **The lockout fallback** (the part that cannot be negotiated away): a hook's call runs develop's good guard as a child, its
  input read first. Where that guard crashes (any exit but 0, a pass, and 2, a block: a panic's 101, a signal's 128+n, an exec
  failure's 126), main's own guard answers the same input. The crash is written to the guard log (event `develop-crashed`, with
  its exit) and said on stderr. Where develop's last tools build failed (`~/.cache/l7r-tools/failed`, stamped by
  `lib/tool-source.sh` and cleared by its next good build), main's guard answers without asking develop's. This is the task
  line's literal ask; until T45 the last good develop build answered instead.
- **Pinned** by `tests/hooks/test-karo-guard.sh` case 6j: a crashing develop guard, one killed by a signal, a stamped failed
  build, and develop's own block and pass passed through. Run against the old wrapper: 5 of the new checks failed (the crash's
  answer, exit and guard-log entry, the signal, the failed build). After the change: 159 passed, 0 failed.
- **Cost**: reading the input first costs about 0.6 ms a hook call. Medians of 80 interleaved calls at a 55-byte input were 3.33
  ms before and 3.96 ms after, under a stub guard at load 76, 2026-12-07. Reproduce: time the HEAD^ and HEAD copies of
  `karo-guard.sh` with `KARO_GUARD_HOOK=1 KARO_TOOLS_DIR=<a tools fixture>` alternately.

**Not covered**: a develop guard that blocks wrongly with exit 2 (a block is its answer, so no wrapper can tell it from a right
one), and a develop guard that hangs (the harness's hook timeout ends it as a non-blocking error, unguarded). Both are mended by a
revert on develop, as 464 T62 accepted.

**Reopens** if the process reviewer's ruling on HOOK_AND_GUARD_BRANCH (479) takes the guards back to main. It also reopens if a
develop guard's wrong block locks sessions out (the case above that the fallback does not catch), or if the guard log's
`develop-crashed` entries show main's guard answering for long stretches. In that last case main's older guards would be doing
the work, and the last good develop build may be the better fallback for a failed build.

**THE SCRIPTS ARE DEVELOP'S TOO** (the GM, 2026-12-24, 10:11 AM Eastern, `F503/rulings-2026-12-24.md`,
"The scripts are develop's too (2026-12-24)").

- **What ran from the main checkout**: the hooks' dispatcher, the container's setup, and every script or file a guard reads by
  `KARO_GUARD_TREE` (the gate launcher, `writer-alive.sh`, the watchdog's loop, the Makefile, the list of blocked hosts). The agents a
  runner starts were also handed the runner's own tree, `.worktrees/land`, as `KARO_GATE_TREE`.
- **What they run now**: the scripts kept in `~/.cache/l7r-tools/good/` with develop's build (`tools_shell`,
  `scripts/hooks/lib/tool-refresh.sh`), kept only once each parses and the dispatcher passes a call of every event. A guard finds them by
  `rust/guard/shared/base/src/kept_tree.rs`. An agent's launcher names its own tree.
- **What stays the main checkout's**: git's common directory, the rendered maps, the comparison with GitHub's main, the ledgers and
  archives under `.tooling/`, and the fallback.
- **No lockout**: `scripts/hooks/karo-hook` runs the kept dispatcher as a child whose pass is exit 80 and block 82. Any other exit,
  a syntax error's 2 among them, sends the same input to the main checkout's copy, then the tree's own. Pinned by
  `tests/hooks/test-karo-hook.sh`, section 3, which breaks the kept copy six ways and fires every event.
- **Cost**: a hook call's CPU, 17.4 ms before and 14.5 after with a 2 KB input, 11.9 and 10.0 with 60 KB (best of 3 rounds of 60
  interleaved calls, a stub guard, load 65, 2026-12-24). The kept dispatcher is POSIX sh; as bash it was 10.3 before and 10.8 after.
- **Not changed**: while develop's last tools build stands failed, the main checkout's guard and scripts answer.

## The guard table's process idents counted before any is written (481 T02, spec FR-004 and SC-003, plan D10 and D11, 2026-12-07)

**DECIDED** by 481's spec and plan, not here: the count is the measurement SC-003 asks to stand before any of 481's idents is
written, so that the idents written later can be checked against it. **Measured** (`F481/measurements/2026-12-07/481-t02-count/`,
its `count.jsonl` and `groups.tsv`, at base 0c3bc66dfb): the guard table's 85 rows and the knob table's 33 knobs, each read once
and sorted by hand into the process decisions it enforces, come to 99 idents (91 from rows, 8 from knobs alone), 5 retired, 6
exceptions. **Command**: no one command counts decisions; the rows and knobs by `grep -c` of the tables' lines less their headers,
the idents by `cut -f6 groups.tsv | tr ',' '\n' | grep -v -e '^-$' -e '^idents$' | sort -u | wc -l` (each
cell's comma-separated list split into single idents first), as `count.jsonl` records. **Weighed and not taken**: writing the idents
first and counting what was written (the count would then check nothing). **Falsifier**: 481's written idents differing from
this count by more than the rows the parts re-sort, each difference unexplained in its part's tick note. This entry exists
because the audit register refuses a saved measurement no entry names (451 T320); lane-281's fix-up wrote it.

## Every Rust test timed; three levers filed, the fast-test tier left for the GM (477 T624, measured by its builder, 2026-12-16)

**Left for more data, and for the GM's ruling on one trade.** The GM asked on 2026-12-16 (477 `request.md`, "test speed") for
every test's own time and a proposal for a fast unit-test tier. **Measured**: `F491/measurements/2026-12-16/test-speed/results.md`,
with its scripts, `crates.md` and `tests-over-100ms.tsv`. Each of the 42 test binaries was run directly, one at a time, with
libtest's per-test times, serially and in parallel at two loads.

- **The spread.** 9,507 tests take 2,790 s serial. The 2,969 at 100 ms or more take 96% of that time, and the 6,538 under 100 ms
  take 125 s.
- **One test.** `wait_reply::tests::a_resumed_agents_earlier_reply_is_owed_until_a_new_one_follows_it` takes 480 s,
  because it waits out the real 160 s `WAIT` three times. It was 31,110 s of the correctness tier's 52,136 s of test-step wall time
  from 2026-12-09 to 2026-12-16.
- **Contention.** A test's parallel time over its serial time was p90 2.1x at load 12 to 29 and 8.0x at load 50 to 100.

**Command**: `run-binaries.sh <out> ser|par` and `tests-tsv.sh` in the record's directory. The tier's figures come from the jq
reading over `/karo/.git/karo-events/*.jsonl` that the record gives.

**Filed**:

- T635: the reviews wait, about 66 minutes a day.
- T642: a lane test's real `sleep 6`, 5 minutes a day (GUESS).
- T647: the fast tier. Fast means under 100 ms serial. The correctness tier runs the fast tests alone, under a 1 s reported
  ceiling. The slow tests move to validation. Its trade is that a slow test's red is met at validation, by an ejection, not at
  promotion. That trade is the GM's to rule on before T647 builds.

**Weighed and not taken**: dropping the three hook suites that only re-run guard tests (`repo-safety`, `shell-check`,
`source-block`), at about 2.7 minutes a day.

**Falsifier**: a serial re-run whose spread moves the 100 ms line's share past 10% of the serial sum, or a tier run of the fast
tests alone that does not cut the test step's p90 of 53 s.

## The first census picks lane `runner::run`; the order after it moved (491 T02, measured by its builder, 2026-12-17)

**Taken, as plan D2 and D3 ask.** Feature 491 (fast tests) picks each module by a census taken before its work begins.
**Measured**: `F491/measurements/2026-12-17/491-runner-run/results.md`, with its scripts, `modules.tsv`, `suites.tsv`
and the tier's split. Each Rust test ran alone, as 477 T624's method runs it, and each hook suite ran serially, with the host's
load beside each run.

- **The pick.** Lane `runner::run` is the slowest module: 412 tests, 488.5 s serial. It is T03's module, as D6 expected.
- **The order moved.** After it come `sync-with-main` 163.4 s, lane `snapshot` 100.4, `entry-gate` 99.8, rustc `rustc` 88.8,
  `review-gate` 86.5, land `hand_in` 61.1 (D2's second, at 268) and land `file_staged` 55.5. Inside `runner::run`, `tests::fixup`
  (64.8 s) and `tests::stream` (62.0 s) now outweigh the rest of `tests::snapshot` (52.2 s).
- **The tier's baseline** (2026-12-15T12Z to 12-17T12Z). Test-side is 1,205 minutes summed, or 783 with the suites' overlap
  merged. Build-side is 1,087 minutes. The runs holding the lane crate took 229.3 test-step minutes at a mean load of 28.2.

**Command**: the record's `run-binaries.sh`, `tests-tsv.sh`, `modules.sh`, `suites.sh` and `tier-split.sh`.

**Weighed and not taken**: reading the census from 477 T624's record, which D2 rules out ("taken, not read from the record").

**Falsifier**: a census before T04 whose `runner::run` groups put `tests::snapshot::review` below the rest of `tests::snapshot`.

<!-- PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten -->
## Every Rust test timed again; 47 follow-ups hold every test of 100 ms or more (491 T24, measured by its builder, 2026-12-21)

**Taken, on the GM's words** of 2026-12-21 (491 T24's line): a unit test over 100 ms is rewritten, one over 10 ms too unless a named
list gives its reason, and the work is not limited to the slowest. **Measured**:
`docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-21/test-census/results.md`, with its scripts, `tests.tsv` and `tasks.tsv`.

- **The count.** Of 10,749 tests, 4,516 took 100 ms or more: 97% of the 4,311 s they take one at a time. The host's load was 44 to
  112. Divided by the median slow-down against 491 T02's census (2.12 times), about 3,300 would be over the bar on a quieter host.
- **The cause.** Where process starts were counted (1,458 of the 4,516), 89% of the slow tests start `git`. Tests that read the real
  repository are 89 of the slow ones, 301 s together.
- **Filed.** 47 tasks, T25 and T27 to T72, each a module or two of 32 to 142 slow tests, ranked by minutes a day saved for
  each builder-hour. 33 tests stay with the open T09, T13 and T14.

**Command**: the record's `binaries.sh`, `run-binaries.sh`, `tests-tsv.sh`, `spy.sh` and `assign.sh`.

**Weighed and not taken**: moving slow tests to a later tier (477 T647, held for the GM's ruling); waiting for a quiet host, since the
ranking needs no exact time and each task times its own tests again; a smaller set of only the largest modules, which the GM ruled out.

**Falsifier**: the first three follow-ups to land, timed before and after on one host, saving less than half of their tests'
seconds, or a follow-up whose tests are mostly under 100 ms when timed again.

## Lane `runner::run` after its refactor: builds, not tests, now fill the tier (491 T10, measured by its builder, 2026-12-26)

**Measured**: `F491/measurements/2026-12-17/491-runner-run/t10-results.md`, with its scripts. The tier's figures are an interim, the two
days ending as T09 landed; F491.T82 reads the two days after.

- **The module**: 488.5 s one at a time before, 319.5 s now on a busier host. About half is 34 whole-run tests `lane_batch` runs again (S1354,
  S1903); each test once is 164.5 s.
- **The tier**, minutes a step was running in two days: test-side 572 to 222, build-side 958 to 1,771. Other modules and settings moved it too.

**Decided**: no new lever filed; the two open tasks hold what is left. **Weighed and not taken**: waiting two days to report at all.
**Falsifier**: T82's window with the test side above the build side. **Command**: `t10-tier.py`, `t10-sides.py`, `t10-serial.py`.

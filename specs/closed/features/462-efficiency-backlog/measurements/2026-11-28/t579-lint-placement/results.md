# 462 T579: where lint runs, and one compile for the test build and the lint

Measured 2026-11-28, 18:50-19:15 UTC, from the pool tree `diagram-backlog-b1` (no source file changed). Three questions:
(1) what the builder's tier would lose and gain with no lint in `make builder-checks`, read from the day's record;
(2) whether clippy's driver can stand in for the compiler in the test build, tried on `rust/gate/crates/lane` in a scratch
copy; (3) what remains of (2) once (1) is answered.

**Verdict: build neither now.** The move (1) saves about 134 check minutes a day in the builders' trees and would cost
390 to 620 minutes at the develop-to-main tier at this day's 34 batches; it breaks even at 5 to 8 lint-red batches a day.
The shared compile (2) saved between nothing and half of one clippy pass's CPU a crate, inside the noise of three runs, at
most about 40 minutes a day in the builders' trees, and it cannot ride the coverage build. The larger lever the record
shows is the landing tier's own lint: 173 minutes that day, 0 red of 828 lines, filed as T581.

## 1. Where lint runs - from the record

**Method.** The `Phase` lines of `/diagram/.clones/diagram-backlog/.git/l7r-events/*.jsonl` whose `t0` lies in
2026-11-28T00:00Z to 18:50Z (17,472 lines when first read at 18:54Z), `grep -a '"ev":"Phase"'`, the feature taken from the
file's name. The builders' trees are the four pool trees (`clone` ending `-b1`, `-t269`, `-t270`, `-t271`). `t579-runs.py`
sums them by `make` and `step`, groups a tree's `build`, `test`, `lint` and `format` lines into check RUNS (a new run where
the task changes, 20 s pass with no line, or the step order starts over), and writes `t579-runs.txt`; `t579-streaks.py`
groups a task's lint-red runs into STREAKS (red on lint until its next run with no lint red) and writes `t579-streaks.txt`.

The two scripts' inputs, made in a scratch directory (E = the events directory above):

    for f in $E/*.jsonl; do n=$(basename $f .jsonl); grep -a '"ev":"Phase"' $f | grep -a '"t0":"2026-11-28' \
      | sed "s/^{/{\"feat\":\"${n%%-*}\",/"; done > t579-phase.jsonl
    grep -ah '"ev":"PostToolUse' $E/*.jsonl | grep -a '"t":"2026-11-28' | grep -a '"tool":"\(Edit\|Write\|Bash\)"' \
      | grep -a 'diagram-backlog-\(b1\|t269\|t270\|t271\)/rust/' > t579-writes.jsonl
    python3 t579-runs.py > t579-runs.txt && python3 t579-streaks.py > t579-streaks.txt

**The session's figures, re-derived.** A "pass" in them is one `lint` (or `format`) line - one crate's lint, which is two
or three clippy passes - not one clippy pass.

| what | lines | red | minutes |
|---|---|---|---|
| `builder-checks` lint | 407 | 96 (24%) | 122.1 |
| `crate-checks` lint (the coverage-repair builders) | 8 | 2 | 2.7 |
| `builder-checks` format | 357 | 91 | 4.5 |
| `make format` (the fixing command) | 225 | 20 | 1.8 |
| `builder-checks` build | 442 | 18 | 117.0 |
| `builder-checks` test | 384 | 9 | 71.3 |
| `builder-checks` slot-wait | 63 | 0 | 32.7 |

The session's "lint 123 min, 96 of 402 red" is the first row read a few minutes earlier (the day was still running);
"format 6 min, 111 of 580 red" is rows three and four together (582 lines, 111 red, 6.3 min). The check's own format is
357 lines, 91 red, 4.5 min.

**What the lint minutes hold.** 36 of the 63 slot-wait lines lie inside a lint line's span: 18.5 of the 122.1 minutes are a
lint pass waiting for a build slot, not linting (12.8 more of the slot-wait minutes lie inside build lines). The 96 red lines are 25.6 minutes. A lint line's
median is 9.4 s, mean 18.0 s; a build line's 7.8 s and 15.9 s.

**By run and by task.**

| what | count |
|---|---|
| builder tasks that ran `make builder-checks` | 58 (461: 42, 462: 16) |
| check runs | 226 (3.9 a task), 296.8 min wall, median 48 s |
| runs red on anything | 96 |
| runs with a lint red | 59 (build and test green in 47; lint the ONLY red in 26) |
| runs with a format red | 61 |
| tasks with at least one lint red | 31 of 58 (53%) |
| tasks whose last run was red on anything | 0 |
| lint-red streaks | 39, in 31 tasks: 25 of one red run, 9 of two, 4 of three, 1 of four |
| streaks red in two or more crates | 13 of 39, holding 61 of the 96 red lines |

A red lint line is not a cause: clippy checks a crate's member dependencies too, so one finding in `task` or `shared` is a
red line for each dependent crate the run names (462 T560: 6 red lines, one file written, green 37 s later).

**What each lint red cost.** Each lint-red run was followed by one more run: 59 reruns, 63.1 min wall. 26 of them followed
a run whose only red was lint - 20.5 min wall, 8.9 of it lint - and are the reruns lint alone caused. The time from a
streak's first red to its green run, less the reruns' own wall, is what the builder spent fixing: median 41 s, 75th
percentile 68 s, 90th 99 s, longest 286 s, 40.1 min over the 39 streaks.

**What kind each red was.** The lint's text is kept nowhere: a `Phase` line holds the exit code alone, and the trees' kept
logs hold no clippy output of that day (`grep -rlaI 'clippy::'` over the clone's git directory and its worktrees' finds
only `closing-checks/*/static.log` of 2026-11-26). So the kinds are known by text for a few and by size for all:

- By text: of the 10 handoff files written that day (`.git/l7r-handoffs/`, modified from 2026-11-28T00:00Z), four name a
  lint: `similar_names` three times (mechanical: a rename) and `type_complexity` once (structural: a type alias). The
  landing lane's attempt logs name none - the landing tier's lint was never red (below). The day's commits add no
  `allow` or `expect` of a clippy lint (`git log --since=2026-11-28T00:00Z -p -- rust`, added lines): every red was fixed
  in the code. The day's added plan prose names `too_many_lines` twice (one a helper split out "to keep `cli` under" it:
  structural) and two cast lints once each. The session's count of `too_many_lines` in the builders' reports (16) is the transcript's and was not
  re-derived here.
- By size, all 39 streaks (the files a streak wrote are the Edit calls' paths and the shell-written files of the event
  log's `PostToolUse` lines, `*.rs` under the tree): 27 were fixed in under 60 s and 9 in 60 to 120 s; 3 took 200 s or more
  (462 T549 276 s, 461 T95 286 s, 461 T109 235 s with 14 writes over 6 files). 9 streaks wrote three or more Rust files
  and 5 took three or more red runs; 11 streaks meet any of the three marks.

So the structural share is 3 of 39 streaks (8%) by the fixing time and at most 11 of 39 (28%) by the widest mark; the
rest are one-minute fixes. A proxy, labeled as one: no line says which lint fired (filed as T580).

**The move, priced.** With no lint in `make builder-checks` (format staying):

- GAIN in the builders' trees: 122.1 min of lint lines (18.5 of it slot waits) and the 11.6 min of the lint-only reruns
  that is not lint - about 134 min of check time a day, spread over three or four trees. The 40.1 min of fixing moves; it
  is not saved.
- LOSS: every lint finding reaches the batch. 31 of 58 tasks (53%) had one. The day's lane formed 34 batches (19 of one
  hand-in, 8 of two, 3 of three, 1 of four, 3 of six; `l7r-lane/lane.jsonl`); at 53% a hand-in, about 23 of them hold a
  lint red (19 x 0.53 + 8 x 0.78 + 3 x 0.90 + 0.95 + 3 x 0.99). Each owes 461 FR-004's fix-up builder and one more gate.
  A gate's median that day was 405 s in the landing tree (33 gates) and 287 s in the clone (18); a fresh builder's
  re-reading is 10 to 20 min (`scripts/container/builder-brief.md`'s figure for a successor after a context-cap handoff,
  2026-11-24/25, BORROWED here for a fix-up builder: none has run yet). So 17 to 27 min a
  lint-red batch, 390 to 620 min a day, on the lane's one serial path. The verdict does not rest on the borrowed figure:
  23 batches x 405 s is about 155 min of extra gate alone, over the 134 min saved. Both are
  less where the batch already owes its fix-up and second gate for coverage (13 of the day's 51 gates were red on anything; 7 of the 23 repairs name a coverage unit).
- The structural share falls on the fix-up builder: 3 to 11 restructurings a day (a function split, a type alias) by a
  builder that did not write the function, where the author took 235 to 286 s.
- BREAK-EVEN: 134 min saved against 17 to 27 min a lint-red batch is 5 to 8 lint-red batches a day. The move pays where
  a day's hand-ins land in fewer batches than that, or where a batch's fix-up builder is owed anyway.

## 2. One compile - the trial

**Method.** `git archive HEAD rust .cargo clippy.toml scripts/land-alone.sh` of the tree (HEAD 2388e7c4ba) into a scratch
copy, a scratch `CARGO_TARGET_DIR`, cargo 1.87.0, `CARGO_BUILD_JOBS=6`, `--offline`; both removed afterwards (1,638 MB).
`t579-step.sh` runs one cargo call under `/usr/bin/time` and counts cargo's JSON artifact lines (`fresh` false = built);
`t579-cycle.sh` makes a body edit (`std::hint::black_box(<n>);` at the head of a function) before EACH call, three
rounds, the order rotating. Every line is in `t579-trial.log`, with the 1-minute load at its start (17 to 33, 22 cores:
the lane and three other builders beside it), so CPU seconds (user + sys) are the comparison and wall is beside them.

- (a) the plain test build: `cargo test --no-run --message-format=json --quiet --manifest-path <crate>`, as
  `rustc/kept.rs` asks it.
- (b) the lint's passes (`rustc/lint.rs`): `cargo clippy --quiet --all-targets -- -D warnings`, then the same with
  `--all-features`; `lane` does not name itself in its dev-dependencies, so it has no third (`--lib`) pass.
- (c) the wrapped test build: (a) with the two variables cargo clippy itself sets, read from a live `clippy-driver`'s
  `/proc/<pid>/environ` (`t579-envsample.sh`, `t579-clippy-env.txt`): `RUSTC_WORKSPACE_WRAPPER=<toolchain>/bin/clippy-driver`
  and `CLIPPY_ARGS=-D__CLIPPY_HACKERY__warnings__CLIPPY_HACKERY__`. The lint levels of `[workspace.lints]` are on every
  rustc command line already (`--deny=clippy::pedantic ...`, `t579-clippy-cmdline.txt`), the plain build's too.

**Figures, CPU seconds (wall seconds), three runs each.**

| case | (a) plain | (b) clippy pass 1 | (b) pass 2 | (c) wrapped | (a)+(b) | (c) saves |
|---|---|---|---|---|---|---|
| body edit in `lane` (2 units built) | 4.58, 3.95, 4.11 (2.9, 4.2, 1.6) | 3.00, 2.07, 2.25 (3.2, 4.1, 1.7) | 0.17, 0.21, 0.12 | 5.29, 5.24, 8.35 (2.7, 2.9, 5.0) | mean 6.82 | mean 0.5 (8%), by medians 1.2 |
| body edit in its dependency `task` (3 units) | 19.00, 14.73, 14.28 (14.3, 39.2, 9.0) | 6.27, 4.66, 5.55 (9.0, 4.0, 5.8) | 0.21, 0.16, 0.13 | 23.20, 19.98, 13.26 (24.4, 13.2, 5.5) | mean 21.67 | mean 2.9 (13%) |
| `task`'s own test target, first build (2 units, one run) | 63.62 (17.5) | 6.50 (5.6) | 0.13 | 71.42 (50.4) | 70.25 | -1.2 |
| cold, `lane` and its 13 member dependencies | 639.66 (143.8), 36 units with the 22 outside crates | 88.94 (77.9) | 0.28 | 531.70 (129.7), the 14 members alone | - | - |

Read: the wrapped build costs about what the plain build and one clippy pass cost together, less 0 to 3 CPU seconds a
crate. Against the clippy pass it replaces (2.4, 5.5 and 6.5 CPU s) that is between nothing and about half, and the
spread of three runs (the wrapped `lane` build ran 5.2 to 8.4 s) is as wide as the saving. A check-mode clippy pass is
cheap beside a codegen build (cold: 89 against 640 CPU s), and most of what it costs is the lints themselves, which the
wrapped build runs too; the front end both share is the small part.

**Findings equal?** Two lints injected in the scratch copy's `lane/src/lane.rs` (`clippy::len_zero`,
`clippy::needless_borrow`):

- (b) reports 4 messages (each lint for the lib and for its test build), level error, exit 101.
- (c) with `-D warnings` reports the same 4, level error, exit 101 - and builds NO test binary: a finding is a failed
  build, which the task's line rules out ("a finding red, never a failed build").
- (c) with `CLIPPY_ARGS=--cap-lints__CLIPPY_HACKERY__warn__CLIPPY_HACKERY__` reports the same 4 as warnings, exit 0, the
  test binary built; a second call with every unit fresh replays the 4 (cargo keeps a unit's diagnostics). So findings can
  be collected from the build's JSON and judged red by the tool. The cap lowers rustc's own denied warnings with them,
  so the tool must count every warning.
- Changing `CLIPPY_ARGS` rebuilt all 14 member units (672 CPU s, 169 s wall): the variable is part of a wrapped unit's
  key, so every wrapped build of a tree must set the same words.

**Do a wrapped and a plain build re-key each other?** No: (a), then (c), then (a), then (c) - the second (a) and (c) built
0 units, 36 fresh. They coexist as two sets of artifacts: the wrapped build of the 14 members added 628 MB to an 838 MB
target (669 MB after the plain build alone). So a build without the wrapper does not spoil one with it, but a tree that
runs both kinds holds both sets and builds its members twice from cold; a pre-warm would have to warm the wrapped kind.

**What cannot be shared.**

- Pass 2 (`--all-features`) cost 0.1 to 0.3 CPU s here - `lane` has no features, so its units are pass 1's. It is nearly
  free already where a crate and its dependencies gain no feature from it; where they do, it is a second cfg the test
  build does not compile.
- The third pass (`--lib`, for the six crates that name themselves) compiles the test-only feature off: not the test
  build's cfg.
- The coverage build: `rustc/cover.rs` already sets `RUSTC_WORKSPACE_WRAPPER` (the script that adds
  `-C instrument-coverage --cfg=coverage` for the workspace's crates), and it compiles `cfg(coverage)`, not the cfg the
  tools are built with. Clippy cannot ride it without chaining two wrappers and linting another cfg; not tried.

**The workspace was not tried.** The one-crate result gives no saving outside the noise, so a workspace-wide build
(two build slots shared with the lane and three builders) would have bought nothing.

## 3. What remains

The landing tier's figures of the same day (`make land`'s Phase lines in `diagram-backlog-land` and the session clone):

| step | lines | red | minutes |
|---|---|---|---|
| lint | 828 (534 + 294) | 0 | 173.2 (129.1 + 44.1) |
| build (the plain test build) | 50 | 0 | 36.2 |
| cover-build | 140 | 0 | 129.6 |
| gate | 51 | 13 | 657.0, one of 17,226 s among them |

- With lint out of the builder, the shared compile would matter at the landing tier - but there the plain test build is
  36 min against the lint's 173, and the larger build, coverage's, has the wrapper taken. At the trial's best ratio (half
  a clippy pass saved where the test build compiles the same unit) the bound is under 87 min a day and the likely figure
  far lower; at the builder's tier the bound is half of the 78 min of green lint that is not slot waits, about 40 min
  a day. Neither is worth the collection of findings from build JSON, the keyed `CLIPPY_ARGS`, the second set of artifacts and a
  wrapped pre-warm. DECLINED; what would reopen it: a toolchain whose clippy shares the test build's units without a
  wrapper, or lint minutes several times today's.
- The move of lint to the develop-to-main tier loses at this day's 34 batches (390 to 620 min against 134). NOT NOW; what
  would reopen it: 461 T120's fix-up builder landed and batches large enough that a day holds fewer than 5 to 8 lint-red
  ones, with T580's line saying which lint fired so the fix-ups' size can be measured.
- What the record shows instead: lint already runs at BOTH tiers, and the landing tier's 173 min found nothing that day
  (0 red of 828 lines) while compiling something in 826 of them. That is more minutes than the builders' lint, on the
  serial path. Filed as T581 (why no line is told fresh; whether the batch's changed crates and their dependents suffice).
- 18.5 of the builders' 122.1 lint minutes are slot waits inside a lint line. Filed as T582.

## The files

- `t579-runs.py`, `t579-runs.txt` - the sums, the runs, the per-task table.
- `t579-streaks.py`, `t579-streaks.txt` - the 39 streaks, each with its span, fixing time, writes and files.
- `t579-step.sh`, `t579-cycle.sh`, `t579-envsample.sh`, `t579-trial.log` - the trial (they name the scratch paths they ran
  in, since removed); `t579-clippy-env.txt`, `t579-clippy-cmdline.txt` - what cargo clippy sets and passes.

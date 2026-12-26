---
kind: adopted
title: what the correctness tier runs over staging before develop moves
for: the correctness tier (staging to develop) runs the make targets the knob check-tier-checks names, in order - the default rust-changed lint-changed hooks-changed, the Rust tests of the crates whose own files changed since develop, clippy over those crates' own code (lint-changed, 462 T609's own-crate lint at this tier, 464 T101) - its red REPORTED, never ejected (464 T153: named under `reported` on the tier's run and moved lines, develop moved over it, the develop-to-main batch's one fix-up mending it; lane's snapshot::REPORTED) and the hook suites whose hook's own sources changed (461 T182, T188) - read from the clone's docs/settings/switches.json by l7r_lane::tiers::targets before each step of the tier's runner (rust/gate/crates/lane_runner/src/runner/check.rs, knobs), so a make tiers SET= reaches a running tier; set by make tiers SET=check-tier-checks="<targets>" REASON=
measured: 2026-11-29
measurement: before the narrowing, the promotions re-ran 34 to 136 hook suites a ten-minute span (one suite 2 to 194 s; the event log's hook-suite Phase lines under make=check-tier, 2026-11-29), since nearly every suite traces the guard or gate binary nearly every task rebuilds; the precedent for leaving the dependents' tests to develop-to-main, every red correctness-tier attempt of that night (check-1 to check-32): seven rust-test reds, every one a repository-wide test (reviews' agent_sync three times, checks' file_scale four times), none a dependent crate broken by a change to a crate it builds on, no compile break (461 request.md, 2026-11-29); lint-changed (464 T101, 2026-11-30 UTC): l7r-gate rust lint --own <the promotion's develop> on two real promotions' snapshots, check-212 (lane, shared; its tier run 2.8 min) 61.8 s and check-216 (task, guard, shared; 7.2 min) 46.5 s, both RED - each carried the match_same_arms red lane-29 and lane-30 met at the landing - and on this task's own delta (4 crates, 2 kept green) 48.8 s: about 0.8 to 1.0 min added to a promotion that changes Rust, 0.5 s to one that changes none
command: make tiers; make rust-test CRATE=rust/guard/shared/lane ONLY="tiers::tests"; make rust-test CRATE=rust/gate/crates/lane_runner ONLY="runner::check"
falsifier: a red of the develop-to-main tier in a dependent crate's test, or in a hook suite whose hook's own sources did not change, that a builder started at develop's tip built on before it was found (the narrowing let a correctness defect through to develop); or a correctness tier whose runs grow back past about 8 minutes (461 request.md, 2026-11-28 evening: "moving from staging to develop is the one that really needs to be fast")
threshold: one such red that held up a builder's work in a week (GUESS; it reopens the knob)
cost: each promotion's run - the changed crates' tests and the changed hooks' suites and the changed crates' clippy (about 0.8 to 1.0 min where Rust changed, 464 T101); the session's estimate for staging to develop, about 2 to 4 minutes as a rule and up to about 8 (a GUESS from nine lane gates, 2026-11-28); the knob read once a step, no git
last-audited: never
cadence-days: 30
covers: check-tier-checks
covers: CHECK_TIER_CHECKS
---

<!-- PROCESS: CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion, CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation -->
The GM's rulings behind the default, his words (`F461/request.md`):

- 2026-11-28 (evening), `F461/request.md`, "The GM, 2026-11-28 (evening): option 3, as three branches"
- 2026-11-29 (early), `F461/request.md`, "The GM, 2026-11-29 (early): the correctness tier runs the changed crates' tests and only the changed hooks' suites; another dozen small tasks before the develop-to-main tier"
- 2026-11-29, `F461/request.md`, "The GM, 2026-11-29: the crates built on a changed crate are retested at develop-to-main, not staging-to-develop, absent precedent"; the process reviewer is to measure it in time, and until data says otherwise it
  stays at develop-to-main.

Weighed and not taken (the session's): the whole `make rust-test` and `make hooks-test` at this tier - every suite and every crate
built on a changed one run at the develop-to-main promotion instead (`full`, 461 FR-008; `docs/process/audits/land-tier-checks.md`).

<!-- PROCESS: CHECK_RUN_AT_LATEST_STAGE.earlier_only_if_develop_breaks -->
**What earns a check a place here or earlier (the GM, 2026-12-19; `F494/request.md`, RN-213):** faults
that keep reaching `develop` and breaking it for others. That validation is slow, or is the first to find a fault, is not a reason:
it is the stage for lint, coverage and other small faults, and a check added to every builder or promotion must not slow them for it.

## A lint red is reported, never ejected (464 T153)

<!-- PROCESS: CHECK_RUN_AT_LATEST_STAGE.lint_at_validation -->
Since 464 T153 a red of `lint-changed` holds nothing: the tier names it under `reported` on its `run` and `moved` lines and keeps
its output in the attempt file, moves `develop` over it, and ejects no hand-in. The develop-to-main batch's landing gate lints
again, finds it, and the batch's ONE fix-up (461 FR-004, which groups lint with coverage and format) mends it - blocking no
builder. Builders lint only on a lint-repair brief (`BUILDER_LINT=1` named in the CHECKS line only where the REPAIR line names a
lint red), 464 T123's default reversed. A test red beside a lint red is placed and ejected as before; the lint is reported.

Why, in the GM's words (`F462/request.md`, 2026-11-28 evening), `F462/request.md`, "The GM, 2026-11-28 (evening): blocking minutes against non-blocking minutes - the lint trial compared the wrong things". And again on
2026-11-30, when the session had put builder lint back (05:30Z-07:00Z, 464 T123), `F464/request.md`, "The GM, 2026-11-29 (evening): the develop-to-main promotion's time, and its low-hanging fruit".

The measure he rejected: 464 T145 (`F464/measurements/2026-11-30/464-t145-builder-lint/record.md`) compared MACHINE minutes -
152.9 minutes of ejections and repairs with builder lint off against 128.5 minutes of builder lint saved - and kept builder lint
on. Machine minutes on both sides are the wrong comparison: the measure is BLOCKING minutes per landed task, and lint's are zero
once it leaves the builder and the correctness tier stops ejecting on it. An ejection at the correctness tier is blocking (the
task leaves `develop` until its repair lands), which is why the tier reports rather than ejects. What would reopen it: blocking
minutes measured per landed task that lint, as now placed, still adds - not a sum of machine minutes.

**REOPENED AND DECIDED (2026-12-05, the session on the GM's question):** lint leaves promotion altogether - `check-tier-checks`
is `rust-changed hooks-changed` (`make tiers`, committed with its reason). The GM asked whether running the linter at promotion
without enforcing it paid its cost for none of its benefit ("the worst of both worlds"). Measured over check-1101 to check-1202
(2026-12-05 10:07Z-17:39Z; a measure-reader over the tier's Phase events in `.git/l7r-events/*.jsonl` and `lane.jsonl`):
lint-changed ran in SEQUENCE before `develop` moved (snapshot.rs step 3), 955 s of the attempts' 8,339 s (11.5%; median 0 s
where no crate changed, p90 23.8 s) - blocking minutes, since every promotion that changed a crate held `develop` that long;
8 reported reds, and each one's batch was mended by validation's lint fix-up anyway (7 batches), nothing ever acting on the
report. Validation's landing gate still lints every batch and its fix-up mends it, so nothing is lost. What would reopen it: a
consumer of an early lint report that saves validation's fix-up rounds, measured.

**A CRATE'S OWN CLAUDE.md IS NO INPUT OF IT (2026-12-07, 477 T117):** since 477 T110 gave each gate crate its own CLAUDE.md, a row
edit moved that crate's kept keys and `make rust-changed` picked it - `lane`'s tests ran again in 60.0 s (0.8 s standing) on one
appended line, and 245 of the 264 commits that edited `rust/gate/CLAUDE.md` before the split touched no other file of the gate crate.
No test reads a crate's own CLAUDE.md (`checks`' tree-wide ones declare `.`), so `rustc`'s `changed::notes` leaves it out of both
but where compiled in or declared read (`docs/process/CHECKS_RERUN_ONLY_WHAT_CHANGED/measurements/2026-12-07/477-t117-claude-md-keys/record.md`).

**WHY LANE'S BINARY KEY DID NOT SAVE THE CLAUDE.md RERUN (2026-12-07, 477 T120):** the key's inputs, not the binary's bytes.
`kept.rs`'s `run_key` hashes every non-`.rs` input of the crate beside the binaries, and before T117 the crate's CLAUDE.md was one;
T117's run 3 built with `compiled` 0 (no unit rebuilt, the dep-info names no CLAUDE.md) and still ran its 59 s of tests. T117's
`changed::notes` filter in `inputs` covers both keys: the same edit now stands at the first key in 0.41 s. Of 3,488 test runs over
compiled-nothing builds since 2026-11-27 (32,844 s), the crates that declare no read hold 72 runs and 164 s (the workspace manifests'
ceiling, not taken); the rest are declared reads, `task`'s `specs/` (one live-tree test) 616 runs and 7,217 s at this tier
(`docs/process/CHECKS_RERUN_ONLY_WHAT_CHANGED/measurements/2026-12-07/477-t120-binary-key/record.md`).

**A WORKSPACE MANIFEST'S CHANGE PICKS THE CRATES IT REACHES (2026-12-22, 502 T34):** any change of `rust/Cargo.toml` or
`rust/Cargo.lock` was every crate's own input, so check-3583, one crate split off, tested all 76 crates in 110.8 min against the
usual 9 to 14 (`lane.jsonl`); check-3510 (another split) and check-3551 (one comment line in the manifest) tested all 75. `rustc`'s
`changed/shift.rs` reads both files at the delta's two ends and leaves out a crate whose lock entry, the outside packages it reaches
and their shared settings are the same at both. The pick replayed over the three snapshots in
clones, 2026-12-22, the map crates counted: 11 of 78 crates tested for check-3583 and 6 linted, 22 of 77 for check-3510, 22 of 77 for
check-3551. What would reopen it: a red at develop-to-main in a crate the run's `yet not for the ... crate(s) left out` line names, whose cause is the manifest or the lock.

**A CRATE'S ENTRY IN THE LOCK RUNS NO TEST OVER A STANDING BINARY (2026-12-26, S1113):** 74 of the 87 commits that changed
`rust/Cargo.toml` or `rust/Cargo.lock` from 2026-12-16 to 26 changed our own crates' entries alone, and each moved every crate's kept
keys. The two keys asked beside cargo's build, the binary's and the telling of a short build, now read the two files without those
entries (`rustc`'s `kept/outside.rs`). TURNED DOWN: a digest of the two files for each crate in a check's first key. It would save the
build that compiles nothing (0.4 to 0.6 s a crate at the median, event log, 2026-12-23 to 26), but develop-to-main's answer (461 T188)
would then rest on the same reading that already picks the crates at the promotion; with the first key whole, cargo is asked of every
crate. Tried on three crates with a crate added before each run: 3 test runs and 4 builds told wide on
the old keys, none on the new; the seconds, at a load of 30 to 80, CANNOT TELL. What would reopen it: a red under `FRESH=1` in a crate whose kept result stood over such a change, or those
empty builds coming to a minute of a landing.

**WHY PROMOTION'S COMPILING GREW (2026-12-26, S1934):** 534 minutes in the two days to 2026-12-17 and 1,600 in the two days to 2026-12-26, for 148 and
718 changes with Rust in them, so 3.6 and 2.2 minutes a change. ADOPTED, filed as S1943: a crate tested only because a file its tests read moved is
compiled no more where its test binary stands (2,188 of 4,640 crates tested, 27 to 31% of the compiling, at most 200 minutes a day). TURNED DOWN: more memory or more
cuts of the shared crates - promotion's compilers held 1.21 GiB at most in the time watched, and the cuts were measured before (`shared-crate-cuts.md`). What would change
that: minutes a change back over 3.6, or a kill for memory while promotion compiles. S1943 is built (2026-12-26). Looked at again on 2027-01-05, by `reads.py`'s before and after
(`specs/open/standalone-tasks/measurements/2026-12-26/standalone-s1934-tier-builds/results.md`).

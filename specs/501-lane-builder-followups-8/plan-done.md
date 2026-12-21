# 501-lane-builder-followups-8 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-21 -->
### T04 (the promotion's run times rose and cannot be placed: measured 2026-12-21 (a measure-reader over l7r-lane/lane.jsonl, 3649 runs) - the daily median minutes over full runs from about 1 (12-10 to 12-16) to 5.2 (12-20), the daily max from 35-50 to 69-73 - while each `run` line names only its red checks)

- **Approach**: every `make check-tier <target>` the correctness tier runs is timed by one helper, `snapshot::timed` in `rust/gate/crates/lane_tier/src/snapshot.rs`, which returns its exit and a `{"target", "code", "minutes"}` entry (minutes to the hundredth, the tier's own clock `Tier::now`). The snapshot's `run` line gains `checks` (every target it ran, in order, red or green) and `setup_minutes` (the minutes from the step's start to its first check: the tree brought, the chain read, a tier review owed); a bisection's prefix `run` line (`snapshot/red/bisect.rs`) gains the same `checks`; and a probe of `develop` alone (`snapshot/red.rs`) gains its `minutes`. The run line's whole `minutes`, to the tenth, stands as it was, so no reader of it moves. Tests: `snapshot/tests/timed.rs` - a clock each check moves on by its own seconds, the snapshot's line and each prefix's naming every check with its exit and minutes - and `tests/develop.rs` asserting the probe's `minutes`.

### T04 Approach (checklist part A)

1. **The goal, in the world.** Each correctness-tier run's line in lane.jsonl says which checks ran and how long each took, so the rise in the promotion's minutes can be placed on a check, the tree's preparation or the bisection.
2. **The constraints.** The task line; the `run` line's existing fields kept as they are (`red`, `reported`, `minutes`), which `segment.rs`, `review.rs`, `on_top.rs` and `hand_ins.rs` read.
3. **Where each comes from.** O: the task line's figures, measured 2026-12-21 (a measure-reader over lane.jsonl, 3649 runs); G: none beyond the task line.
4. **Do they describe the world here?** Read in `snapshot.rs` `run`: the loop over `t.checks` kept only the red targets; the line's `minutes` was the whole step's.
5. **The order.** None: one crate, one commit.
6. **The exits.** Green: `make builder-checks CRATE=rust/gate/crates/lane_tier` clean, the new tests passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests pin the lines' new fields; after landing, the next snapshot's `run` line in lane.jsonl carries `checks` and `setup_minutes`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect of the map: a gap in the tier's record, which the task line's measurement (the rise unplaced) shows; no reader of the map sees a difference.

**Found and left?** none.

**Performance work?** yes - it measures where the correctness tier's time goes (the GM 2026-11-20: a measurement counts); no engine-speed answers owed.

**Decided by a measurement?** no - it records the per-check figures a later measurement reads.

<!-- plan-archive: archived 2026-12-21 -->
### T02 (the status line set aside for the built-in format on 2026-12-21: 499 T81's `{fix}` at staging, the kept build without it)

- **Approach**: `segment/format.rs`'s `read` parses the file with a field this build does not name read as one with no value (`parse_as(.., unknown_ok = true)`), so its parts hide and the file's own words and order stand with no note; `parse` stays strict for `DEFAULT` and the tests, and `the_tracked_format_reads` now parses the tracked file strictly, so a misspelt field is red at the check, not silent on the line. A fault of form (an unclosed `{` or `[`, a part with no field, more than one format line) still falls back to `DEFAULT` with its note. Taken over the task line's other option (read the format from the build's own commit): the build knows no commit of its own at render time, and the file at `staging` is the GM's latest wording, which a field-by-field reading keeps. Pinned by `format::tests::a_field_newer_than_the_build_reads_as_one_with_no_value` and the segment test `the_line_takes_its_words_and_order_from_the_settings_file` (its `{nope}` case now hides, a `[` unclosed now the fallback's case). The fault was seen on the GM's line (the task line's quote, 2026-12-21), so no red run on the old code.

### T02 Approach (checklist part A)

1. **The goal, in the world.** The status line keeps `docs/settings/status-line.txt`'s format while the running l7r-gate build is older than the file; a field the build lacks shows nothing until the build has it.
2. **The constraints.** 499 T44's format rules (format.rs header); the tracked file still held to `NAMES`.
3. **Where each comes from.** G: the GM's line of 2026-12-21 quoted in the task line; O: `segment.rs` `line` reads the format at `l7r_lane::tiers::clone_of` (the coordinator's tree, at staging) and renders with the running build.
4. **Do they describe the world here?** Read in `segment.rs` line 170 and `format.rs` `read`: an unknown field was `Err`, which `read` turned into `DEFAULT` plus a note listing every field, measured 2026-12-21 (read of format.rs at d8898dbfcb).
5. **The order.** None; standalone.
6. **The exits.** Green: the tests above and `make builder-checks CRATE=rust/gate/crates/lane`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green: a format with `{newer}` renders `2 / 6 builders` with no note; an unclosed `[` still falls back, said.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The GM's status line shows the file's own wording, not the built-in one with a note naming every field, in the window between a field's landing at staging and the good build taking it.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-21 -->
### T06 (builders' checks rose in builder tree time, and the dependents' compile is their largest part)

- **Approach**: split `make builder-checks`' time into its parts, then cut the largest one that is pure repetition. The reader:
  every `Phase` line with `make` = `builder-checks` in a pool tree (`clone` under `/diagram/.worktrees/b*`) in
  `/diagram/.git/l7r-events/*.jsonl`, read by a one-off Python script (`/tmp/501-t06-*.py`, not kept), on 2026-12-21.
  - since 12-18, by step, measured 2026-12-21 (the Phase-line reader above): `build` 95.4 h (median 9.7 s, p90 105 s), `slot-wait` 71.0 h inside the builds and checks (median 8.5 s, p90 78 s), `check` (the dependents' compile) 36.6 h, `test` 28.2 h (median 4.2 s, p90 35 s), `tool-build` 9.3 h.
    No hook suite ran in a builder's tree (the task line's own finding), so the "checks and hooks" time here is builder-checks.
  - by day, measured 2026-12-21 (the Phase-line reader above): `test` alone rose, 4.7 h (12-18), 6.3, 8.2, then 9.0 h (12-21, part of a day), while `build` and `slot-wait` fell after 12-19 (497 T76's joined compiles).
    On 12-21, measured 2026-12-21 (the Phase-line reader above), test runs filtered to more than 100 names (a change to a widely built crate: `rust/guard/shared/base` reached 3,126 tests) took 297 of the day's 552 test minutes.
  - runs since 12-20, measured 2026-12-21 (the Phase-line reader above), one run from its `format` line to its last `Phase` line: 991 runs, median 134 s, p90 1,051 s.
    The 164 runs at or past 600 s hold 5,570 of the 7,435 wall minutes (75%), measured 2026-12-21 (the Phase-line reader above), and in them `slot-wait` took 1,174 min, the named crates' test builds 886, the dependents' test builds 867, the dependents' `check` 655, their tests 436, the named crates' tests 286.
    The long runs are compile, not tests: the dependents' check and test build together, 1,522 min (measured 2026-12-21 (the Phase-line reader above)), are the largest part.
  - repeats, measured 2026-12-21 (the Phase-line reader above): re-runs of a passed test set with the same filters and no compile between them took 76 of 1,161 test minutes (21 of them `make under-load`'s own repeats).
    The filtered runs already keep their result under their words (489 T61), so a cached pass would save little.
  - THE CUT, measured 2026-12-21 (the Phase-line reader above): of the 875 minutes of `check` lines since 12-20, 375 were on crates that the same run then test-built in `test --dependents` (1,771 crates).
    That build, `cargo test --no-run`, compiles the library, every binary and every test, which is everything `check --all-targets` reads (no crate under `rust/` has a bench or an example, and none sets `test = false`).
    So the check of those crates finds no red that the build after it would miss.
    `check --dependents` now leaves to `test --dependents` every dependent with a test that reaches the change, and every dependent where the change cannot be followed (the test step runs them all whole).
    It still checks the others (`dependents.rs`' `untested`, over `kept::reached`, the selection the test step makes), and says which it left.
    Modeled saving, measured 2026-12-21 (the Phase-line reader above): up to 375 of 875 check minutes, about 4 h a day of builder tree time at 12-20's load, an upper bound, because a family's joined check call is split evenly over its crates.
  - Pinned by `reach.rs`' `a_dependents_check_leaves_the_crates_their_tests_step_builds`: a reached `land` is left, the unreached gate binary is checked, an unfollowable change checks none, and no change checks both.
    `joined.rs`' check tests now change a function no test reaches, so their dependents are still checked.

### T06 Approach (checklist part A)

1. **The goal, in the world.** A builder's `make builder-checks` compiles each dependent crate once, not twice: by its test build
   where its tests reach the change, by `cargo check` where they do not.
2. **The constraints.** 477 T281 (every dependent compiled, so a caller's E0308 is caught before staging), 477 T326 (the
   dependents' reaching tests run), 497 T76 (a family's checks joined).
3. **Where each comes from.** O: the `Phase` lines measured above. G: the task line ("cut the largest - fewer re-runs, the
   delta's suites alone, or a cached pass").
4. **Do they describe the world here?** The test build's targets were read from `kept.rs`' `binary_args` (`test --no-run`).
   A search of every `Cargo.toml` under `rust/` found no `[[bench]]`, `[[example]]`, `test = false` or `harness = false`.
5. **The order.** `make builder-checks` asks `check --dependents` then `test --dependents`, both always, so every crate left by
   the check is built by the next step of the same run. `check --dependents` has no other caller (searched in the Makefile,
   `scripts/` and `rust/`).
6. **The exits.** Green: the rustc crate's tests and `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The pinning test. After landing, the `check` lines' minutes per builder-checks run fall (the same reader
   as above, over runs after the landing).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect: a speed change. A builder's checks catch the same reds, compiled once.

**Found and left?**
- not a defect: the wait for one of the two wide build slots shared across the machine, `slot-wait`, 71 h since 12-18 (measured 2026-12-21 (the Phase-line reader above)), is the largest part left. It is a wait, not a wrong outcome. Whether a third slot fits the containers' memory needs T12's per-builder memory figures, so T18 decides it from them.

**Performance work?** yes - it makes the builders' loop faster (the dependents' compile once, not twice).

**Decided by a measurement?** yes - adopted: the check leaves the crates the tests' step builds, on the 375-of-875-minute
figure above. The figures and how they were read stand in this section, and no results file is saved.


<!-- plan-archive: archived 2026-12-21 -->
### T13 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T13 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-21 -->
### T12 (the GM, 2026-12-21, RN-226: a per-builder memory cap "based on measurements", and no sample says what one builder takes)

- **Approach**: the sampler's line (`sampler.rs`'s `sample`) gains `tree_pss`, each held tree's PSS in bytes by its holder (`sampler/pss.rs`): every `/proc/<pid>` whose `cwd` link is the tree or under it (`Path::starts_with`, so `b10` is not `b1`'s), its `smaps_rollup` `Pss:` line summed; a light tree too, the free ones not, and no `/proc` walk where no tree is held. `make task-time-turns-and-tokens` (`usage_log/report/memory.rs`) reads every kept samples file (`sampler::files`, a week), skipping unparsed every line without `"tree_pss"`, and gives each task's row its peak and mean in GiB (`peak GiB`, `mean GiB`, a dash where no sample names its `<feature> <tasks>`, the holder's form, held as `Task::key`), and a section of p10, median, p90 and p99 (nearest rank) of those peaks and means over the window's tasks. Key-dispatched builders' `claude` processes stand in their trees (`b5` 101,165 kB, `b7` 86,428 kB, `b9` 103,501 kB PSS) beside their `l7r-rust` and `l7r-gate-checks` (12-20 MB), measured 2026-12-21 (a hand walk of each `/proc/<pid>/cwd` and `smaps_rollup` in this container), so the reading sees them; a builder that is a subagent of the coordinating session's process (this one) is in that process, in no tree, and only its builds and tests count.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| sampler `tree_pss` | n/a, new field | n/a | none | n/a |
| report columns and percentiles | n/a, new columns | n/a | none | n/a |


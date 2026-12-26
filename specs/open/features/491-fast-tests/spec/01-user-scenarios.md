# 491 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar.

### User Story 1 - The slowest modules decide from a description of the repository (Priority: P1)

The GM: "measuring and refactoring the slowest modules first seems like a good idea" (the focus), and "I strongly suspect that
our tests could be made mostly 10 to 100 times faster while still accomplishing the same thing" (the thresholds); "right now, the
low-hanging fruit or the biggest intervention is clearly still the unit tests, because so many of those tests are so expensive"
(the check-ins).

**Acceptance Scenarios**:

1. **Given** a Rust module (US1 scenario 5), **When** it is refactored, **Then** its decisions are made on a description of the
   repository's state - a struct of its branches, commits and files, and what each `make` it runs returned - and return what to
   do; the code that runs `git` and `make` reads the state into the description and carries out the decision (the session's
   design; which decisions and the description's fields are the plan's, module by module).
2. **Given** a refactored Rust module, **When** its unit tests run, **Then** each builds its description in memory and runs no `git`
   or `make` subprocess, and together they cover every branch of the module's decision code (the session's "full branch
   coverage"; the workspace's coverage run, `cargo llvm-cov`, holds a crate's lines at 100%, so how branches are shown is the
   plan's). "Microseconds" is the session's expectation, measured (US2), not a gate.
3. **Given** a refactored Rust module, **Then** a few real-git end-to-end tests are kept for the cases its `git`- and `make`-running
   side needs, each named in the plan with why no description can stand in for it, and marked apart from the unit tests (the
   plan's how; GUESS: `KEPT_E2E` = 5 at most a module). They run where the module's tests run today until the GM rules where
   they run (477 T647's question, held for him).
4. **Given** a git-world test the refactor removes, **Then** the plan names the unit test or kept end-to-end test that checks
   its decision, so the module still checks what it checked ("while still accomplishing the same thing", the thresholds), and the
   module's behavior is unchanged.
5. **Given** the search space - every Rust test binary's modules and every `tests/hooks/test-*.sh` suite, "module" below meaning
   either - **Then** each module is begun as the slowest not yet refactored by serial seconds in the census taken before it (US2
   scenario 5), a suite's serial wall beside a Rust module's serial seconds, one at a time, until the GM stops the work (US3; the
   session's reading of "the slowest modules first"). At the record's figures the order begins lane `runner::run` 473 s, land
   `hand_in` 268 s, `sync-with-main` 235 s, `review-gate` 183 s, land `file_staged` 130 s, `land-tooling` 103 s, lane `snapshot`
   92 s. Scenarios 1-3's design is a Rust module's; how a suite is refactored is the plan's, scenario 4 holding for it alike.

At the close, 2026-12-26: what of scenarios 1 to 5 is met, and which standalone task holds the rest, is under FR-001 to FR-005.

### User Story 2 - Each landing measured before and after (Priority: P1)

The GM: "that will be based on our measurements, presumably" (the focus).

**Acceptance Scenarios**:

1. **Given** a module about to be refactored, **When** its work begins, **Then** its serial seconds are the census's that picked
   it (scenario 5), and the correctness tier's test-side minutes (as scenario 3 groups them) over the `WINDOW_D` days before
   are read from the event log's `Phase` lines as the record reads them, summed over every tier run and over the runs holding
   the module's crate (or running its suite) apart (the tier runs only the crates a change touches; GUESS: `WINDOW_D` = 2).
2. **Given** that module's refactor landed, **When** `WINDOW_D` days of tier runs have followed it, **Then** the same two are
   measured again, and the before, the after and the difference are written in a record under `docs/records/measurements/`.
3. **Given** the first module not yet begun, **Then** a baseline is measured once: the tier's minutes split by every step its
   check-tier `Phase` lines carry in the `WINDOW_D` days before - the steps listed by `grep -h '"make":"check-tier"'
   /diagram/.git/l7r-events/*.jsonl | jq -r 'select(.t0 >= "<window start>") | .step' | sort | uniq -c` (observed 2026-12-16
   from 2026-12-14: `build`, `guard-cases`, `slot-small`, `slot-tell`, `slot-wait`, `suite`, `test`, `tool-build`), no fixed list
   - grouped test-side (`test`, `suite`, `guard-cases`; a run's `test` step is its longest `step=test` line, as the record takes
   it) and build-side (`build`, `tool-build`, `slot-wait` and the rest), in the same record directory.
4. **Given** a landing measured (scenario 2), **Then** its record also carries the tier's step split (scenario 3's) over the same
   `WINDOW_D` days, test-side beside build-side, so the GM sees whether the tests are still the tier's bottleneck (the session's
   reading of "the tier's bottleneck", the check-ins).
5. **Given** a module to pick - the first, and each later one - **Then** a census is taken first over the whole search space (US1
   scenario 5) by the record's method: each Rust test alone (`run-binaries.sh`, `tests-tsv.sh`: libtest's `--report-time`,
   `--test-threads=1`, the record's environment) summed by module, and each suite serially (`suite-cases.sh`), the host's load
   written beside it, in the same record directory.

At the close, 2026-12-26: scenarios 2 and 4 are not yet met. The after figures standing are interim, and S1932 takes the last
reading, not before 2026-12-28T10:44Z (FR-006).

### User Story 3 - The stop is the GM's, at his check-ins (Priority: P1)

The GM: "once we get the tests down to something that makes them less of a bottleneck, then that might be the point at which we
can stop, which might mean that we only need to do 20% of the refactor in order to get 80% of the benefit ... But we'll see, and
that will be based on our measurements, presumably" (the focus), and "I will be checking in periodically to see how things are
going, and we might stop before tests have stopped being the tier's bottleneck or the bottleneck of the process generally. Or we
might wait until that has happened before we stop working on tests ... because it's all about, like, trade-offs" (the
check-ins).

**Acceptance Scenarios**:

1. **Given** a landing's record (US2 scenarios 2 and 4), **Then** it is reported to the GM at his next check-in; no measured
   figure stops or continues the work on its own, and when he checks in is his.
2. **Given** the GM's word to stop the test work, **Then** no further module's refactor is begun, and his word is recorded in
   request.md; the record names any module in work and how far it has got, and whether it is finished is his to say at that
   check-in.
   - At the close: the word is given, 2026-12-26, "and yes 491 can close in the manner you describe" (`request.md`, "2026-12-26:
     compiling moves out, the test work stops, 491 closes"). No further module is begun, and no module is in work. The leftover test
     work and the last measurement stand in S1903, S1905, S1483, S1932, S1933 and S1723, as the question he answered said they
     would.
3. **Given** no such word, **Then** the work goes on module by module (US1 scenario 5).

### User Story 4 - Then compilation, a cheap win early, ranked ahead of other features' work (Priority: P2)

The GM: "because tests are currently the bottleneck, we should focus on tests. But then as time goes on, compilation will be a
larger percentage of the time that we spend, and then it makes more sense to focus on that. And I think that we want to get both
tests and compilation under control before we move forward on other stuff" (tests then compilation), and "updating Rust and
using a newer compiler might produce significant speed-ups and be really easy, because it might not require much in the way of
code changes, such that that would be worth doing sooner, even earlier in the stage when that is not the bottleneck yet" (the
check-ins).

**Acceptance Scenarios**:

1. **Given** the GM's word stopping the test work (US3 scenario 2), **Then** compilation is this feature's next work, by a later
   amendment drafted from 477 T655's measurement and measured landing by landing as US2's are; whether tests and compilation are
   "under control" is his judgment at his check-ins, informed by each landing's measured before and after (the session's
   settlement); this spec names none of compilation's levers.
   - At the close: compilation is not this feature's next work. The GM, 2026-12-26: "For 491 we can move compiling out of the
     feature into standalone tasks." No amendment is drafted here. S1934 measures the promotion's own build minutes and peak memory
     for his judgment whether compiling is under control; FR-008 names the other tasks.
2. **Given** a lever from the suggested list (489 `request.md`, "Rust build suggestions from another system") with a measured
   saving, measured by 477 T655 or by a measurement task filed for it, and a change that does "not require much in the way of
   code changes" (the check-ins; a newer Rust toolchain his example), **Then** it may land before the test work stops, whatever
   the current bottleneck, by an amendment naming it, its measured saving and why its change is small (T655 itself changes
   nothing); its landing is measured before and after as US2's are. No size bar is set: the amendment states why the change is
   small and its review rules it (the session's choice).
   - At the close: this leaves the feature with scenario 1. A lever is now a standalone task's, and none landed by an amendment here
     (FR-009).
3. **Given** this feature open, **Then**, until the GM says otherwise, its tasks rank after the scheduling policy's measurement
   class (477 T649, open at this writing: every `KIND=measurement` task and any box tagged `[measurement]`) and ahead of other
   features' work, which is not stopped outright (the session's settlement of "before we move forward on other stuff", tests then
   compilation, and "that should be our primary focus at the moment", the focus; how they rank is the plan's).
   - At the close: the rank ends with the feature (FR-008, SC-006).

### Edge Cases

- A module whose slow tests cost something other than git - a real sleep or timeout, a fixture build - comes next by measure
  (US1 scenario 5): its refactor is the plan's, the description design where its cost is a subprocess.
- A tier figure moves with the host's load (the record's contention: a test's parallel time over its serial time, p90 2.1x at
  load 12-29, 8.0x at load 50-100); each measurement carries its load, and a comparison across loads is said as such.
- A refactor that changes what a module does is not this feature's: a difference the kept end-to-end tests or the gate find is
  fixed in the refactor before it lands.

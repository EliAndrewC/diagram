# Principle VI, "Verify Before Reporting Done": the rows

Load this file when: you need the ruling on a rule of constitution Principle VI. How a rule was ruled, and the clauses holding none:
[the unit's head file](../a-verify-and-workflow.md).

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| VI-01 | 875, 1111 | code is not landed as done without a green gate | enforced | `PUSH_NEEDS_GREEN_GATE`: "A push carries only code a green gate has seen"; a builder's stop before its work is finished is held by `BUILDER_STOPS_READY_TO_LAND` |
| VI-02 | 875, 1111 | no agent or skill reports any other task complete without verifying the actual artifacts | wanted | Home: `CLAUDE.md`, "Verification and iteration". No owner found. T09, 2026-12-19: stands in `CLAUDE.md`, "Verification and iteration". |
| VI-03 | 878 | the gate for code is `make done` at the root, run whole | enforced | `GATE_RUNS_WHOLE_SUITE`: "A gate is run whole, never a subset of it before the gate"; the Makefile's `done` |
| VI-04 | 880 | nothing runs outside make | enforced | `EVERYTHING_RUNS_THROUGH_MAKE`: "Every engine run, check and tool is started through its `make` target" |
| VI-05 | 882 | 100% line coverage on everything, not a target and not opt-in (GM 2026-09-02) | enforced | `COVERAGE_FLOOR_FULL`: "The whole gate does not finish green below 100% line coverage"; the `rust cover` step of `scripts/gates/static-run.sh` |
| VI-06 | 883 | external boundaries are tested by saved fixtures, not mocks of the transport | wanted | Home: `docs/guidance/engine/rust-tooling.md`. No owner found. Principle X states it too (T02). T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Tests", the one home it shares with X-05d. |
| VI-07 | 885-898 | the gate rolls only the maps its coverage needs; a test that rolls more belongs in the tier above, `tests/soak/`; a behavior no coverage line needs a map for is a unit test of the placer | wanted | Home: `docs/guidance/engine/test-cost.md`, "The gate rolls only what 100% coverage strictly needs"; stands there. No check since the census went. The GM's words: see below. T09, 2026-12-19: stands in `docs/guidance/engine/test-cost.md`, "The gate rolls only what 100% coverage strictly needs", whose account of the roster as a gate is corrected. |
| VI-08 | 891-892, 898-905 | the roll census, its roster, and its failing a roll that reaches no line of its own | dropped | the constitution marks it RETIRED: the census and `tests/rolls.py` went with pytest (449 T213) and nothing replaces them. The aim is VI-07. `test-cost.md` still describes the roster as a gate; T09 corrects it with VI-07 |
| VI-29 | 902-904 | which maps the pool holds is the GM's decision | wanted | Home: `docs/guidance/engine/pool.md`, which lacks it. It stands inside the clause VI-08 drops, as the reason a shipped map's roll never failed the census, and outlives it. No owner found. Added by T07. T09, 2026-12-19: stands in `docs/guidance/engine/pool.md`, "TWO TREES". |
| VI-09 | 905-910 | at the port switch's `rust-only`, `make done` runs `make seeds`: the failing-seed list, and fresh seeds of each field form | enforced | the Makefile's `done`, whose phases are `static format seeds` at `rust-only`, and its `seeds`, which "refuses while any fails" |
| VI-10 | 911 | a map's change is reviewed, by the check its occasion owes and not by its author, before it ships | enforced | `REVIEW_OWED_ON_OCCASION`: "the shipping refuses the work while the review is owed"; `scripts/gates/review-gate.sh`, its second part |
| VI-11 | 918 | a caller spot-checks delegated work (reads a sample, runs a query) before relaying it | wanted | Home: `CLAUDE.md`, "Verification and iteration". No owner found: `COORDINATOR_ONLY_ORCHESTRATES` was opened and holds who may write, not what is verified. A builder's code is held by VI-01's checks; the rest by nothing. T09, 2026-12-19: stands in `CLAUDE.md`, "Verification and iteration". |
| VI-12 | 923 | a generator change is proven on ONE artifact before any sweep, and the sweep is never the loop iterated in (GM 2026-08-23) | wanted | Home: `docs/process/iteration-loop.md`, "Iterate on the motivating artifact"; stands there, and in `docs/guidance/engine/loop.md`. T09, 2026-12-19: stands in `docs/process/iteration-loop.md`, the row's bullet, its date and its last clause added. |
| VI-13a | 931 | the canonical hamlet is Inashiro | enforced | `TIERS` in `rust/gate/crates/pool/src/maps.rs`: the hamlets row's `reference: "inashiro"`, the map `make maps` draws first |
| VI-13b | 931 | a feature may name a better one, and says why | wanted | Home: `docs/guidance/engine/loop.md`. T09, 2026-12-19: stands in `docs/guidance/engine/loop.md`, "A generator feature". |
| VI-14 | 933 | every step of a generator feature is two tasks: working on the reference settlement, then, separately and with its own verification, across the pool (GM 2026-08-23) | wanted | Home: `docs/guidance/engine/loop.md`. Only the plan and tasks templates say it today. T09, 2026-12-19: stands in `docs/guidance/engine/loop.md`, "A generator feature". |
| VI-15 | 939-953 | `make maps` picks its scope and verbosity from how the last run went; `SCOPE=reference` or `all` says otherwise | enforced | `rust/gate/crates/pool/src/maps.rs`, which does it; its header gives the three cases |
| VI-16 | 955-962 | there is no second command for the same job: good tooling over remembering | wanted | Home: `docs/guidance/engine/loop.md`. Only the header of `maps.rs` carries it. The words it quotes: see below. T09, 2026-12-19: stands in `docs/guidance/engine/loop.md`, "A generator feature". |
| VI-17 | 969 | each settlement tier that gains a live generator gains a row and a named reference map | wanted | Home: `docs/guidance/engine/loop.md`. The header of `maps.rs` states it; nothing checks it. T09, 2026-12-19: stands in `docs/guidance/engine/loop.md`, "A generator feature". |
| VI-18 | 973 | skipping the reference step costs a written reason, kept with its date, target and commit (GM 2026-08-24) | enforced | the Makefile's `done`, where `REF_OK` writes to the bypass log; `GUARD_ESCAPE_STATES_REASON`: "a reason of at least two words and eight characters". At `rust-only` the step is skipped for every run, with no reason asked |
| VI-19 | 980 | every diagram feature reads, at its close, the bypasses logged during it and states whether each was justified: a reference map under surgery, a bisection of a red tree or a check that fires only elsewhere is, wanting to see everything is not (GM 2026-08-24) | wanted | Home: `GUARD_ESCAPE_STATES_REASON`, which owns the record. Nothing asks it: `FEATURE_CLOSES_WITH_REPORT` was opened and does not, and only `tasks-template.md` carries it. T09, 2026-12-19: stands in `GUARD_ESCAPE_STATES_REASON`'s decision, "The record is read". |
| VI-20a | 995 | the gate re-checks the whole pool, so narrow defaults are safe: the Mode A pool | enforced | `rust/mode_a/src/pool_sweep.rs`, one of that crate's tests, under the gate's `rust cover` |
| VI-20b | 995 | the same: the hamlet pool | dropped | not so today: at `rust-only` `make done` rolls no pool hamlet, and at `integrated` its reference step is the reference map. The later rule for what it rolls is VI-09's seeds. T08, 2026-12-19: stays dropped, on this ground. |
| VI-21 | 999 | the final sweep is mandatory whenever shared code changed | wanted | Home: `docs/process/iteration-loop.md`, "Iterate on the motivating artifact"; stands there ("it is MANDATORY then whenever shared code changed"). No check found. T09, 2026-12-19: stands in the home named, unchanged. |
| VI-22 | 1001 | a feature adding a knob owes one artifact for each VALUE of it, not one for each artifact in the pool | wanted | Home: `docs/guidance/engine/loop.md`. Only the plan template says it today. T09, 2026-12-19: stands in `docs/guidance/engine/loop.md`, "A generator feature". |
| VI-23 | 1004-1011 | a feature that touches a generator records the counted work of each stage it changes before the change and before it ships (GM 2026-08-23) | wanted | Home: `docs/process/performance-checklist.md`. Only the plan template's table asks it; `PERF_BOOKENDS_REQUIRED` is marked RETIRED. T09, 2026-12-19: stands in `docs/process/performance-checklist.md`, "The sensibility". |
| VI-24 | 1013-1018 | a stage's counted work is held to a budget derived on paper: a first budget and a raise need SOUND, a change the GM's words, and a push with engine code is held to it | enforced | the Makefile's `budget-set`, `budget-change` and `work-budget-review`, the last run by `scripts/sync-with-main.sh`, which refuses the push |
| VI-25a | 1023-1031, 1036 | time is the goal of performance work, calls are its measure, and no timing gates it | wanted | Home: `docs/process/performance-checklist.md`, "The sensibility"; stands there. The GM's words: see below. `TARGET_TIME_RATCHETED` does fail a make target's run past its ceiling, the GM's separate ruling of 2026-08-30. T09, 2026-12-19: stands in the home named, the GM's words added. |
| VI-25b | 1027 | each performance task answers `docs/process/performance-checklist.md` | wanted | Home: that file. `make task-add PERF=1` writes the questions into the section; that they are answered is checked nowhere I confirmed. T09, 2026-12-19: stands in the home named, which opens with it. |
| VI-25c | 1028-1031 | a timing is read as evidence: the two sides alternated, the best of several runs, the spread shown | wanted | Home: `docs/process/performance-checklist.md`, "Time is evidence, read with judgment"; stands there. Added by T07. T09, 2026-12-19: stands in the home named, unchanged. |
| VI-26 | 1018-1021, 1033-1093, 1104-1105 | the Python bookends: the snapshots and their bands, the seed set, the trend read before starting, `perf-log` | dropped | the constitution marks them RETIRED, gone with the Python engine (444 T39); `PERF_BOOKENDS_REQUIRED` and `PERF_CALL_COUNTS_GATED` record it. What stands is VI-23 to VI-25 |
| VI-27 | 1094-1102 | history is never rewritten: no squash, rebase, amend or force push (GM 2026-08-25) | enforced | `HISTORY_NEVER_REWRITTEN`: "No session rewrites git history or force-pushes"; `rust/guard/src/guards/repo_safety_hooks.rs`, with no escape |
| VI-28 | 1095 | every landing is a real merge commit with its parents | dropped | no longer how work lands: of the last 300 first-parent commits on `origin/main`, 217 have one parent and 83 two (measured 2026-12-18, `git log --first-parent --format=%P`). What it protected is VI-27. `docs/process/worktrees/part-3.md` and the message of `repo_safety_hooks.rs` repeat the sentence; T13 and T12 correct them if it stays dropped after T08. T08, 2026-12-19: stays dropped, on this ground. |

## The words these rows quote

**VI-07**, the GM 2026-09-08 (feature 216; constitution lines 885-890):

> the make done tests are trying to minimize the number of map rolls and are doing only what is strictly necessary in order to reach one hundred percent code coverage. the correct place for the kind of test in which we make more map rolls than are strictly necessary is in the AWS tests. or the CI tests if we want to speak of it generically. Currently, that is not a type of test that we actually run, but that is the correct place for that type of test if we ever decide to create it.

**VI-07**, the GM 2026-09-08 (feature 217; lines 897-898):

> if it is literally ever possible for us to achieve one hundred percent code coverage in our make done tests, Without adding a new map roll to the unit tests. then we should always do that

**VI-09**, the GM 2026-10-31 and 2026-11-07 (feature 444 amendment 5; lines 906-908):

> Yes, I agree with your proposals and refinements. Please write up that amendment and then implemente it.

> We should probably avoid fixed seeds because of overfitting

**VI-16**, quoted with no speaker or date of its own, in a clause dated GM 2026-08-23 (lines 961-962):

> Just remembering to do the right thing always is much worse than having good tooling.

**VI-25a**, the GM 2026-10-27 (feature 435; line 1023), 2026-10-26 (feature 427 T03; lines 1039-1041) and 2026-10-11 (feature 375
amendment 5; lines 1053-1056):

> timings are not a gate, but improving timings is the goal of any performance improvement ticket

> keep recording the timings, but completely stop using timings as a gate on anything ... the call counts themselves are the thing that we are gating on, because as you say, that is consistent

> we don't actually do the perf review as part of our normal process for landing on main. We flag it if it looks like it is getting slower with the usual caveats about maybe it's just under load ... it doesn't need to be a gate anymore

# The Development Workflow: the rows

Load this file when: you need the ruling on a rule of the constitution's Development Workflow section. How a rule was ruled, and the
clauses holding none: [the unit's head file](../a-verify-and-workflow.md).

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| DW-01 | 2330-2334 | significant features start with `/speckit-specify` and run Spec Kit's commands | dropped | the commands are deleted by this feature (spec FR-006); the route that replaces them is T15's to write. T08, 2026-12-19: stays dropped, on this ground. |
| DW-02 | 2334 | principles are enforced at the plan's Constitution Check | dropped | the constitution goes, and no code reads that section (a search of `rust/`, `scripts/` and `.claude/`, Spec Kit's skills left out). Each line of the plan template's check follows its own rule's ruling (spec US4 scenario 2). T08, 2026-12-19: stays dropped, on this ground. |
| DW-03 | 2337-2347 | a feature's number comes from `make claim`, under one lock, from the session's tree and never `/diagram` itself | enforced | `rust/gate/crates/author/src/claim.rs`: it reads every place a claim can exist under the lock, and refuses a run from the mirror |
| DW-04 | 2340-2341 | no number is taken any other way: not from a scan, a listing or a peer | wanted | Home: `docs/process/worktrees/part-3.md`, "Concurrent sessions"; stands there. No guard refusing a hand-made `specs/open/features/NNN-` was found. T09, 2026-12-19: stands in the home named, unchanged. |
| DW-05 | 2352-2355 | on a collision with a spec pushed from outside the container, the unpushed spec renumbers | wanted | Home: the same section, its item 3; stands there. `make claim RENUMBER=` carries it out. T09, 2026-12-19: stands in the home named, unchanged. |
| DW-06 | 2357-2361 | each owed map review runs before the map ships, one unit to an agent | enforced | `REVIEW_OWED_ON_OCCASION`; `REVIEW_ONE_UNIT_PER_DISPATCH`: "one naming more is refused before the agent starts". The `review_owed.py` the text names is deleted; `l7r-gate reviews owed` replaced it |
| DW-07 | 2359-2360 | a review's findings are acted on before the change ships | wanted | Home: `docs/process/reviews/part-1.md`, which has the session record how each finding was answered. Not enforced: `scripts/gates/review-gate.sh` ships a unit on "a PASS or NEEDS-WORK record", so a finding left open passes. T09, 2026-12-19: stands in `docs/process/reviews/part-1.md`, "Invoking a review agent". |
| DW-08 | 2365-2374 | a code change is complete only when `make done` is green over its parts, every failure reported at once | enforced | `PUSH_NEEDS_GREEN_GATE`; the Makefile's `done` (hook suites, static, format, seeds or the reference map) and `scripts/gates/static-run.sh` |
| DW-09 | 2376 | nothing in that list is run bare | enforced | `EVERYTHING_RUNS_THROUGH_MAKE`; `rust/guard/src/guards/make_only_hooks.rs` |
| DW-10 | 2377 | new code is written test first: a failing test, the code, a passing test, a refactor | wanted | Home: `l7r/diagram/CLAUDE.md`, which has it for a defect, as `scripts/container/builder/fix.md` has it for a fix; neither says it of new code. No check found. Principle X states it too (T02). T09, 2026-12-19: stands in `scripts/container/builder/common.md`, the one home it shares with X-04a. T14, 2026-12-20: restated since by 494 T94 (4af44a3e06, constitution 2.40.0): tests are written with the code and both run together, with no run of them before it; `scripts/container/builder/common.md`, "Code", says so. |
| DW-11 | 2380-2392 | iteration wall-clock is the cost: ask of each command whether the cheaper one answers, and batch changes so one verification covers many (GM 2026-08-25) | wanted | Home: `l7r/diagram/CLAUDE.md`, "The goal they serve"; stands there with part of the GM's words, the batching left out. The rest of his words: see below. T09, 2026-12-19: stands in `l7r/diagram/CLAUDE.md`, "The goal they serve", the rest of his words and the batching added. |
| DW-12 | 2393-2396 | a simple task that took long is put to one of three causes - harder than expected, longer tests than needed, more cycles than needed - and, where it is the tooling, the change is proposed | wanted | Home: the same paragraph, which lacks the three causes. T09, 2026-12-19: stands in `l7r/diagram/CLAUDE.md`, "The goal they serve". |
| DW-13 | 2396-2398 | a paid or long run the tooling was about to start is recorded even when a switch stopped it | dropped | the paid remote runs it was written for are gone (`PAID_CI_RUN_CONDITIONS`: "that remote path was deleted, not ported"), and no document or tool was found that asks for this. T08, 2026-12-19: stays dropped, on this ground. |
| DW-14 | 2400-2406 | while the scope switch is locked no per-task review runs; the review runs at acceptance and at unlock | dropped | the scope switch was retired by feature 185 (`docs/process/switches.md`); when a review is owed is now `REVIEW_OWED_ON_OCCASION`'s. T08, 2026-12-19: stays dropped, on this ground. |
| DW-15 | 2406-2408 | a review runs in the background and is never waited on | wanted | Home: `docs/process/reviews/part-1.md`, "Invoking a review agent: launch it EARLY, in the background, and never wait on it"; stands there. T09, 2026-12-19: stands in the home named, unchanged. |
| DW-16 | 2408 | every review pass is a row in the review ledger | enforced | `CHECK_PASS_OWES_LEDGER_ROW`: "the push refuses until each has its row" |
| DW-17 | 2409 | what a review missed becomes a rule in its agent, proven to fire on the unfixed artifact | wanted | Home: `docs/process/spec-kit-and-reviews.md`, "Subagent-check TDD"; stands there. T09, 2026-12-19: stands in the home named, which now says it of a defect a review missed. |
| DW-18 | 2418-2429 | a test with a quick form runs it in `make quick` and its full form at the gate | dropped | the constitution marks it RETIRED: `make quick` runs no test and no crate's test has two forms. `docs/process/efficiency-tooling/part-3.md` says "the rule stands for what replaces them"; T13 corrects that line if it stays dropped after T08 |
| DW-19a | 2430-2438 | a test that runs the tooling runs only when the tooling changed | enforced | `HOOK_SUITES_RUN_BY_CHANGE`: "a change that touches no guard's dependency runs none of their suites"; a crate's kept green result stands while its inputs do (`rust/gate/crates/rustc/src/rustc.rs`, 449 T93) |
| DW-19b | 2430-2435 | the `tooling` marker and its hash | dropped | went with pytest, as the text says. T08, 2026-12-19: stays dropped, on this ground. |
| DW-19c | 2439-2442 | tooling tests run the real thing, not mocks | wanted | Home: `docs/guidance/engine/test-cost.md`. The words it quotes: see below. T09, 2026-12-19: stands in `docs/guidance/engine/test-cost.md`, "A test earns its time". |
| DW-20 | 2443 | the bad-map corpus replays at the gate | dropped | marked RETIRED: `pool/regressions/` is gone |
| DW-21 | 2447 | a proof of tooling (a cache is faithful, a roster complete) runs at the gate alone | dropped | it divided `make quick` from the gate, and `make quick` runs no test today. T08, 2026-12-19: stays dropped, on this ground. |
| DW-22 | 2450 | a smaller form of a test still proves the property: size and repetition go, never the assertion | wanted | Home: `docs/guidance/engine/test-cost.md`. T09, 2026-12-19: stands in `docs/guidance/engine/test-cost.md`, "A test earns its time". |
| DW-23 | 2467-2475 | three test trees, and the directory decides when a test runs | dropped | gone with pytest, as the text says: a crate's tests live in the crate. T08, 2026-12-19: stays dropped, on this ground. |
| DW-24 | 2470-2475 | no roster and no deselect list of tests | wanted | Home: `docs/guidance/engine/rust-tooling.md`. The crates are found by walking `rust/` (`find_manifests` in `rust/gate/crates/rustc/src/rustc.rs`), so none is listed; no check refusing a list was found. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Tests", since `rust-tooling.md` has no room. |
| DW-25 | 2476-2483 | a sweep of seeds is no gate test: one roll of each engine path at merge, the sweep under `FULL=1` and on AWS | dropped | superseded by the GM's later approval (VI-09): `make done` rolls 200 fresh seeds of each field form at `rust-only`. The Mode A sweep runs in the gate too (VI-20a). T08, 2026-12-19: stays dropped, on this ground. |
| DW-26a | 2484, 2492-2494 | a shipped map nothing changed is served, not rolled again | enforced | `rust/gate/crates/pool/src/cache.rs`, which `make map` runs through, printing `CACHED` or `REGENERATED` with why; `docs/guidance/engine/cache.md` |
| DW-26b | 2484-2492 | the same for a test's roll, and `GATE_NO_CACHE=1` | dropped | marked RETIRED: the test-roll cache went with pytest |
| DW-27 | 2496-2507, 2512 | a test that takes long must earn its time: ask what takes it, and whether a cheaper form gives nearly all its value (GM 2026-08-26) | wanted | Home: `docs/guidance/engine/test-cost.md`. `TARGET_TIME_RATCHETED` holds a target's time, not one test's. The GM's words: see below. T09, 2026-12-19: stands in `docs/guidance/engine/test-cost.md`, "A test earns its time". |
| DW-28 | 2507-2512 | a kept sweep runs a subset by default and its full form under `EXHAUSTIVE=1`, the docstring dating its last green | dropped | the mechanism went with pytest, as the text says, and no crate's test has a subset form. T08, 2026-12-19: stays dropped, on this ground. |
| DW-29 | 2513-2519 | if maps with problems come to cost more than iteration time, the tests widen again, as a documented setting | wanted | Home: `docs/guidance/engine/test-cost.md`. The GM's words: see below. T09, 2026-12-19: stands in `docs/guidance/engine/test-cost.md`, "A test earns its time". |
| DW-30 | 2526 | re-read the whole diff before the first test run; fix everything a red run lists before the next | wanted | Home: `l7r/diagram/CLAUDE.md`, "Cycle discipline"; stands there. T09, 2026-12-19: stands in the home named, unchanged. |
| DW-31 | 2528 | use the scaffold where one exists, not a convention written by hand | wanted | Home: the same paragraph, which lacks it. T09, 2026-12-19: stands in `l7r/diagram/CLAUDE.md`, "Cycle discipline". |
| DW-32a | 2529 | no unmeasured figure in a plan section or a spec | enforced | `PLAN_LINTED_BEFORE_REVIEW`: "a figure with no label" is a finding; `SPEC_LINTED_BEFORE_REVIEW`: "an unkeyed figure" is. Both hold that a figure is labeled or keyed, not that the measurement was made |
| DW-32b | 2529 | no unmeasured figure in any other record, and the measuring tool used where one exists | wanted | Home: `l7r/diagram/CLAUDE.md`, "Cycle discipline", which lacks the tool. T09, 2026-12-19: stands in `l7r/diagram/CLAUDE.md`, "Cycle discipline". |
| DW-33a | 2531 | a full gate is not run again with nothing changed since the last | enforced | `EXPENSIVE_RUN_NOT_REPEATED`: "A second full gate with no engine edit and no commit between is refused once" |
| DW-33b | 2531 | one verification at the end of a batch, never one a rule | wanted | Home: `docs/guidance/engine/loop.md`. T09, 2026-12-19: stands in `docs/guidance/engine/loop.md`, "A generator feature". |
| DW-34 | 2532 | a task that adds a check, a rule or a record carries these steps in its own text | dropped | only `tasks-template.md` does it, which nothing of ours reads (plan D2). The steps themselves stay (DW-30 to DW-33). T08, 2026-12-19: stays dropped, on this ground. |
| DW-35 | 2536-2540 | the calling agent verifies delegated work before reporting success | wanted | Home: VI-11's; the same rule. T09, 2026-12-19: stands in VI-11's home. |
| DW-36 | 2542-2547 | memory entries follow the harness's rules and agree with the constitution | dropped | the harness's own prompt governs memory, and the constitution it must agree with goes; no document of ours was found that needs it. T08, 2026-12-19: stays dropped, on this ground. |
| DW-37 | 2403-2408 | a review starts once the map is handed back, or beside a long gate, never beside `make quick`; what it finds becomes a follow-up task | wanted | Home: `docs/process/reviews/part-1.md`, "A review runs in the BACKGROUND, after the map is handed back"; stands there. `REVIEW_ON_GREEN_GATE` refuses a review check's dispatch with no green gate behind what it reads; nothing found holds the rest. Added by T07. T09, 2026-12-19: stands in the home named, unchanged. |
| DW-38 | 2537 | subagents are used for parallel generation and for work that needs a large context | dropped | replaced by what is done now: `COORDINATOR_ONLY_ORCHESTRATES`, under which "agents and builders do the work", whatever its size. Added by T07. T08, 2026-12-19: stays dropped, on this ground. |
| DW-39 | 2374 | `make done FULL=1` also audits the bypass log | enforced | the Makefile's `done`, which at `FULL` runs `bypass-audit` and stops where it fails. Added by T07 |

## The words these rows quote

**DW-11**, the GM 2026-08-25 (feature 133; constitution lines 2382-2391):

> iterations are expensive in terms of wall clock time. And if me asking for a simple change results in half an hour of work being done when it should have only taken five minutes, then that limits the number of changes that I can make in a single day.

> This is a core motivation behind everything that we have done in the tooling, and gating that exists for this repository. Every future session should keep this in mind as a project goal. both for the commands that we choose to run and for the way in which we look for opportunities to improve our tooling and for how we interact with that tooling.

**DW-18**, the GM 2026-08-26 (feature 133 T22; lines 2413-2418):

> if you look at what we are testing right now, this is not such a large project that I would expect the tests to be taking as long as they are. So I think that that means that we are doing what amounts to integration tests or end to end tests at the quick unit test level, which is the wrong place for them to be even though the tests that we have implemented are valid and good.

**DW-19c**, quoted with no speaker or date of its own, in the same clause (lines 2440-2442):

> paying the price of that type of test in order to ensure correctness is probably worthwhile, but only if we're running it in situations where it is actually called for.

**DW-23 and DW-25**, the GM 2026-08-27 (feature 135; lines 2456-2465):

> I suspect that we are doing things similar to what we were doing on those original quick tests, things like recomputing things that could be cached, thus wasting millions of operations on every test run, and running tests against many random seeds on the same map when, in fact, that is something either more suited to a EXAUSTIVE=1 Test run or better yet best farmed out to the AWS tests.

> if we have one directory for our quick tests, one directory for our done tests, and one directory for our lengthy AWS tests ... the directory into which we added is the thing that inherently determines When and under what circumstance that test is run

**DW-27**, the GM 2026-08-26 (feature 133 T19; lines 2497-2502):

> our project has gone through a phase in which for a long time, we had problems with the maps being wrong. And so we really ratcheted up our standards for what it took to make a map pass. But now that we have locked in on a way to generate maps in a scripted way which is generally correct ... having tests that take a long time to run is the bigger problem, and that is impairing our ability to move forward.

**DW-29**, the same clause (lines 2514-2517), the first on seed-dependent passes slipping through:

> not based on any real evidence in this case

> we might reach a point ... where we find that maps with problems being generated is a larger issue than the iteration time

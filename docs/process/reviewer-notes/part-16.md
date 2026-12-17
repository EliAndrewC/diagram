# Process reviewer notes, part 16 (the GM's notes of 2026-12-16, RN-192 to RN-203)

A bottleneck no task owns (the GM, 2026-12-16):

<!-- item: RN-192 -->
The GM's words: `specs/477-lane-builder-followups/request.md`, "2026-12-16: promotion's time, and a reviewer that watches for an emerging bottleneck", from "Incidentally, we should probably add this".

Context: the session told the GM a fix takes 20-40 minutes from its hand-in on staging to develop (the correctness tier's promotion), against the design's fast builders, a somewhat slower promotion and the slow checks kept for validation; nobody had watched that figure grow. The same day the tier stood red about two hours (the hook fixtures, 485 T165), main went unmoved four hours, and the memory gate held builders while 6.6 GB read free. The reviewer looks periodically at each stage's own time - a builder's task, promotion's hand-in-to-develop latency and its parts (queue wait, build-slot wait, each check's minutes, red and bisection re-runs), validation's batch - against its earlier weeks, and flags a stage that has slowed or a queue that grows with no task watching it.

Test time that grows unseen (the GM, 2026-12-16):

<!-- item: RN-193 -->
The GM's words: `specs/477-lane-builder-followups/request.md`, "2026-12-16: a check on slow tests, and the reviewer watching test time", from "I think we have some kind of checks".

Context: the reviews crate's 345 tests went from about 9 s to about 487 s a correctness-tier run on 2026-12-12 (check-2921: 8.12 of a 12.0-minute snapshot; the next slowest test crate 11 s) and no check said so: none exists for a test's or a crate's run time beyond cargo's own "running for over 60 seconds" line, which fired for none of them (so no one test passed 60 s). The reviewer looks periodically at each crate's and each hook suite's test time per run against its earlier weeks, names the tests behind a jump, and asks whether a mechanical check (a per-test or per-crate time budget the tier enforces, as the file-scale bar does for size) should hold it; 477 T622 finds this one's cause.

Unit tests, end-to-end tests, and where each runs (the GM, 2026-12-16):

<!-- item: RN-194 -->
The GM's words: `specs/477-lane-builder-followups/request.md`, "2026-12-16: unit tests apart from end-to-end tests; hook tests chosen by what changed", from "it probably makes sense to distinguish".

Context: the project's tests mix fast unit tests with end-to-end tests that run real git, subprocesses and waits, all run alike at promotion (the crates a change touches and those built on them; hook suites by what changed), with no tier of slow tests kept for validation. The reviewer watches the balance: tests that could be unit tests behind a trait fake (full branch coverage, one end-to-end test kept), whether so much is faked that a test proves nothing, which end-to-end tests the hooks need at promotion because the tools run from develop, and how selectively a change's hook suites are chosen (477 T624 measures each first).

Fast tests by default, enforced when written (the GM, 2026-12-16):

<!-- item: RN-195 -->
The GM's words: `specs/477-lane-builder-followups/request.md`, "2026-12-16: fast tests by default, enforced when a test is written", from "not only to review in a post-talk way".

Context: RN-193 and RN-194 have the reviewer watch test time and the unit/end-to-end balance after the fact; the GM wants the smart thing done by default where a test is written: a builder's checklist step for each new or changed test (unit or end-to-end; if end-to-end, why no trait fake will do; its measured time) and a mechanical check in the builder's own first-tier checks (a test over the unit budget refused at hand-in unless marked end-to-end with its reason, the guards' escape pattern), the budget set from 477 T624's measured spread. The reviewer watches whether the checklist and the check hold - escapes taken, tests near the budget, end-to-end counts growing.

The hooks' own time, watched (the GM, 2026-12-16):

<!-- item: RN-196 -->
The GM's words: `specs/477-lane-builder-followups/request.md`, "2026-12-16: the Stop hooks slow again", from "every time I go for, like, a week without paying attention to it".

Context: the coordinator's Stop hook went from 0.13 s median (2026-11-17) to 10.2 s (2026-12-16, p90 52 s, maxima at its 60 s timeout), the project's l7r-hook Stop 14.1 s median of it, with no per-check timing; the host ran at load ~41 on 22 cores. It has regressed before each time it went unwatched. The reviewer watches each hook event's time per turn against its earlier weeks, names the checks behind a rise (477 T627 adds the per-check timing and a budget the guard's tests enforce), and the host load the hooks run under.

Findings (477 T627, 2026-12-16, its report /diagram/.git/l7r-reports/477-T627.md): wakeup-hooks on the 915 MB coordinator transcript at load ~51 went from 51.3 s to 19.7 s at its first Stop (one whole read) and 0.04-0.08 s after; the user-level wakeup-guard.py took 3.3-7.4 s against its 10 s timeout and now stands aside in diagram before Python starts (0.045 s; 0.17 s in other projects); issue_watch.py unchanged at 0.10-0.13 s; the Stop path's remaining sleep (pool_idle_hooks/starting.rs, a 50 ms poll up to 10 s) is timed as pool-idle-hooks/watchdog-wait and is the main suspect for the rest (477 T648). The 4.6 s median T648 cites was taken with only the user-level part live.

The builder count, raised by measurement (the GM, 2026-12-16):

<!-- item: RN-197 -->
The GM's words: `specs/477-lane-builder-followups/request.md`, "2026-12-16: the builder count raised step by step once compiles are bounded", from "you as the orchestrator might be raising the builder cap one at a time".

Context: 477 T621 measured memory as about 3.8 GiB + 0.24 GiB a concurrent rustc + 0.1 GiB a held tree; T628 bounds compiles in rustc and T631 bounds the builder count by non-compile memory alone. Weekly usage is the GM's soft cap's to manage, never a reason to hold builders; his review time is a bottleneck any design has. Until the reviewer takes it over, the coordinating session raises the builder count one step at a time after T628/T631 land, each step watched for load, memguard kills, hand-in retries (477 T623) and tasks landed an hour; the reviewer then owns the count and its trend.

Should each hook still exist? (the GM, 2026-12-16):

<!-- item: RN-198 -->
The GM's words: `specs/477-lane-builder-followups/request.md`, "2026-12-16: the per-turn scheduler demand (SCHED_OK) - should it exist?", from "is this a type of hook that should exist?".

Context: the pool-idle Stop guard still makes the coordinating session brief the scheduling policy's pick or write `SCHED_OK` at turn ends, from before the lane's runner dispatched the run list itself (run-dispatch=runner) and before the watchdog's stall wakes (477 T617) and the hourly check; on 2026-12-16 it fired on dozens of the session's turns, each an extra turn that re-read the whole context, and nearly every answer was SCHED_OK or a brief the runner had already made. Apart from a hook's time (RN-196), the reviewer asks of each hook: what failure it was built for, whether that failure is still possible or now caught elsewhere more cheaply (a timer, the runner, a later check), what its firings led to (an action taken against a restatement), and whether to retire, narrow or keep it - each hook's firings and outcomes read from the guard log.

How large a feature may grow (the GM, 2026-12-16):

<!-- item: RN-199 -->
The GM's words: `specs/489-lane-builder-followups-2/request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks", from "hand this general question off to the process reviewer".

Context: 477 reached 600+ tasks (99 open) and 485 179; measured 2026-12-16, what agents are handed stayed flat (plan-review bundles 24-37 KB, builder first turns 2-4 KB) except request.md, copied whole into every plan-review and arbiter bundle (9 KB to 39 KB, about 4K tokens a review); the megabyte files (477 plan-review.json 1.6 MB, archive/ 2.6 MB) were read once a dispatch or less, by no per-turn hook. The GM closed both as a precaution - history that sits in a feature's directory is a rake an agent can step on however the tools avoid it - and set a 100-task cap until the reviewer looks. The reviewer rules on the number, on whether anything an agent reads still grows with a feature's age, and on whether a closed feature's directory is ever read by live work.

Rules that deadlock together (the GM, 2026-12-16):

<!-- item: RN-200 -->
The GM's words: `specs/477-lane-builder-followups/request.md`, "2026-12-16: why the session intervenes so much", from "why are you having to intervene so much?".

Context: on 2026-12-16 promotion froze over an hour on a chain of rules each sound alone: feature 477's hand-ins held until its open arbiter tooling fix was built (feature 379); that fix's task (477 T625) refused a tree by the builder count, stepped down to 2 by instant memory readings; the trees held by 477 builders whose hand-ins the same rule refused; repairs ranked first and unheld by make pool-hold, so repair r576 was re-briefed three times, each refused for the same open fix. The session broke it by hand. The reviewer looks for combinations of rules (holds, ranks, counts, gates) that can wait on each other in a cycle, by reading each rule's preconditions against the others' effects, and by the session's hand interventions (tree releases, hand briefs past a policy) as the symptom to trace; 477 T643 fixes this one.

Test-time thresholds: microseconds for a unit test (the GM, 2026-12-16):

<!-- item: RN-201 -->
The GM's words: `specs/489-lane-builder-followups-2/request.md`, "2026-12-16: how fast a test should be", from "even 10 milliseconds should count as a slow test".

Context: 477 T624 measured 9,507 Rust tests at 2,790 s serial; the 6,538 under 100 ms averaged about 19 ms each (125 s), the 2,969 at 100 ms or more took 96% of the time, mostly "git worlds" (a bare origin, clones and worktrees built and driven through real git and make subprocesses). Pure-logic Rust tests take microseconds. The GM suspects most tests could be 10-100x faster and proposed: a unit test's norm under 1 ms; 10 ms already slow; any new test over 1 ms gets a one-time review when written (does it deserve its time). The reviewer weighs the thresholds (1 ms / 10 ms / 100 ms) against T624's spread, the decide-from-a-description refactor (decisions read a struct of the repository's state, unit-tested in microseconds, a few real-git end-to-end tests kept at validation or, for the hooks, at promotion), its order by slowest module first (lane runner::run 1,048 s), and the write-time check (RN-195) set to the chosen bar.

The build's shape, watched though not yet worked (the GM, 2026-12-16):

<!-- item: RN-202 -->
The GM's words: `specs/489-lane-builder-followups-2/request.md`, "2026-12-16: the lower-priority build suggestions kept for the reviewer; tests then compilation before other work", from "graph shape does seem important".

Context: an external system's Rust build suggestions (489 request.md, "Rust build suggestions from another system", the GM's words that they are suggestions, not his directives) were sorted against the project: lld, debug = 0 and incremental tool builds already stand; there are no top-level tests/*.rs; 477 T655 measures the --timings baselines, the workspace's own opt-level and a newer toolchain. Kept for the reviewer, not yet tasks: the crate graph's shape (deep linear chains that serialize compiling, monolith crates, map code apart from the process tooling for the coming extraction - 477 T651's inventory), dyn Trait at coarse crate boundaries against monomorphization cascades, and written build guidelines once measured. The GM's order: tests first (the bottleneck now), then compilation as it becomes the larger share, both under control before other work.

Mechanical methods before reading (the GM, 2026-12-16):

<!-- item: RN-203 -->
The GM's words: `specs/489-lane-builder-followups-2/request.md`, "2026-12-16: mechanical methods before reading, by default", from "there would be a token-efficient way and a token-inefficient way".

Context: 477 T624 timed 9,507 tests from the test harness's own JSON output and read source only for the 30 slowest; the GM wants that the default, since tasks have at times read hundreds of thousands of lines a script would have answered. A task kind's checklist (feature 485's per-kind procedures) asks first whether a mechanical method answers the question - a tool's own output, a script, a grep or a count - and reads code only for what remains; the reviewer watches tasks whose transcripts read far more than the question needed.

Big savings for little effort first; every procedure change in its decision (the GM, 2026-12-16):

<!-- item: RN-204 -->
The GM's words: `specs/489-lane-builder-followups-2/request.md`, "2026-12-16: big savings for little effort first, on principle", from "big savings for little effort is inherently a high-priority task".

Context: the scheduling policy ranks perf work by its benefit alone, not by benefit per effort; the GM's rule is that a measured big saving for small effort goes first on principle, whatever the current bottleneck (a newer toolchain, a profile setting). Also his standing rule: any procedure change lands with its process decision updated or a new one created - today's (the measurement class 477 T649, the detection tag T626, the SCHED_OK retirement T633, the 100-task cap and move of 489) touch BUILDER_SCHEDULING_POLICY and POOL_TREES_KEPT_BUSY or want a new decision. The reviewer ranks levers by measured saving per effort and checks each procedure change for its decision's update.

The build and pipeline knobs, the reviewer's to tune (the GM, 2026-12-16):

<!-- item: RN-205 -->
The GM's words: `specs/491-fast-tests/request.md`, "2026-12-16: optimization by what is built, and the knobs the reviewer tunes", from "these are the kinds of numbers and settings and toggles".

Context: the settings that decide the pipeline's speed and memory, each with the measurement that judges it - opt-level by artifact (test builds, built and run once at every stage, against the tool profile run thousands of times; 477 T655), the build slots and each cargo call's -j (477 T628), the critical slot's -j `L7R_BUILD_JOBS_CRITICAL` that the promotion's builds and the develop tool refresh take (477 T689; the Rust builds' retired by 477 T700), the machine's compiler tokens that replace every slot's -j - N, `L7R_BUILD_TOKENS` (8), and k, `L7R_BUILD_TOKENS_RESERVED` (2), held back for the tier's and the lane gate's builds (477 T700, `rust/gate/crates/rustc/src/rustc/slot/pool.rs`), the builder count (T631), the memory gate's line (retired by T631), the 100-task feature cap (489), the per-test budget and thresholds (RN-195, RN-201) and the Stop's one-second budget (477 T648). Memory is the binding limit today (the cap reached and builds killed by memguard repeatedly on 2026-12-16); the reviewer measures each knob's effect over time and experiments with its setting.

A design that missed the GM's stated goal for a day, layered on rather than re-derived (the GM, 2026-12-17):

<!-- item: RN-206 -->
The GM's words: `specs/491-fast-tests/request.md`, "2026-12-16/17: the total of simultaneous compilers, and why the build work misfired", from "a real way of managing the number of simultaneous Rust compiler invocations".

Context, as it happened (corrected 2026-12-17 after checking the record): the GM's words were recorded and read. 477's request (request/02-..., "compiles limited by count") holds his 14:3xZ quote, "why wouldn't we just say that there can't be more than a certain number of compilers running at a time"; T621's plan review quoted it and ruled the slots x -j design "within" ("sized at about 9 rustc machine-wide ... the cap itself is not dropped. T628 carries it whole"); T628's own plan review was accepted by the arbiter at round 3's tripwire. Read literally, the design did cap the total (~9 rustc); what it got wrong was design quality - a fixed per-build -j 3 leaves a lone build (the tier's promotion) at 3 compilers on 22 cores, where a shared token pool (cargo's GNU make jobserver, fifo form; 477 T700) gives it all N. T628's report measured cold builds ~2.3x slower and accepted it; warm tier builds then ran 3-5x slower (1-2 units 17 s -> 71 s; 10-40 units 50 s -> 237 s) and code-changing promotions 13-52 min. The session layered fixes (T676, T689, T685) and twice told the GM "we cap at 3" / "decoupled". THE GM'S FRAMING (blameless): lost-in-translation errors are inevitable; the question is why the existing reviews did not catch it, and whether the answer is a small tweak or that a review (the plan review) does not earn its cost - judge it from data, and do not over-index on one incident or make the reviews costlier. What the record shows: no review was positioned to catch it - plan review and spec-fidelity judge fidelity to the GM's words, which the design met, and none asks whether the mechanism is a good or standard one or whether the GM-facing metric (promotion minutes, builder throughput) improved. Cheap candidates, not costlier reviews: (1) a mechanical before/after of the GM-facing goal metric on every perf/resource landing, with a regression bar that reopens the design (T628's 2.3x and the 3-5x warm slowdown would have flagged the same night); (2) one line in the measurement brief: "how does the language, build tool or OS already solve this?" before levers are proposed; (3) the plan review's worth measured, not assumed (477 T701).

THE STANDARD IS THE SPIRIT, NOT THE LETTER (the GM, 2026-12-17 ~05:29Z, same section, from "did we do the thing that was asked for"): an implementation that can be read as meeting his words but is in practice a different thing (his example: asked to compile at a different stage, it is rewritten in C++ and compiled there) does NOT have fidelity. T621's plan review ruled the slots x -j design "within" because it capped the total by the letter; by the GM's standard it should not have passed - he asked for the shared cap that lets builds use the machine, and got a fixed share per build. So the reviews' question itself is in scope: spec-fidelity and the plan review ask whether a block narrows or stays within the GM's words, a test the letter can pass. The reviewer should measure whether an adversarial 'did we do the thing he asked, or a different thing that technically fits?' check would have flagged it - run it on his 14:3xZ and 15:37Z words against T628's task line and T621's plan block (a cheap replay), and on a sample of past CLEAR verdicts - and weigh it against making the reviews costlier (RN-206's framing above; 477 T701 measures what the reviews catch for their cost).

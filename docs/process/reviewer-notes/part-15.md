# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 15 of 15

Part 15 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)

<!-- item: RN-098 -->
The GM's words: `specs/479-process-idents/request.md`, "Amendment 1: enforcement and self-assessment (2026-12-07)", from "So the other thing that I expect to come".

The session's answer, 2026-12-07: not a checklist per decision, but a declared ENFORCEMENT per decision, required by the checker - which of a tool (guard or gate: the mechanically detectable), a checklist step (a judgment at a known moment the doer can make), and an adversarial reviewer's criterion (a judgment the author cannot make of their own work) carry it, several allowed, or `none: <why>`; every pitfall a ledger item routed to the strongest form that can catch it, a tool first; a checklist step that a tool now enforces pruned. Few shared reviewer agents with a structural brief, each decision's own criteria fed in its bundle (impl-drift's pattern: one agent, the cited research bundled), a new agent only where the verdicts, reading or tools differ.

Checklists for self-assessment, and the reviewer working through one (the GM, 2026-12-07):

<!-- item: RN-099 -->
The GM's words: `specs/479-process-idents/request.md`, "Amendment 2: how a self-assessment is run (2026-12-07)", from "Okay. And then... I think that when it comes".

Rubber stamping, over-harshness, and measuring apart from judging (the GM, 2026-12-07):

<!-- item: RN-100 -->
The GM's words: `specs/479-process-idents/request.md`, "Amendment 2: how a self-assessment is run (2026-12-07)", from "Rubber stamping is indeed a real concern, even with".

Which branch the guards and hooks run (the GM, 2026-12-07), a candidate ident `HOOK_AND_GUARD_BRANCH`:

<!-- item: RN-101 -->
The GM's words: `docs/gm-rulings/part-12.md`, "RN-101: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Also, do we think guards and hooks should use".

Context: scripts/hooks/l7r-hook runs the /diagram mirror's copy first (main's, feature 449 R6), so every session - the coordinator's and every builder's - runs main's guards; tonight main stood still from 23:43Z to about 02:20Z while the guard fixes T33, T37, T38 waited in the lane. Develop has passed the correctness tier (tests) but not the full gate (coverage, lint, review).

A process design written into a task line unweighed (the GM, 2026-12-12):

<!-- item: RN-186 -->
The GM's words: `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`, "The GM on a process design made without review (2026-12-12)", from "So that decision you made that I just found a flaw in".

Context: the session filed 477 T355's fix as "the coordinator's filings wait while a spec-cycle runs" - a design stated in the task line itself, with no options weighed and nothing reviewing it before a builder would build it. The GM saw the better one at once (filings taken by ref onto staging as a builder's hand-in is, the coordinator's tree never moved). Nothing in the process routes a design choice about the process through review before it is built: the plan review judges a plan against the task line and the GM's words, and a task line the session wrote counts as the ask.

A spec-cycle round's time (the GM, 2026-12-12):

<!-- item: RN-187 -->
The GM's words: `specs/483-process-ident-format/request.md`, "The GM on the spec-cycle's round time (2026-12-12)", from "why does each round take 10-12 minutes?".

Context, measured from the cycle's own files (/diagram/.git/l7r-spec-cycle/483-t29-*, their write times, 2026-12-12): the amendment for 483 T29-T31 ran four rounds in about 45 minutes; each round is two fresh agents - spec-amend about 5-6 minutes (07:06:36 to 07:12:36, 07:16:28 to 07:22:39), spec-fidelity about 4-5 (07:01:36 to 07:06:36, 07:12:36 to 07:16:28, 07:22:39 to 07:26:17). Each fresh agent reads the whole request.md (15 KB plus its request/ parts), spec.md (20 KB plus parts) and plan.md (27 KB, past the 20,000-byte bar again) from scratch, and a later fidelity round re-reviewed the whole delta rather than only the last round's change. The amendment also widened mid-run to the GM's newer words (483 T32, T33), which it reads from request.md as part of its ask.

What catches a coordinator that stops when it should not (the GM, 2026-12-12):

<!-- item: RN-188 -->
The GM's words: `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`, "The GM on what catches a stopped coordinator (2026-12-12)", from "Okay, well, that is another tooling bug.".

Context: two stalls in two days. 2026-12-11, about 12:50Z to 04:40Z (about 16 hours): the session ended its turn with work owed, no builder running, no make lane-wait in the background and the lane's runner idle; nothing woke it until the GM wrote (filed 477 T385: the Stop refused while work is owed and no wake source runs). 2026-12-12, about 14:30Z: the session owed "brief 483 T38/T39 once their lines reach develop" while develop already held them; the GM saw no queue and no builders (filed 477 T397). The GM's layers: (1) the lane and promotion tooling waking the session on events (make lane-wait); (2) Stop hooks refusing an end of turn that should not end; (3) a mechanical watchdog that every few minutes checks the Stop hooks' conditions and wakes the session if nothing is happening; (4) a conditional waiter - a command the session runs when it says it will act after a task reaches a stage, which wakes it at that stage and at once if the stage is already reached.

One procedure for every kind of task (the GM, 2026-12-12):

<!-- item: RN-189 -->
The GM's words: `specs/483-process-ident-format/request.md`, "The GM on one procedure for every kind of task (2026-12-12)", from "Okay. So, of that process, how much of it do we think is necessary".

Context, measured (2026-12-12, the 483 T33 trial, 50.5 min: transcripts and the event log): writing the decision's files 3.7 min (7%); reading sources 15.0 (30%); make quick, process-refs, builder-checks 8.6 (17%); idle after a reply had come 7.2 (14%); three plan reviews with decide, claims-triage and hand-in 6.6 (13%); the quiz 6.0 (12%); the session's gaps 4.0 (8%); process-format 2.6 (5%). Every task, of every kind, runs the same opening (a plan section, make decide, a spec-fidelity plan review) and the same close (claims-triage, the lane's gate); a process-decision conversion's real check is process-format and the decision quiz, a research entry's its quote-check and source-reader. The GM's proposal: each category of task defines its own opening check (the plan review by default), its working checklist with its pitfalls, and its own close-out (implementation, tooling, documentation, research, each its own).

The md-size bar keeps stalling the lane (the GM, 2026-12-12):

<!-- item: RN-190 -->
The GM's words: `specs/485-task-procedures-by-kind/request.md`, "The GM on nesting procedures under categories (2026-12-12)", from "Also, I keep seeing you describe this snag about file sizes".

Context, from the session's log (2026-12-10 to -12): the 20,000-byte md-size bar stalled or ejected work at least seven times - lane-382 (rust/gate/crates/lane/CLAUDE.md, T151 ejected), r438 (477 tasks.md), lane-403/404/406 (483 plan.md, a deadlock the round arbiter broke), 483 T25 (the quiz's own files), lane-424 (477 request.md), lane-430 (483 request.md) - each found at the lane, late, after the work was done, each costing a repair or a hand split and a lane round (about 20-60 min). Most are files that only grow by appending (request.md, plan.md, tasks.md, a CLAUDE.md of rows) whose roll-over is a known tool step; the bar refuses them instead of rolling them over where they are written.

The coordinator's routine wakes (the GM, 2026-12-12):

<!-- item: RN-191 -->
The GM's words: `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`, "The GM on the coordinator's routine wakes (2026-12-12)", from "So, it seems like you as the orchestrator get a message".

Context: every builder the coordinator dispatches notifies it on finishing (the harness wakes the session for each background agent), and every lane line the coordinator's make lane-wait reads wakes it too; each wake re-reads the whole session context (feature 383 research R20: a median 405k tokens a wake). Most wakes this day only freed a tree for the next run-list pick or reported a hand-in with nothing owed, and the session answered each with a status recap. The lane's runner already dispatches its own fix-up builders without the coordinator (runner-owned repairs); run-list tasks are still dispatched by the coordinator by hand.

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

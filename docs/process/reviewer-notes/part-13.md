# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 13 of 15

Part 13 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)

<!-- item: RN-082 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-082: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Okay, yeah. And I mean, one thing you should".

So the queued-wait metric is weighed, not maximized: a fix that frees the coordinator by sending its work to many more agents
fails where those agents cost many more tokens or do worse work for lacking the coordinator's context; a fix that costs agent
wall-clock time and a token increase below what he would notice, for a coordinator considerably more available to him, passes.
The reviewer prices each candidate on all three - his wait, tokens, and the quality lost to missing context - and weighs them
as he does, never one alone.

For the process reviewer, 2026-12-05 - how often does main conflicting with develop block the handout, and what does it cost? (the GM)

<!-- item: RN-083 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-083: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "How often does this happen and how much does".

What he asked it of: the session's note that "the same main-vs-develop conflict in segment.rs is blocking every new builder tree" until promotion takes main into develop. The mechanism, as the session read it: a validation batch's fix-up commit lands on main; later hand-ins already on develop edited the same file; at start-base develop every new tree merges origin/main onto develop, so the handout refuses until promotion (often through an integrate repair) takes main in. Two episodes on 2026-12-05 (stamp.rs ~20:00Z, segment.rs ~21:00Z). The reviewer owes: their frequency and cost over a longer window; whether the cause is structural (fix-ups landing on main beside a develop that moved on) and what would remove it (a fix-up landed onto develop too, the handout starting from develop alone when main does not merge, or the like).

For the process reviewer, 2026-12-05 - builders that hold a slot for hours, and measurements sized past their worth (the GM, dictated):

<!-- item: RN-084 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-084: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Well, it's the first case that we've noticed. We".

The case: 468 T213 (measure one compile for lint and coverage), dispatched ~19:52Z, still compiling ~21:35Z - whole-workspace coverage builds three times each, cold and warm, as its task line (the session's own wording) asked, on a machine shared with the lane and three builders. Its builds were its own, not a wait on anything else; the session told it to finish with one warm run each. The reviewer owes, by his words: how often builders have held a slot for hours before (not only this one noticed); an escalation when a builder runs past a time, or its task looks likely to - the session then judging whether the cost is called for; extra scrutiny of compile-heavy measurement tasks at filing and plan review ("whether the juice was worth the squeeze"), built into the tooling and into the reviewer's own checks, without a rule that deprioritizes them; and the second cost he named - a compile-heavy builder holding build slots slows every other builder. Until then: on the shakedown's watch list, not filed.

For the process reviewer, 2026-12-05 - a hook made to close a gap that then costs turns (the GM, dictated, again):

<!-- item: RN-085 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-085: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "And it makes me nervous that we are once".

The case: 470 T133 (landed ~21:30Z) made the pool-idle Stop guard compute the pick itself instead of trusting the coordinator's POOL_IDLE_OK, after tasks filed by builders sat unbriefed for hours. It did not read the builder count or the memory line, so with the pool full it refused the coordinator's Stop for each remaining pick in turn (468 T205, T224, T221 ...), every refusal a whole extra turn, each answered only by a brief the pool then refused or a SCHED_OK for that one pick; and T133 also made each Stop with a free tree cost 3.8 to 14.5 s (470 T135). Fixed by 470 T140 (count and memory read as builder-tree reads them) and T135 (its speed). The pattern, which the reviewer owes a rule for: a guard born of one failure is checked only against that failure; nobody measures the turns, seconds and tokens it adds on the ordinary path before it lands. A guard's cost on the ordinary path - extra turns per hour, added Stop latency, tokens - wants measuring in its own landing, and a guard that refuses wants a test of the case where the refusal cannot be acted on.

His addition, the same evening, on that pattern:

<!-- item: RN-086 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`, "RN-086: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Okay, that sounds good. And one thing that we".

So the reviewer owes a CHECKLIST for every new or changed guard, its boxes required at filing or plan review (the way 385's approach checklist is for engine work): at least the guard's cost on the ordinary path (extra turns per hour, Stop or tool latency, tokens), measured in its own landing; the case where its refusal cannot be acted on (a full pool, a memory line, a held lane) tested; what its escape is and that one escape clears what it refuses; and what it refuses repeatedly in one session. The aim is his: not that the check is done well every time, but that it is never forgotten.

For the process reviewer, 2026-12-05 - fix-up builders re-running coverage before every gap is attempted (the GM, dictated):

<!-- item: RN-087 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`, "RN-087: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "I agree that the fix would be mostly a".

Done now: the fix-up brief (scripts/container/builder/fixup.md, "COVERAGE GAPS: ALL OF THEM, THEN ONE RUN"). Measured that evening (468 T220): 27 fix-ups spent 47% of their time in their own `make crate-checks`, 90 of 350 minutes in coverage builds and runs; how many runs each made is being counted. The reviewer owes: whether the brief alone stops the repeat runs (count runs per fix-up after it); if not, the GM's guard - a coverage run refused at once, before any build, while a file the last run named uncovered is unchanged since that run, with the message naming those files - weighed for its cost and benefit; it may be built before the reviewer exists if the count shows the issue goes on.

For the process reviewer, 2026-12-05 - the builder count's step-down: its times and thresholds (the GM)

<!-- item: RN-088 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`, "RN-088: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Okay. Well, for what it's worth, none of the".

The case: at 22:04:36Z the sampler (rust/gate/crates/measure_time/src/measure/sampler/adjust.rs, 461 T231) had stepped the builder count from 5 to 2: "another container (dc6e13224c48) busy: io full avg60 7.0% (over 3), 0.11 cores (over 2)" - a container the GM says was not active, its CPU near zero. The step comes back one at a time after HOST_UP_S (1200 s) with no down reason, so a reading that keeps tripping holds the count down. The session cleared the stepped count at his word (/diagram/.git/l7r-builders-auto.json removed; the count back to 5). The reviewer owes: the step-down's reasons and thresholds (OTHER_IO_FULL60_PCT 3.0, OTHER_CPU_CORES 2.0, HOST_UP_S 1200, the memory and slot lines) measured against throughput, as 470 T118 did for the host's own io line, which it found predicted no slower builder and made report-only; whether an idle container's io wait should count at all; and how fast the count should come back.


For the process reviewer, 2026-12-06 - the early fix-up builder: start it at once, or wait for the head start (the GM)

<!-- item: RN-089 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-06.md`, "RN-089: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Your decision in that case is reasonable, but please".

The case: 468 T243 (the sweep keeps land-head's build) left a wait it did not build: a red batch's early owed line, and with it the fix-up builder, waits on the beside head start's lint (rust/gate/crates/lane_batch/src/run/fixup.rs early, fixup/head.rs beside) - lane-220's r264 linted 62 s after its tool came. Filed as 468 T250. Its builder (report /diagram/.git/l7r-reports/468-T250.md) stopped before building: no single-pass design both starts the builder at once and keeps the head start taken whole at the early line, which spares a builder when the head start alone turns the batch green.

The coordinator's ruling (2026-12-06, ~03:40Z): withdraw T250, the wait stays. Its arithmetic: starting at once saves about 62 s in up to 34 of the last 40 early repairs (about 34 min); giving up the whole head start costs a builder in up to 6 of the 40 (6 x the 11-minute median builder, about 66 min). The 6 is the report's upper bound, not a count.

What the review should weigh, and what this ruling did not: whether the 6 is nearer 0 (then starting at once wins); a builder's cost beyond its minutes (memory against the shared cap, a slot the sampler may have stepped down, its context and tokens); whether a started builder could be stopped when the head start turns green (a cancel, not a choice made up front); the 62 s as a wait on the critical path to main against builder minutes off it; and whether the head start's lint could run before the tool build ends.

For the process reviewer, 2026-12-06 - a batch with a fix-up still takes 40+ minutes to validate (the GM)

<!-- item: RN-090 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-06.md`, "RN-090: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Okay, that's fine. And I'm not gonna worry too".

The case: batch lane-223 (4 changes) began at 03:01Z 2026-12-06 and was still on its re-run past 03:45Z: gate run 1 red; fix-up r270's builder 03:16-03:34Z; its fix-up check green at 03:39Z; then the partial re-run. Most of the time was the fix-up builder (~18 min). The speedups already landed or handed in by then (468 T203 partial re-run, T222, T229 pre-warm, T243 land-head build kept, T253 review-red keeps, T256 wide lint off) target the re-run and the tool builds, not the fix-up builder's own minutes; 468 T235 measured the coverage pre-warm warming nothing (468 T254 building). Questions: where a fix-up builder's 11-18 minutes go; whether the re-run's speedups show yet (468 T252 measures them); whether more of a red batch's fixes can be done without a builder at all.

For the process reviewer, 2026-12-06 - a hook that blocks constantly is a failed hook: the pool-idle Stop (the GM)

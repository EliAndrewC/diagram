# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 2 of 15

Part 2 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His fourth message (2026-11-27): THE FUNDAMENTAL FRAMING - no single metric is the target

He says of it: "What I am saying here needs to be the fundamental framing for this feature." It answers the session's proposal,
after his second message, of "one stated number that every proposal is judged against".

<!-- item: RN-005 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-1.md`, "RN-005: His fourth message (2026-11-27): THE FUNDAMENTAL FRAMING - no single metric is the target", from "So you had mentioned that your thinking was that".

## His fifth message (2026-11-27, the morning after): TOKEN COST is as important as throughput

He asks that it be added to these notes. It extends the fourth message's holistic assessment: token cost is one of the measures
that assessment must weigh, with a breakdown by task, and the tooling it needs belongs to the process reviewer feature.

<!-- item: RN-006 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-1.md`, "RN-006: His fifth message (2026-11-27, the morning after): TOKEN COST is as important as throughput", from "Sure - something I didn't emphasize in my discussion".

What the session knows today of where token cost is and is not recorded (2026-11-27; a starting point for the feature, not a
design): `make review-cost` and `docs/records/review-ledger/` record each review pass's tokens in and out (cached and not); a builder's
own report carries `subagent_tokens` at its end, but nothing books it to a task; 451's request (item 4) notes an agent's token cost
is "Not logged today"; `make task-time` books minutes by category, never tokens. 451 T499 (in flight) measures one slice: how
many bytes of the plan builders read into context.

## His sixth message (2026-11-27, the afternoon after): the MACHINE's resources as metrics - CPU, memory, disk space, disk writes and the file-system journal

<!-- item: RN-007 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-1.md`, "RN-007: His sixth message (2026-11-27, the afternoon after): the MACHINE's resources as metrics - CPU, memory, disk space, disk writes and the file-system journal", from "Okay, that sounds good. And then I guess we".

What the session knows today of where these are and are not recorded (2026-11-27; a starting point, not a design): the clone's
memory and load sampler (451 T274, `make sampler-start` / `make sampler-report`) writes a JSON line every `L7R_SAMPLE_S` seconds to
`l7r-events/samples/mem-samples.jsonl` in the git common directory - the cgroup's memory and the load average, nothing per process
and no disk; `make disk-audit` reports disk SPACE by area against its budgets when run, keeping no history (it found the build
cache at 246.8 GB against 100 GB that day, filed as 451 T515); nothing records disk WRITES, I/O wait or the journal's contention
(jbd2), though the journal was the contended resource on earlier days; CPU is seen only as the load average.

## His seventh message (2026-11-27, the afternoon after): every measurement says HOW MUCH WAS GOING ON - compare like with like

<!-- item: RN-008 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-1.md`, "RN-008: His seventh message (2026-11-27, the afternoon after): every measurement says HOW MUCH WAS GOING ON - compare like with like", from "Okay, that sounds great. And yeah, good catch on".

What the session knows today of where concurrency is and is not recorded (2026-11-27; a starting point, not a design): the pool's
log (`builder-pool.log` in the git common directory) records every handout and release, so the trees held at any second can be
rebuilt; `make task-time` prints a "Working at once" line (how many actors worked together) for the window, not per task or per
figure; the memory sampler's report (451 T274) has a row for each count of pool trees held; the machine's load average is sampled
but not joined to any task's figures; no figure in `make task-time`, `make review-cost` or `make where-time` carries the
concurrency it was measured under, so two windows can be compared without it.

## His eighth message (2026-11-27, the afternoon after): METRICS THAT DO NOT MEASURE WHAT THEY SEEM TO - and checklists, proportionate, that are themselves measured

<!-- item: RN-009 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-1.md`, "RN-009: His eighth message (2026-11-27, the afternoon after): METRICS THAT DO NOT MEASURE WHAT THEY SEEM TO - and checklists, proportionate, that are themselves measured", from "Okay, that all makes sense. And I guess thinking".

What the session knows today that bears on it (2026-11-27; a starting point, not a design): the earlier messages here do not yet
say the reviewer is checklist based - this is the first that does. The case that prompted it is 451 T522: `make task-time`'s
"compiles" counted only the checks' build steps, not clippy's lint passes or the pool's prewarm builds, and T417's counts did not
match the runs in its own tree. Pieces that already measure a repeated procedure's steps for cost against yield: the audit register
(`docs/process/audits/`, 41 entries, `make audits` - each optimization or procedure with its measurement, its falsifier, a threshold, a
cadence and a last audit, 451 T259), `make tool-yield` (how often each tool runs, how often it changed something, its misfires;
feature 406) and `make fix-yield` (did each tooling fix save what it was meant to, its measure before and after; feature 385). The
GM's "an optimization that does not move the metric it was meant to, or moves another" is close to what `make fix-yield` asks of a
tooling fix, read the other way: a metric that does not move is evidence about the metric as well as the fix.

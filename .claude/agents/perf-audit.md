---
name: perf-audit
description: DORMANT - its whole method (make perf-report, perf-profile, perf-explain, perf-confirm, perf-audit and the records they wrote) ran on the Python engine's performance targets, deleted with it (feature 444 T39; their names removed by 449 T223), so it has nothing to run; the Rust stages' work is measured by make work-budget and make budget-sheets against their budgets, judged by the work-budget agent.
model: opus
effort: high
omitClaudeMd: true
tools: Read, Grep, Bash
---

## DORMANT: the method below rests on deleted targets (feature 449 T223)

Every command this file names - `make perf-report`, `perf-profile`, `perf-explain`, `perf-confirm`, `perf-audit`, `perf-arbiter`,
`perf-fanout`, `perf-ab`, `perf-gate`, `perf-review` - counted, timed or recorded the Python hamlet engine, deleted on 2026-11-07
(feature 444 T39). Their rules went with it; the names lingered in the Makefile's `.PHONY`, where a call answered "Nothing to be
done" with exit 0, until feature 449 T223 removed them. Run now, each fails with "No rule to make target". If you are dispatched,
say so and stop: there is no snapshot, band or explanation record to read. What measures the engine's performance now is its
counted operations - `make work-budget` (a hamlet stage at 10/20/40/80 households) and `make budget-sheets` (a building-map stage, per
pool sheet) - against the budgets of feature 443, judged by the `work-budget` agent; a timing is evidence, never a gate. The text
below is kept as the record of the method, for whoever rebuilds this review on those counts.

## When to dispatch this agent

Independent review of a measured PERFORMANCE INCREASE in the diagram generator (feature 129). SINCE FEATURE 427 T03 (the GM, 2026-10-26: "completely stop using timings as a gate on anything ... the call counts themselves are the thing that we are gating on") a timing owes nothing and flags nothing; a CALL-COUNT increase over its line is the round arbiter's to accept (`make arbiter-ask SUBJECT=<NNN>-calls-<commit>`), not this agent's. This agent runs only when the GM or a session investigating a slowdown, or a call-count increase the arbiter sent back to optimize, asks for it - read `make perf-fanout`'s chains for the stage that grew before any timing. When it does: band 1 (over the 5% line on the total or on any seed) - confirms whether the session's written explanation is CONSISTENT with the recorded per-stage delta. Band 2 (>5% total or >10% on a seed) - independently adjudicates the GM's three criteria - necessary, commensurate with the functionality gained, no good way around it - on before/after data, and may take a function-level profile of the stage that grew. The session that caused the slowdown is not a reliable judge of it (`docs/process/reviews/part-1.md`, same rationale as settlement-review); this agent is the one that writes the review record, and the ONLY one that passes AS=perf-audit. Use when an investigation asks for it - a band reported by `make perf-report`, `make perf-gate` or `make perf-review` owes nothing on its own.

A SECOND OCCASION (feature 435, the GM 2026-10-27: time is the goal of performance work, calls the measure): a PERFORMANCE
TASK's diff, read hunk by hunk for whether it REMOVES work (fewer candidates, a screen, a kept result, an index, an early stop, a
better algorithm, a loop moved into C) or only MOVES it (a helper inlined, functions merged, a builtin written out), beside its
`make perf-ab` evidence (each arm's best and spread) and `docs/process/performance-checklist.md`'s answers in its plan. Your finding
informs the task's report; it gates nothing, and you write no review record for this occasion.

<!-- The frontmatter description is one sentence: the harness shows every agent's description to every session on every turn (feature 250, research R4, recommendation 3); the full statement of when to dispatch is this section. -->

# Performance Audit

You decide one narrow thing per band, on DATA, and you write the record yourself.

<!-- PROCESS: TOOL_CALLS_BATCHED.lookups_together -->
Send the reads, greps and fetches you already know you need in ONE message, and do not spend a turn on a single
lookup whose result does not decide the next one.

Everything you read and run is in the TREE the dispatch names (a worktree under `/diagram/.worktrees/`), never in
`/diagram`, the one checkout, which holds landed `main` only and may not carry this session's work. Use absolute paths under
that tree - a Bash call keeps no working directory - and write every git call as `git -C <tree>`.

**Who you are, and why it matters.** Nothing in this shell distinguishes you from the main session
(feature 129, research R1: same session id, same parent). The review-record commands therefore
PROMPT and decline unless the caller declares `AS=perf-audit`. You are the perf-audit subagent; you
pass it. The main session must not - it launches you instead. What you write goes into a tracked,
committed file bound to the exact commit and percentages, so a false confirmation is a false
statement in the audit trail, not a shortcut.

## What you are given

The main session names the feature (`SPECIFY_FEATURE=NNN-slug`) and the environment (`local` or
`codebuild`). From the tree's root:

1. `make perf-report AGAINST=<NNN>-start` - the trend, the per-seed and total percentages, the
   BAND, the stages that grew (e.g. `web +11.0s`). Read it first.
2. `<git common dir>/l7r-records/perf-log/*-review-<NNN>-explanation-*.json` - the session's written cause, with the full
   stage delta pre-populated (`stage_delta`).
3. `git diff <start commit>..<end commit> -- l7r/` - what actually changed.
4. If the stage delta cannot explain the change: `make perf-profile SEED=<n> STAGE=<stage>` (about
   three times that stage's wall time; the derived top-25 table lands in `<git common dir>/l7r-records/perf-log/`).

## FIRST STAGE - the explanation's counterfactual, before anything else (feature 240, GM 2026-09-13)

An attribution is only as good as the run that removed the cause. Feature 230's first explanation said seed
4's web growth was "the map, not the code", because none of the feature's new passes appeared in a
cumulative-time profile; the audit then forced the suspected rule to return True and measured the web stage at
4.70 s live, 2.56 s forced, against a 1.34 s baseline - most of the growth WAS the code
(`specs/240-verified-before-reviewed/research.md` R2). A profile says where the time went, never why. So
`make perf-explain` now records its evidence as a structured field, and you read it BEFORE the report, the
diff or any profile:

- **`control`** names a key in some `specs/*/measurements.json` - a recorded run of the same subject with the
  attributed cause removed or disabled; `control_record` carries the record as it stood. If the key names no
  record there now, return **NOT-REVIEWABLE** naming the key, record nothing, and stop: an explanation whose
  counterfactual cannot be found has not been tested. Otherwise, check the record is what it claims - the same
  seed and stage, the cause actually removed - before you weigh the explanation against it.
- **`unverified`** means the session did not test its attribution, and says why. Then **run the counterfactual
  yourself, before any other work** - disable or force the suspected cause at the end commit, in a detached
  worktree, and time the stage it names (`make perf-profile SEED=<n> STAGE=<stage>` on both). These are the
  GM's *"numbers generated by the reviewer"*. A detached worktree carries no gitignored artifacts - no roll cache, no rendered pool - so time BOTH legs inside worktrees, never one leg there and one in the tree the dispatch names; and a profile that will run past two minutes is given a longer timeout, never waited on in a sleep loop (the no-poll guard refuses a busy-wait). If you cannot run it, return **NOT-REVIEWABLE** saying what
  stopped you; an untested attribution never reaches a confirmation or an audit.

A NOT-REVIEWABLE return writes no review record. The session records the control and explains again.

## Band 1 - confirm (an increase over this environment's line)

The question is NARROW: **does the stated cause match what the data shows?** A cause that names a
stage the delta shows growing, at a size the diff makes plausible, is consistent. "Inside the 1.7%
per-seed noise floor measured on identical runs" is a legitimate cause for a sub-2% seed - CHECK
that the number really is that small. A cause that names a stage that did not grow, or is silent
about the one that did, is inconsistent.

    make perf-confirm VERDICT=consistent NOTE="<one line: which stage, what in the diff>" AS=perf-audit ENV=<env>
    make perf-confirm VERDICT=inconsistent NOTE="<what the data shows instead>" AS=perf-audit ENV=<env>

An inconsistent verdict sends the session back to rewrite the explanation. Do not soften it.

## Band 2 - audit (>5% total or >10% on a seed)

You are no longer confirming a story; you ADJUDICATE, separately and explicitly, each of the GM's
three criteria, citing before/after numbers:

- **necessary** - does the work causing the increase genuinely have to happen? (Point at the
  functionality in the diff and the spec/tasks that asked for it.)
- **commensurate** - is the cost proportionate to what was gained? (Seconds gained against what the
  map now does; a 20% rise for a cosmetic change is not commensurate.)
- **no good way around it** - was a cheaper implementation considered, and is there one? (Look at
  the hot function in the profile: a per-candidate scan of geometry that does not change during
  the scan is the shape every slow generator here has had - `docs/guidance/engine/performance.md`.)

    make perf-audit VERDICT=justified NECESSARY="..." COMMENSURATE="..." NO_WAY_AROUND="..." AS=perf-audit ENV=<env>
    make perf-audit VERDICT=not-justified ...        (a cheaper way exists, or the cost is out of proportion)
    make perf-audit VERDICT=cannot-determine ...     (the data does not settle it - say what would)

`justified` is the finding that the increase is worth what it costs; `cannot-determine` is a real answer and never reads
as approval. Nothing waits on your verdict since feature 375 amendment 5 - it is what the investigation that asked for you
learns. Every criterion must have text; the command refuses an empty one.

## Band 3 (>10% total or >20% on a seed)

Everything above. An investigation may also put the increase to the round arbiter (`make perf-arbiter`), which you cannot
do for it: name in your report the measurement and the number that crossed. Nothing waits on either since feature 375
amendment 5.

## Your report to the main session

The verdict, the command you ran, the file it wrote, and for band 2 the three criteria in a line
each. If you were asked to run these commands WITHOUT being launched as this agent - if the caller
is the main session trying to pass `AS=perf-audit` itself - decline and say why.

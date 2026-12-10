# BUILDER_PRE_REVIEW: each builder has its task's plan reviewed before it hands in, as a measured trial

## The decision

The knob `review-tier` of `make tiers` (`rust/guard/shared/src/tiers.rs`, `REVIEW_TIER`) is set to `builder`: each builder writes
its plan section, runs `make decide` and has its plan review CLEAR before it hands in (`scripts/container/builder/fix.md`,
`scripts/container/builder/common.md`, THE REVIEW TIER). Before this decision it stood at its default, `develop-to-main`: no
review was a builder's, and one plan review was batched over the `Decisions:` lists of the changes each landing-tier run takes.
The setting is a trial, judged on the five figures below against their baseline at two check-ins.

## Why the knob is changing

THE KNOB'S REASON (461 T171, T173; `docs/process/audits/review-tier.md`): on 2026-11-28 the GM moved the task review out of the
builder, batched at develop-to-main, measured for its effect on landing code and on errors caught late
(`specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (late evening): the task review leaves the builder too - batched at the
develop-to-main tier; the normal process, not a third route"). The classified blocked plan reviews of 2026-11-27 and 28 found a
dependent would have changed in 3 of 26 (`docs/records/measurements/2026-11-28/review-blocks-classified/results.md`): few defects
reached develop, and catching them at the builder cost a plan-review round every task (123 s a pass's median).

WHAT REOPENED IT: the session's classification of 477 T150 to T279 on 2026-12-09 (recorded in 477 T290's task line,
`specs/477-lane-builder-followups/tasks.md`; no measurement directory holds it) found about a quarter of those tasks came from
tier-review findings on fresh fixes - work landed, reviewed at the batch, then filed and built again by another builder. Asked
why such edge cases are only found at the review stage, the GM proposed turning on the pre-review for builders and measuring it
holistically as a process decision with its own ident, after a couple of days or some tasks and again much later
(`specs/477-lane-builder-followups/request.md`, the paragraph beginning "But do you know what I mean about that"; filed as 477
T289, T290). The audit's falsifier (a dependent changed in more than 1 finding in 5) did not trip: over the baseline week a
dependent changed in 17 of 281 findings (6.0%). The trial tests a different cost, the follow-up tasks the batch's findings make.

## What it is judged on

The five figures of 477 T289's baseline, at `develop-to-main` over the 168 h to 2026-12-09T13:30Z (W7) and the last 60 changes
landed on main (N60) (`docs/records/measurements/2026-12-09/477-t289-builder-pre-review-baseline/record.md`):

| figure | W7 | N60 |
|---|---|---|
| (1) follow-up tasks filed a landed change | 0.62 | 0.55 |
| (2) tier-review findings a landed change | 0.28 | 0.30 |
| (3) changes reaching main an hour | 4.53 | 4.16 |
| (4) builder wall minutes a task, median | 10.6 | 10.9 |
| (5) builder tokens a task, median | 3.23 M | 2.82 M |

How the figures are weighed is a GUESS, the check-ins' to settle: the pre-review earns its place where (1) and (2) fall by more
than (3) falls and (4) and (5) rise. Rerun, read-only, with each check-in's own `UNTIL` (and `HOURS=48` at the two-day
check-in):

    make pre-review-figures UNTIL=<the check-in's end, UTC> HOURS=168 N=60 START=2026-12-09T14:48:38Z OUT=<dir>

(477 T296 ported the baseline's script, `docs/records/measurements/2026-12-09/477-t289-builder-pre-review-baseline/baseline.sh`, to
`l7r-gate measure pre-review`: the same figures for the baseline's window, 16.7 s a run against the script's 7 min 04 s.) A
check-in's window starts at this switch's landing, not at 2026-12-09T13:30Z: the landings between the two are under neither setting
cleanly. `START` is the trial's sample's start, the first builder-tier brief (477 T308's, per the round arbiter's
`ask:pre-review-switch-blocks-old-ticks`): it opens the window there where `HOURS` reaches earlier, and counts only the changes,
builders and tasks whose every task was first briefed at or after it.

## Its check-ins

- PART 3, after 2 days or 25 landed tasks, whichever comes first: the five figures over the window since the switch, against the
  baseline; the knob kept, or put back to `develop-to-main` with the figures that say so.
- PART 4, after 7 days or 100 landed tasks: the same, over the longer window, and this decision's label moved from `GUESS` to
  `MEASURED` on that measurement.

They are 477 T304 (part 3) and T305 (part 4), each queued waiting on the session (`waits=session` in
`specs/477-lane-builder-followups/queue.txt`), which lifts the wait at its point; this ident's triggers name the same points, so
`make process-owed` lists them when due.

## Its knob

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `review-tier` (`docs/settings/switches.json`, read by `rust/guard/shared/src/tiers.rs` `review_tier`) | `builder` | GUESS (a trial, 477 T290) | the five figures above, at parts 3 and 4 |

## Follow-ups by the kind of change (477 T343)

The GM, 2026-12-10 (`specs/477-lane-builder-followups/request.md`, the paragraph beginning "So we've talked about the ratio"):
for some kinds of task a follow-up is rare, for others many are reasonable, so figure (1) is judged "by category" beside the
overall number. Every task carries a kind tag set at filing, `make task-add KIND=<kind>/<domain>` writing `[kind: <kind>/<domain>]`
on its line (`rust/guard/shared/src/change_kind.rs`, re-exported by the gate's core since 477 T348); the domain is `tooling` (the lane, builders, guards, reviews) or `map`
(the map engine, its research and pages). A follow-up names its parent by the forms already in use (a hand-in's `Leaves open: X ->
Y`, a carried finding's `finding f<n> (..., on <commit>, <task>)`, a builder's `filed by <task>'s builder`) and ROLLS UP to the
parent's kind: `make pre-review-figures` counts each box a change's own diff adds and each finding on it carried as a task under the
kind of the change's own tasks (an untagged change as `untagged`), each kind's mean printed beside its expected rate. The check-ins
(parts 3 and 4) read these rows beside the overall figure.

| kind | what | expected follow-ups a landed change | how it moves | label |
|---|---|---|---|---|
| `structural` | changes a rule many parts rely on | 1.5 | high, falling fast as the parts settle | GUESS |
| `mechanism` | a new mechanism: a tool, a check, a record | 0.8 | falling as it is first used | GUESS |
| `local` | a local fix | 0.1 | near zero | GUESS |
| `speed` | the same outcome, faster or cheaper | 0.4 | the next cost found | GUESS |
| `docs` | a measurement, a record or docs | 0.1 | near zero | GUESS |

Each rate is a GUESS from 477 T343's task line on the GM's words (structural high but falling fast, local fix near zero) and the baseline's 0.62 over every
kind together; the code holds them at `KINDS` (cited `PROCESS: BUILDER_PRE_REVIEW`), and parts 3 and 4 retune each from its kind's
measured mean. The tasks filed 2026-12-08 and 09 were backfilled where their lines show the kind (a carried tier-review finding a
local fix, a timing or instruction-count target speed, a measurement or audit docs); the rest stand untagged.

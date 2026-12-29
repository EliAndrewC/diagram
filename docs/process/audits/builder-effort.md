---
kind: adopted
title: a trial of run-list builders at low effort against medium, by turns
for: whether a finished task costs less at low effort - the setting builder-effort (session | low | medium | by-turns), read at each start and resume of a run-list builder by rust/gate/crates/lane_dispatch/src/dispatch/effort.rs (S2548); by-turns, its default, builds a task whose first id is odd at low and one whose id is even at medium
measured: 2026-12-28
measurement: docs/process/TASK_USAGE_LOGGED/measurements/2026-12-28/s2548-effort-trial/results.md - before the trial, both halves at medium, 193 and 182 finished tasks: the odd ids' typical price -4.3% beside the even ones', 95% range -17.7% to +12.0%, so the split favors neither
command: python3 docs/process/TASK_USAGE_LOGGED/measurements/2026-12-28/s2548-effort-trial/read.py <the landing's UTC time> <now>
falsifier: low's price a finished task no lower than medium's, or a larger share of its tasks with a second builder, put out of promotion for a red or with a bug filed against them, or its builders plainly longer from start to staging
threshold: 15% less in price is the smallest saving to act on (GUESS), which 342 finished tasks an arm show 4 times in 5, some three days
cost: what low effort loses in tasks built worse while the trial runs
last-audited: 2026-12-28
cadence-days: 30
covers: builder-effort
---

What a builder writes, and carries on in its context, was 23.6% of a day's price (S2536, 2026-12-28), and no one had tried a builder at another
effort. Feature 293 compared medium with higher efforts, for sessions, and kept medium. The trial is read by S2560, which sets the
value that stands. To end it sooner: `make tiers SET=builder-effort=session REASON="<why>"`.

- **Turned down**: the arm drawn at each start: a task's second builder could take the other arm, and its price would belong to neither.
- **Turned down**: a day at low and a day at medium: the days differ in what is built and in how full the machine is.
- **Turned down** while the trial ran: low for fix-ups and repairs too: a red may be what low effort cost, and mending it so would hide that.
  Taken since S2879 (2026-12-29): they start at the setting too.

## The first look (S2560, 2026-12-28)

The GM had low set for every run-list builder that mends no red at 19:23Z, before the trial's end. At 78 finished tasks low stands: the typical price is
23.7% under that of the 776 tasks before at the same sizes (95% range 15.2% to 30.6%), a task takes 14 minutes in place of 24, and second builders, reds and bugs
are not shown to be worse. Figures, the cases read and what is not known yet: `docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2560-low-first-look/results.md`.
The setting's default stays `by-turns` until S2723 has read the bugs that take days to be found, not before 2026-12-31.

## The task review at the builder again, as a trial (2026-12-09, 477 T289, T290)

- **Weighed**: the review left batched at `develop-to-main`, where 461 T171 and T173 put it on 2026-11-28, against turning on
  the pre-review for builders, after the
  session's classification of 477 T150 to T279 found about a quarter came from tier-review findings on fresh fixes (477 T290's
  line; no measurement directory holds it). The GM's proposal, 477 T289 and T290 (`specs/477-lane-builder-followups/request.md`,
  2026-12-09), asked for it as a setting measured before, after a couple of days or some tasks and much later.
- **Taken**: `set_to_builder`, `five_figures` and `check_ins`, for the reasons why.md gives: the knob set to `builder` in
  `docs/settings/switches.json` (commit e127ed3747), its baseline 477 T289's five figures before the switch, its check-ins 477
  T304 (part 3) and T305 (part 4), each queued waiting on the session.
- **Rejected**: `develop-to-main` kept: few defects reached develop and a builder's review cost a plan-review round every task,
  123 s a pass's median, but the trial tests the follow-up tasks the batch's findings make.
- **Measurements**: the baseline, `measurements.jsonl` line 1 (measured at `develop-to-main`): its two windows sized `HOURS`
  and `LAST`, and the `KINDS` rates were set beside its 0.62.
- **Reopens**: each check-in, on its figures; and the audit's falsifier (`docs/process/audits/review-tier.md`), a dependent
  changed in more than 1 finding in 5 over the develop-to-main tier's first twenty findings (the audit's GUESS).

## The trial's sample: from the switch's landing, or from the first builder-tier brief (2026-12-09, 477 T296)

- **Weighed**: the window opening at the switch's landing, as 477 T304's and T305's lines first had it, against opening at the
  first brief at review-tier `builder`, after the round arbiter's ruling on `ask:pre-review-switch-blocks-old-ticks` that the
  sample is the tasks briefed at `builder` and that one briefed before is the baseline's side, counting in neither check-in.
- **Taken**: `START`, in `five_figures`, for the reason why.md gives: the window opens at it where `HOURS` reaches earlier.
- **Rejected**: the switch's landing: tasks in flight then were briefed under `develop-to-main` and would count as the trial's.
- **Measurements**: `measurements.jsonl` line 2, the run below.
  - `measurements/results/2026-12-16T10-27-50Z/`: the figures over the window from `START` and the last 60 changes, taken at
    the conversion, no check-in: 0.61 follow-ups and no tier-review finding a landed change (no batch review is asked at
    `builder`), 2.03 changes to main an hour, a task's builders a median 26.7 min and 7.47 M tokens; 4 min 08 s a run where 477
    T296's port read the baseline's window in 16.7 s.
- **Reopens**: the knob switched again, whose own first brief would open the next sample.

## Follow-ups read by the kind of change (2026-12-10, 477 T343)

- **Weighed**: figure (1) as one ratio over every change, against read by category beside the overall number, from the GM's
  words of 2026-12-10 recorded with 477 T343 (some kinds of task are expected to shake out few follow-ups, others many).
- **Taken**: `kind_tagged` and `follow_ups_by_kind`, for the reasons why.md gives: five kinds crossed with two domains, the tag
  asked of every box by `make task-add`, each kind's expected rate a GUESS at `KINDS`, the tasks filed 2026-12-08 and 09
  backfilled where their lines show the kind.
- **Reopens**: a kind's measured mean at a check-in off its expected rate, which retunes the rate.

## The kinds' home: the gate's core, or the shared crate (2026-12-10, 477 T348)

- **Weighed**: the kinds and the tag's reader kept in the gate's core, against moved down to the shared crate, after 477 T348
  had each kind set its own run-list follow limits, which the pool's policy reads; the gate's core builds on the shared crate,
  never the other way.
- **Taken**: the shared crate, the gate's core re-exporting them; `follow_ups_by_kind`'s rates unchanged, the follow limits
  `BUILDER_SCHEDULING_POLICY`'s.
- **Reopens**: a reader of the kinds the shared crate cannot reach.

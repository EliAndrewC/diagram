## The task review at the builder again, as a trial (2026-12-09, 477 T289, T290)

- **Weighed**: the review left batched at `develop-to-main`, where 461 T171 and T173 put it on 2026-11-28, against turning on
  the pre-review for builders, after the
  session's classification of 477 T150 to T279 found about a quarter came from tier-review findings on fresh fixes (477 T290's
  line; no measurement directory holds it). The GM's proposal, 477 T289 and T290 (`specs/477-lane-builder-followups/request.md`,
  2026-12-09), asked for it as a setting measured before, after a couple of days or some tasks and much later.
- **Taken**: `set_to_builder`, `five_figures` and `check_ins`, for the reasons why.md gives: the knob set to `builder` in
  `docs/settings/switches.json` (commit e127ed3747), its baseline 477 T289's five figures before the switch, its check-ins 477
  T304 (part 3) and T305 (part 4), each queued waiting on the session. Answers RN-047 with `five_figures`.
  Answers RN-106 with `five_figures`. Answers RN-160 with `set_to_builder`. Answers RN-160 with `five_figures`.
- **Rejected**: `develop-to-main` kept: few defects reached develop and preventing them earlier would cost far more (the GM,
  `specs/461-landing-lane/request.md`, 2026-11-28 late evening, the ruling 461 T171 records), a builder's review a plan-review
  round every task, 123 s a pass's median over 2,017 plan-review rows read 2026-11-27 (`docs/process/audits/review-tier.md`).
- **Measurements**: the baseline, `measurements.jsonl` line 1 (measured at `develop-to-main`): its two windows sized `HOURS`
  and `LAST`, and the `KINDS` rates were set beside its 0.62.
- **Reopens**: each check-in, on its figures. The audit's falsifier (`docs/process/audits/review-tier.md`), a dependent changed
  in more than 1 finding in 5 over the tier's first twenty findings (its GUESS), reopens nothing here: that window closed on
  2026-11-29 at 1 of 20 (`measurements.jsonl` line 3), and the audit names no recent one.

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

## The check-ins' test: each figure's change relative to the baseline's (2026-12-16, 485 T154)

- **Weighed**: the earlier test, the review earning its place where (1) and (2) fall by more than (3) falls and (4) and (5)
  rise, each figure unweighted, against each figure read as its change relative to the baseline's, (2) left out and (1)'s
  relative fall set against each of (3)'s, (4)'s and (5)'s.
- **Taken**: the relative reading, in `five_figures`, as why.md gives it; the weighing, the tie putting the knob back and the
  trial carrying the burden as the changed setting are GUESSes, no ruling giving them, the check-ins' to retune.
- **Rejected**: the earlier test: it counted (2), which reads 0 at `builder` by construction, no batch review being asked there.
- **Reopens**: a check-in's figures, which retune the weighing.

## The check-ins' test: the relative reading, or the test as it was decided (2026-12-22, 500 T94)

- **Weighed**: 485 T154's relative reading kept, against the test of the `decision.md` this directory replaced: (1) and (2) falling
  by more than (3) falls and (4) and (5) rise, its weighing a GUESS left to the check-ins.
- **Rejected**: the relative reading as the rule: it was chosen while the text was converted, no ruling gives it, and it settles
  before the first check-in what was left to the check-ins, a tie or any larger cost putting the knob back.
- **Taken**: `five_figures`' test as it was decided, (2)'s reading of 0 at `builder` said beside it as a limit.
- **Reopens**: a check-in, which may take the relative reading or another on its figures.

## The first check-in: the knob kept at `builder` (2026-12-25, S897)

- **Weighed**: the knob kept at `builder`, against put back to `develop-to-main`, on 48 h of figures. Against the baseline's week:
  (1) 0.51 follow-ups a landed change for 0.62, down 18%; (3) 5.31 changes an hour for 4.53, up 17%; (4) a median 34.6 min a
  task for 10.6 and (5) 6.11 M tokens for 3.23 M, up 226% and 89%. (2) reads 0 by construction.
- **Taken**: kept for two reasons, though `five_figures`' test is not met: (1) fell by less than (4) and (5) rose. First,
  most of the rise in (4) and (5) is not the review's: in the usage log it is 1.7% of the window's minutes and 13.2% of its
  tokens, where compiling, waiting on a build slot and tests are 58.7% of the minutes. Read by the review's own share, the
  figures neither show it earning its place nor show it failing to.
  Second, putting it back now would leave work unreviewed: at `develop-to-main` the landing tier's batch asks the review, and
  validation, which forms that batch, has been held since 2026-12-22 (the lane's `hold.json`).
- **Rejected**: reading (1)'s fall as the review's doing: it read 0.61 over the trial's first 163.65 h (`measurements.jsonl` line
  2) and 0.67 over the last 60 changes, against the baseline's 0.55 over its own last 60.
- **Reopens**: the second check-in (S898), which should weigh (4) and (5) by the review's own share; validation resumed, which
  removes the second reason.
- **Measurements**:
  - `measurements/results/2026-12-25T18-35-30Z/` (`measurements.jsonl` line 4): the last 48 h in which a change reached main,
    to 2026-12-21T07:06:00Z, and the review's share. The check-in's two other windows read no change: the 48 h before it, main
    having taken nothing, and the trial's first 48 h, whose transcripts are deleted (S1553), so no two-day figure exists.

## The second check-in: the knob kept at `builder`, the label `MEASURED` (2026-12-25, S898)

- **Weighed**: the knob kept at `builder`, against put back to `develop-to-main`, on 168 h of figures. Against the baseline's week:
  (1) 0.63 follow-ups a landed change for 0.62, no fall; (3) 3.00 changes an hour for 4.53, down 34%; (4) a median 34.7 min a
  task for 10.6 and (5) 6.67 M tokens for 3.23 M, up 227% and 106%. (2) reads 0 by construction.
- **Taken**: kept, though `five_figures`' test is not met: the review has not lowered the follow-ups, which is what the trial was
  for. Three reasons outweigh it. First, the rise in (4) and (5) is mostly not the review's: it is 11.9% of the window's tokens,
  and its reviewers ran for 1.5% of the minutes. Second, it stops faulty plans, which the five figures do not count: 121 of 940
  plan reviews were BLOCKED, and in the audit of 489 T82 (`docs/process/audits/review-tier.md`) 45 of the 60 blocks that could be
  followed led to a source change or a filed task. Third, validation is still held (the lane's `hold.json`), so at
  `develop-to-main` nothing would review the work. `check_ins` now says both check-ins are taken and what the next one waits on.
- **Rejected**: put back on the test alone, for the third reason above all; and (3)'s fall read as the review's doing, since the
  two weeks differ in much else and the first check-in's 48 h read 5.31.
- **Reopens**: validation resumed, which removes the third reason and lets the two settings be compared again.
- **Measurements**:
  - `measurements/results/2026-12-25T19-15-00Z/` (`measurements.jsonl` line 5): the last 168 h in which a change reached main, to
    2026-12-21T07:06:00Z, the review's share, the missing changes and the reviews by verdict. The sample holds 504 of
    the 618 changes that reached main in the window, 104 of the 114 missing committed 2026-12-13 to 12-15, likely for want of
    transcripts (S1553); with all of them (3) reads 3.68, still under the baseline.

## The filing lines that messages print name `KIND=` (2026-12-28, S904)

- **Weighed**: a further attempt after 477 T343, not enough because it asked the field and left the messages that say how to file
  a task as they were. `KIND=` put in each, against every asked field put in each, and against no change, the refusal printing the
  whole line to run (`TASK_IS_ITS_OWN_FILE.refused_in_one`).
- **Taken**: `KIND=<kind>/<domain>` in each message that prints a filing line; `kind_tagged` unchanged. It saves no refusal: run on
  2026-12-28 with `KIND=` and a title alone, `make task-add` still asked for eight other fields.
- **Rejected**: every field in each message, which would copy into some twenty places a list the refusal keeps in one.
- **Reopens**: a filing refused because a printed line gave a kind its title already had.

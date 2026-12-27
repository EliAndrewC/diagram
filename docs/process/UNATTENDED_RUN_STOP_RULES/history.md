## A rule set for one run (2026-12-04 and 2026-12-05, 470#0 and 470#1)

- **Weighed**: a long run on the tooling left to go on by itself, against one stopped by a rule on whether it converges; and, for the
  measure, real defects filed for each task closed, or the list of open tooling tasks shrinking over 6 hours.
- **Taken**: both measures at first, then the list alone, the ratio only reported, after the ratio had stopped the run at 0.60. The checks ended on
  2026-12-05, while the GM was home and watching. The text then said that an unattended run would start them again.
  `docs/process/process-decisions/part-9.md`, "The tooling run before the process reviewer and the Rust port, under stop rules", records it.
- **Reopens**: closed by the next entry.

## Not a rule all the time (2026-12-09, 477 T268)

- **Weighed**: the 6-hour rule coming back with each unattended run, against a rule in place only when the GM puts it there.
- **Rejected**: its coming back by itself: that morning the pool was held on 477's follow-ups, the stop rules given as one reason, four days
  after their checks had ended (`specs/470-builder-throughput/gm-review.jsonl`, the question of 2026-12-09).
- **Taken**: `window_only_when_gm_sets_it`. The GM ruled it: 477 `request.md`, 2026-12-09, headed "~10:3Z", which gives the minute no
  closer. Answers RN-177 with `window_only_when_gm_sets_it`.
- **Reopens**: the GM's word that such a rule is to hold for every unattended run.

## An ident of its own (2026-12-25, 528 T91)

- **Weighed**: which decision owns the rule, recorded until now only in an amended paragraph of `part-9.md`: `FEATURE_RUN_UNATTENDED`,
  `ROUND_ARBITER_RULES_AT_TRIPWIRE`, `NEW_TASKS_COUNTED_BY_KIND`, `POOL_TREES_KEPT_BUSY`, or an ident of its own.
- **Rejected**: `FEATURE_RUN_UNATTENDED`: it says when a session may stop one feature short of its landing, on the evidence about that
  feature's work, and stands unchanged whether or not the GM limits a run over many.
- **Rejected**: `ROUND_ARBITER_RULES_AT_TRIPWIRE`: its tripwires stand all the time and end in the arbiter's ruling, not the GM's.
- **Rejected**: `NEW_TASKS_COUNTED_BY_KIND`: it says how tasks opened are counted, and stops nothing.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it says how a free tree is filled, and would not be weighed again if such a rule were set.
- **Taken**: this ident; no behavior changed.
- **Reopens**: one of the four rejected decisions changed so that it says when a stop rule of the GM's binds.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-11-10Z/` - checks of the open tooling list put on the owed list: 3 before the ruling of 2026-12-09, the last
    done on 2026-12-05, and none of the 335 items owed after it.

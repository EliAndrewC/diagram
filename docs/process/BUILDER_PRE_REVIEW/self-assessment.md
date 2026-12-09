# BUILDER_PRE_REVIEW: self-assessment
<!-- PROCESS: BUILDER_PRE_REVIEW -->

- [ ] Follow-up tasks filed a landed change are below the baseline's 0.62 (W7) or 0.55 (N60).
  evidence: figure (1) of the baseline command rerun over the window since the switch landed, beside the baseline's.
  origin: 477 T289's figure (1); the 2026-12-09 classification of 477 T150 to T279 (a quarter from tier-review findings on fresh
  fixes, 477 T290's task line).
- [ ] Tier-review findings a landed change are below the baseline's 0.28 (W7) or 0.30 (N60).
  evidence: figure (2) of the baseline command rerun over the same window, beside the baseline's, with the findings by class.
  origin: 477 T289's figure (2); `docs/process/audits/review-tier.md`'s falsifier, which counts findings by class.
- [ ] Changes reaching main an hour have not fallen below the baseline's 4.53 (W7) or 4.16 (N60) by more than the follow-ups saved.
  evidence: figure (3) of the rerun beside the baseline's, and figures (1) and (2)'s change, with the builder count over the window
  (`make tiers`: `builders`).
  origin: 477 T289's figure (3); 468 T165's deciding metric, changes landed an hour.
- [ ] A task's builder wall time and tokens have not risen past what the follow-ups saved cost.
  evidence: figures (4) and (5) of the rerun, median and p90, beside the baseline's 10.6 min and 3.23 M tokens (W7), and the
  builder minutes and tokens of the follow-up tasks avoided (figure (1)'s fall times their median).
  origin: 477 T289's figures (4) and (5); the 2026-11-28 reason for the knob, a plan-review round every task (123 s a pass's median).
- [ ] The knob read `builder` through the whole window measured, and nothing else that moves the figures changed unremarked.
  evidence: `make tiers`'s `review-tier` line with its date, and the other knobs' dates and the lane's changes over the window listed.
  origin: 477 T289's record, "What else changed in the window" (the builder count, ticks to develop and 468 T165's carry all moved
  the baseline's week).

## What is wrong that no item covers?

---
kind: adopted
title: an open question is said to the GM again, by when he came back and how urgent it is
for: nothing asked of the GM is forgotten because one message was missed
measured: 2026-12-25
measurement: before - 13 questions and 26 held tasks had been forgotten, the oldest question of 2026-11-07 (docs/process/GM_REVIEW_AFTER_LANDING/history.md, S1530); the two times themselves are not measured
command: make gm-review
falsifier: an urgent question that stood unsaid while he was about, or his word that he is told of one too often
threshold: one of either (GUESS)
cost: a line or more in some answers to him, and a wake of the session where an urgent one is due
last-audited: never
cadence-days: 30
covers: BACK_S
covers: URGENT_S
---

`GM_REVIEW_AFTER_LANDING.whole_list_on_return` and `.said_until_answered` (S1530), in `rust/guard/shared/records/src/gm_questions/due.rs`. Both are
GUESS knobs.

- `BACK_S`, 3 hours (`L7R_GM_BACK_S`): a message so long after his last one is a return, answered with the whole open list; it also ends the
  time he is taken to be about. Too short where he is given the list in the middle of a talk.
- `URGENT_S`, one hour (`L7R_GM_URGENT_S`): how long an urgent question may stand unsaid while he is about.

---
kind: adopted
title: a revision's spec files read by object id over one kept listing
for: a ranking, and so a handout, spends little processor time in git reading the spec files of staging and develop, the same texts read
measured: 2026-12-24
measurement: one call of 2,999 names of staging's spec files, `git cat-file` alone - by `<rev>:<path>` 3.7 s of processor time, the same files by object id 1.2 s, `git ls-tree -r` of the whole spec root 0.05 s; three runner picks in one process over the live state, one run each back to back, the same three picks, this and the kept token rows of `lane_log::tail` together - git's processor time 32.1 s before, 4.3 s after, the process's own 7.8 s before, 5.1 s after
command: make rust-test CRATE=rust/guard/shared/records ONLY=features::tasks::listed
falsifier: a spec text read through the listing that differs from `git show` of the same name, or a runner whose memory grows with each move of staging
threshold: one differing text
cost: the texts asked of staging and develop held in a runner's memory, at most about 25 MB a branch; a listing of 0.05 s each time a branch's spec root moves
last-audited: 2026-12-24
cadence-days: 30
covers: LIST_FROM
---

`rust/guard/shared/records/src/features/tasks/listed.rs`. LIST_FROM, 48 names, is a GUESS knob: about where a listing and its `rev-parse`
cost what asking git by name does. It moves cost alone.

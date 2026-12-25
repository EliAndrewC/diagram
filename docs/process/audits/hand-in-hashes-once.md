---
kind: adopted
title: a hand-in asks git once for the ids of many files, and only of those it needs
for: the check that every change of a hand-in arrived takes no longer for thousands of files than for ten (standalone S1605)
measured: 2026-12-25
first-audit: how many `git hash-object` processes one `make builder-done` of 1,000 files or more starts, and the seconds its check takes
measurement: the check (`carry::missing`, no-commit form) timed on a commit of 4,113 files in one directory of a scratch repository, two runs of each - 15.6 and 35.3 s before where the files had changed since the base, 60.7 and 48.7 s where the base held them already, at loads of 38 to 44; 0.6 s in both after, at a load of 31
command: git grep -n 'hash-object' -- rust, for a call in a loop over files; the test the_end_asks_git_as_often_of_many_files_as_of_few counts the starts
falsifier: a hand-in's git processes grow again with its files, or a file that did not arrive is passed as arrived
threshold: more than 100 git hash-object processes in one hand-in (a GUESS), or one lost file passed
cost: one module of two readers, and a file git cannot read stops the check in place of being named as lacking
last-audited: never
cadence-days: 30
covers: NAMED
---

`NAMED` = 500 paths (`rust/gate/crates/core/src/blobs.rs`), a GUESS: past it a commit is listed whole, so that the paths do not outgrow
one command line. How much a hand-in saves as a whole was not measured, only its check. Of the 3,236 commits of 48 hours on `staging`, 15
changed more than 100 files outside `specs/` and one more than 1,000, so the saving is a few minutes a day at most (GUESS).

Not taken: `git cat-file --batch-check` for the ids a commit holds. It reads a path's directories again for each path: 8.2 s for the 4,113
files of one directory, and 2.2 s for 4,000 files of this repository, where a listing took 0.03 and 0.25 s.

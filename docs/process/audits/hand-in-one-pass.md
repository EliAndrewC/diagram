---
kind: adopted
title: a hand-in joins the work and its base in git's store and brings its tree to the result by one checkout
for: a builder's hand-in waits for no second look at the same files of its tree, and its two longest steps, apply and keep, take less of it (standalone S1764)
measured: 2026-12-25
first-audit: the median and the slowest tenth of the `apply` and `keep` lines of the hand-ins of one day, from the event log
measurement: before, 2026-12-25 from 12Z, `apply` 4.0 s at the median and 13.7 s at the slowest tenth, `keep` 5.9 and 15.2 s; the git calls of `apply` alone, old and new by turns in a scratch clone, 1.5 s and 1.0 s at the median of 12 pairs, 2.5 s and 1.1 s of 5 more, with 2.7 s and 1.2 s of processor time, the staged tree the same in every pair
command: jq 'select(.src=="hand-in")' over l7r-events/*.jsonl in the git common directory, the lines whose step is apply, keep or one of their parts; the tests the_joined_apply_stages_what_the_pick_would and the_joined_apply_asks_for_one_checkout
falsifier: a file of a hand-in staged otherwise than a pick onto the base would stage it, or `apply` no shorter than before at the median of a day of the same load
threshold: one file staged otherwise, or a median of `apply` above 3.6 s over 100 hand-ins (a GUESS)
cost: one function in rust/gate/crates/land_carry/src/carry/apply.rs beside the older way, which a conflict still takes, and one in rust/gate/crates/task_tree/src/builder_tree/held.rs
last-audited: never
cadence-days: 30
covers: rust/gate/crates/land_carry/src/carry/apply.rs
---

The two steps waited on whole passes over a tree of 42,700 files, 0.1 to 0.5 s each with the files in memory and seconds where the host had
put them out. They waited on no lock, and this git flushes neither loose objects nor refs unless told to: a preload library counted no
flush in 12 commands.

What the whole hand-in saves was not measured before the landing, since the build of `develop` runs it. Expected (GUESS): `apply` from 3.6 s
to about 2 s, `keep` from 5.8 s to about 4 s.

Not taken:

- The index saved before the work put back in place of the tree's own, to spare the checkout: the files on the disk would still have to be
  brought to it, and a file changed meanwhile would not be seen.
- Git's settings for flushing: nothing is flushed as it is.
- The release's checkout to the build the tools stand at: it saves the tree's next `make` a build.

---
kind: declined
title: four questions about the repository's files asked at the hand-in - a new file's carry rule, a setting's place, the launcher's verbs, a new guard's row
for: S1747, "have the hand-in ask those of the files it changed by the program already built, in seconds and with no compile"
measured: 2026-12-25
measurement: 2026-12-22T22:40Z to 2026-12-25T22:40Z, 61 correctness batches red, 4 of them on these tests (check-3916, 4025, 4027, 4030). Replayed on the change at fault with develop's build of that hour, the questions named the fault of one, 4030 (9.9 minutes); the ask took 0.08 to 0.17 s in an unoptimized build, most of it git's list of the changed paths
command: grep -lE "thread '.*(every_guard_has_its_row_in_the_firing_log_suite|every_setting_has_its_place_and_every_sheet_its_setting|every_file_has_a_rule_or_a_reason|the_launcher_hands_each_verb_to_its_program)' panicked" /diagram/.git/l7r-lane/attempts/check-*.log
falsifier: what would reopen it - batches going on turning red on one of these tests by faults that develop's build of the hour could have named
threshold: 3 such batches in 30 days on one test (GUESS)
cost: none: built, then taken out before its hand-in
last-audited: 2026-12-25
cadence-days: 30
---

A hand-in runs as `develop`'s build and reads the tree of its work. So it cannot ask by a rule the work itself brings or one that has
reached only `staging`, and three of the four faults were of those two sorts. The place to ask is the start of promotion, with the tree's own
build and before anything compiles: F525.T02 and F525.T03.

A fifth fault of the kind, the three modal checks' agent files left behind their guidelines, turned four batches red (check-1978, 3227,
3926, 4034), 50.3 minutes of batches. The hand-in would have written them again in 0.05 to 0.14 s, only for work on those seven files. It is
left out because the GM withdrew a check of the same fault from the builders on 2026-12-19 (496 T35, RN-213): it reopens on his word
alone, and the reasons are in `docs/process/CHECK_RUN_AT_LATEST_STAGE/history.md` under S1747.

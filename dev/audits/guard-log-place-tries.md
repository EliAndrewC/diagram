---
kind: adopted
title: a guard-log entry whose name is taken tries the next microsecond, at most 1,000 times
for: no entry of the guard log or the escape log lost when two writers of one process write in the same microsecond
measured: unmeasured
first-audit: the count of entries dropped after 1,000 taken names - the writer's None from `l7r_shared::log::place` - over a week of the guard log, against the entries written
measurement: before - 468 T153 (r217): `task_start`'s escape pin red once in the correctness tier's snapshot check-1023, two entries of one process in one microsecond, one renamed over the other (census 0 of 1 runs, method: the snapshot's attempt log)
command: ls ~/.claude/guard-log/ | cut -c1-21 | sort | uniq -c | sort -rn | head
falsifier: an entry dropped after 1,000 taken names, or one write's probing seen in a profile of the guard
threshold: 1 dropped entry (GUESS)
cost: one hard link a try, only where the name before it was taken; a write that finds its name free costs one link, as the rename did
last-audited: never
cadence-days: 90
covers: PLACE_TRIES
---
`l7r_shared::log::place` (468 T153) writes an entry to a temporary of its own and hard-links it into place under
`<UTC to the microsecond>-<pid>.json`, refusing a name already taken and trying the next microsecond. `PLACE_TRIES` = 1000 is a
GUESS: one process's writers meet in one microsecond by the handful, never the thousand, so the bound is never reached by writers
and only stops a directory that refuses every name (a damaged one) from holding the caller. Weighed: no bound (a loop with no end
where linking fails as taken for another cause) and the old rename over the name (the entry lost, r217).

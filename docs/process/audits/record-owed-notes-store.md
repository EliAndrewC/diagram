---
kind: declined
title: a store of the parsed notes and their git log, kept between runs of make record-owed
for: the store 502 T88 declined, asked again over a working day since T88 and T83 landed (511 T56) - a listing that takes minutes holds up the page session that asks it
measured: 2026-12-25
measurement: docs/process/RECORD_CHECKS_OWED_BY_WORDS/measurements/2026-12-25/511-t56-record-owed-day/results.md - on 2026-12-24 97 record-owed calls, median 101 s, and 99 apply-edits, median 145 s; the notes parse and the history log are 39% to 40% of a usual run's processor time and 9% of a wide one's, so not the larger part
command: python3 -I docs/process/RECORD_CHECKS_OWED_BY_WORDS/measurements/2026-12-25/511-t56-record-owed-day/runs.py <a day's lines of l7r-events>, then one.sh beside it for one run's parts
falsifier: what would reopen it - a record-owed median past 10 s with the notes parse and the git log over half of a run's processor time
threshold: over half of the processor time, as "the larger part of a run" is read here; the 10 s is a GUESS
cost: none: not built; the cheaper changes are filed as S145, S146 and S147
last-audited: 2026-12-25
cadence-days: 30
---
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS -->

Much of a day's run is the wait for one of the three places heavy record commands share (`record-places`): 18 of the 27 runs whose output is
kept waited. S147 halves the log with no store. S146 has the second listing of `make apply-edits` reuse the first's history and base, and S145 cuts a wide listing's
history walks.

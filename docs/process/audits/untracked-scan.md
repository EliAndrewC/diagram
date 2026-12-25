---
kind: adopted
title: the files git does not track are read by one reader, from git status (502 T21)
for: a check, hand-in or guard on a busy disk no longer waits minutes for git to open every directory of the tree
measured: 2026-12-22
measurement: in one hour 860 ls-files --others scans ran for 624.6 process-minutes (overlapping), last-run.sh 666 of them and 497.8 minutes; on trees not read lately ls-files took 26 to 91 s on six and status 1 to 11 s on five others; last-run.sh --state on one tree took 43 to 84 s before and 2.6 to 5.6 s after, the same key; an hour on 2026-12-24, after the landing, held 163 ls-files --others scans for 0.2 process-minutes and 3,994 scans of every kind for 25.9, against 1,058 and 666.0
command: python3 docs/records/measurements/2026-12-22/502-t21-untracked-scan/sample.py 3600 <tsv>, then python3 docs/records/measurements/2026-12-24/502-t37-scan-after/count.py <tsv>
falsifier: the same hour counted after the landing still shows these callers' scans at minutes each, or a check that missed a new file ls-files would have named
threshold: one missed file, or more than a tenth of the 624.6 process-minutes left (GUESS)
cost: git status also looks at the tracked files, which ls-files --others did not; a directory holding no tracked file is listed by a second command
last-audited: 2026-12-24
cadence-days: 30
covers: rust/guard/shared/base/src/untracked.rs
covers: scripts/gates/last-run.sh
---

`git ls-files --others` opens every directory of the tree each time it is asked. `git status` of the whole tree reads git's untracked
cache and opens only the directories that changed. `l7r_base::untracked` asks `status`, and `last-run.sh` does the same in shell. A
check that writes nothing holds one scan for its whole run. The figures, their methods and what they do not answer are in
`docs/records/measurements/2026-12-22/502-t21-untracked-scan/results.md`.

Counted again two days after the landing (502 T37), the threshold holds: about a twenty-fifth of the minutes are left, and no scan took
over 18 s. The load was lower that hour, so not all of the fall is this change's, and the count cannot show a missed file. The hour, one
gate run told apart and what blocked on the disk are in `docs/records/measurements/2026-12-24/502-t37-scan-after/results.md`.

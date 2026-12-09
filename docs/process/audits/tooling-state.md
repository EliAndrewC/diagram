---
kind: adopted
title: the tooling state of the common git directory pushed to the private tooling-state repository
for: a lost container loses no check answer and no measurement - the common git directory's record-checks and l7r-events are pushed after every landing and merged back into a fresh checkout or a replacement container
measured: 2026-11-25
measurement: (history: taken in the session clone of the time, before 463's worktree layout) on that clone's state (2,837 answers, 71 MB; 31 logs, 122 MB), the machine at load 24 to 28: the git mirror's first push to GitHub 29.3 MB in 8.7 s, a landing's push after it 0.13 MB in 7.0 s (to a local bare remote 0.13 and 0.72 MB in 2.6 and 9.7 s; the first there 126 s, packed three times before the fix that packs it once); the landing itself waits 0.03 s (the push is detached); the mirror on disk 29 MB, steady across three pushes (repacked each run); a restore over the full state 15.9 s. The alternative, a tar.gz snapshot of both, 33.8 MB and 4.7 s every landing. Whole logs committed unsegmented grew the mirror 9 MB a commit
command: make state-push (its line gives the seconds and the bytes sent); the record of every run is <common .git>/tooling-state.log, one JSON line each (action, outcome, s, bytes, answers, lines; the coordinator's tree as `tree`, `clone` on a line before 476 T90, which nothing here reads)
falsifier: no restore has ever brought anything back (no `"action": "restore"` line of the common git directory's tooling-state.log with answers or lines above 0) and the pushes cost more than they save - a push grown slow or large, or failing
threshold: a landing's push past 60 s or 5 MB sent as the median of the log's last 20 pushes, or more than 1 failed push in 20, or 90 days with no restore that brought anything back (GUESS; a restore saves the answers' re-checking, 2,837 answers of agent checks when measured, against detached seconds no session waits on)
cost: no session time (detached; 0.03 s at the landing); 3 to 10 s of one core a landing and 0.1 to 0.7 MB sent; 29 MB of disk for the one mirror under the common git directory; one fetch at a fresh checkout's first sync-in
last-audited: 2026-11-25
cadence-days: 30
covers: landing script scripts/state-sync.sh
---

451 T258, the GM 2026-11-25, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-25: before three parallel builders (451 T254-T257) and the tooling-state repository (451 T258)". The repository is
PRIVATE: what it holds is never linked or copied anywhere public. `scripts/state-sync.sh` (its header holds the mechanism and why
each part is as it is): `make land` and `make land-tooling` run `push --detach` after their own push and exit with their own code;
`make state-restore [FROM=<branch>]` merges a branch back, and `sync-with-main.sh sync-in` does so once for a checkout with no
mirror yet. The branch is named for the coordinator's tree (`l7r-gate layout coordinator`): `coordinator` in the develop branch
layout, onto which the session clone's own branch was carried at the cutover, its history kept (463 T87, T140).

Chosen by measuring (above): a bare git mirror under the common .git, committed into, over tar snapshots - a landing sends what
changed, not everything. The logs go in as 8 MB segments (`SEGMENT`, a GUESS knob) so an append re-sends one segment and no file
nears GitHub's 100 MB limit, which 449's 38.6 MB log was on its way to.

Known limits, accepted (this builder, 2026-11-25): a detached push's failure is said at the NEXT landing, not the one that started it
(the alternative, a foreground push, delays every landing 3 to 10 s); a landing's push sends the grown logs' last segments whole
(0.1 to 0.7 MB) where a delta would be a few KB - git's thin pack found no base for them, not pursued at this size. The audit
register's check did not see this step when it landed (a script called from a recipe was none of its detectors); since 451 T269 a
script newly called from a landing recipe is a landing step, and this entry's `covers:` line names it.

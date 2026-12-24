---
kind: adopted
title: a failed build of develop's shared tools opens one repair
for: a crate that stops compiling through another's change is mended at once, now that no builder and no promotion builds the tools
measured: 2026-12-23
measurement: 16 failed shared builds from 2026-12-20 to 2026-12-23, 12 of them one break of two tasks that crossed (499 T97 and 501 T07, mended by f828ad34b3), read from the tools' build log and the lane's log
command: grep -c '"why":"tools-red"' /diagram/.git/l7r-lane/lane.jsonl
falsifier: repairs opened for builds that failed for no code, or failed builds left with no repair, over a month
threshold: more than 1 in 5 repairs answered moot with no change made, or any code failure without one (GUESS)
cost: the lane runner's poll, two file times and at most one small read with nothing changed
last-audited: never
cadence-days: 30
covers: AGAIN
covers: NAMED
---
The GM, 2026-12-23: "as long as the act of a failing tool build after promotion notifies something, which then creates a, like, critical blocker task to fix things, then that's probably okay." `AGAIN` (10 minutes before a build that was stopped or starved is tried again) and `NAMED` (3 errors a line) are guesses.

# 477 T486: the lane wait's owed lines replayed under the new rules (the "before" for the after-reading)

Measured 2026-12-13 by 477 T486's builder, read-only, over `/diagram/.git/l7r-lane/lane.jsonl` from 06:09:37Z (477 T421's
`run-dispatch`, the window T459 called clean) to 14:43:37Z (the log's last line as read).

## Before

T459's figure (`docs/records/measurements/2026-12-13/477-t459-run-list-wakes/results.md`): **1.5 lane-wait-inclusive wakes per task ticked on origin/main** over
06:09:37Z..11:24:39Z, 15 of its 23 wakes the lane wait's; and 15 of the lane wait's 20 wakes run-list lines, 4 of them refusals.

## The replay

The `owed` lines in the window that were not `info` (each could end a wait; several lines often end one wait together):

    jq -r --arg a 2026-12-13T06:09:37Z 'select(.event=="owed" and .utc>=$a and .info!=true) | .utc' lane.jsonl | wc -l   # 71

| line kind | count | under T486 |
|---|---:|---|
| a run-list brief refused (`why` `run`, "did not start a builder") | 8 | written `info`: no wake |
| the frozen tier's line, a ceiling already said (`since` and `period` repeated, `develop` moved by a filing) | 5 of 9 | not written again |
| a run-list end, `FOR THE SESSION:` blank | 17 | still wakes: each held 1 to 3 bulleted items under the heading (read with awk over its report); the line now names them |
| a stall line while a pool tree held a repair | not replayed | the trees' holds over time are not in the log |

So 13 of the window's 71 waking lines (18%) would write no wake under T486's rules. The blank-heading change saves no wake
tonight - every blank heading had items - but each such wake now says what it owes, where it read `FOR THE SESSION:` and nothing.

## After

Not measurable from a builder's tree: the rules run once this lands and the runner and the wait are restarted on it. The
after-reading is the same method as T459 (`docs/records/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh`) over a window after the landing, filed as
its own task.

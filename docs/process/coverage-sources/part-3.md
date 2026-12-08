# Where the process reviewer's notes are kept, and how the coverage ledger's items were counted (479 T02) - part 3 of 3

Part 3 of [coverage-sources.md](../coverage-sources.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## Every matched line outside the notes and this feature's files (continued)

| file:line | recorded as |
|---|---|
| `specs/471-measurement-reporting-tools/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/471-measurement-reporting-tools/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/471-measurement-reporting-tools/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/472-measurement-trials-perf/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/472-measurement-trials-perf/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/472-measurement-trials-perf/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/473-disk-scratch-hygiene/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/473-disk-scratch-hygiene/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/473-disk-scratch-hygiene/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/474-docs-small-bugs/request.md:4` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/474-docs-small-bugs/request.md:9` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/474-docs-small-bugs/spec.md:21` | (e) the GM's passage of 2026-12-01 on feature size, its row in 467's request.md, or the session's restatement of it |
| `specs/476-step-11-shakedown/gm-review.jsonl:1` | RN-178 |
| `specs/477-lane-builder-followups/spec.md:123` | RN-180 |
| `specs/477-lane-builder-followups/spec.md:58` | RN-179 |
| `specs/477-lane-builder-followups/spec.md:61` | RN-179 |
| `specs/477-lane-builder-followups/spec.md:63` | RN-179 |
| `specs/477-lane-builder-followups/tasks-done.md:128` | RN-183 |
| `specs/477-lane-builder-followups/tasks-done.md:6` | RN-181 |
| `specs/477-lane-builder-followups/tasks-done.md:71` | RN-182 |
| `specs/478-rust-port-remainder/spec.md:59` | (f) where the notes are kept |
| `specs/478-rust-port-remainder/tasks.md:9` | (f) where the notes are kept |

Left out as (a), the notes' own lines matching the search: docs/process/reviewer-notes.md at
5, 79, 97, 106, 111, 125, 139, 153, 155, 157, 159, 163, 165, 182, 184, 186, 201, 216, 218, 233, 235, 237, 252, 268, 282, 298,
300, 313, 327, 342, 353, 374, 394, 396, 403, 421, 437, 450, 463, 476, 496, 514, 523, 537, 572, 633, 637, 660, 665, 721, 735,
737, 762, 789, 798, 822, 836, 850, 864, 880, 923, 936, 951, 977, 992, 1011, 1039, 1057, 1064, 1070, 1073, 1077, 1088, 1097,
1116, 1120, 1124, 1138, 1142, 1159, 1168, 1172, 1177, 1181, 1186, 1190, 1199, 1204, 1208, 1213, 1217, 1223, 1227, 1236, 1240,
1245, 1249, 1254, 1258, 1263, 1267, 1272, 1276, 1281, 1283, 1287, 1298, 1300, 1303, 1307, 1309, 1316, 1341.

Left out as (b), this feature's own files: `specs/479-process-idents/plan.md` at 1, 11, 27, 33, 47, 108, 140, 148, 169, 237,
314, 517; `specs/479-process-idents/request.md` at 3, 7, 21, 25, 28, 44, 75; `specs/479-process-idents/spec.md` at 1, 31, 38,
67, 92, 97, 243, 312, 320; `specs/479-process-idents/tasks.md` at 1, 17, 29.
Their `request.md`'s amendment 2 is the source of RN-184.

## The completeness counts (one line each)

```
grep -c 'SOURCE: GM NOTES -->$' docs/process/reviewer-notes.md                  # 94
grep -c 'END SOURCE -->$' docs/process/reviewer-notes.md                        # 94
grep -c '^<!-- item: RN-' docs/process/reviewer-notes.md                        # 101 = 94 + 7
jq -r .id docs/process/coverage.jsonl | sort -u | wc -l                         # 184 = 101 + 82 + 1, every id once
jq -r 'select(.status != "UNCOVERED") | .id' docs/process/coverage.jsonl | wc -l   # 0
```

# 502 T37: git's scans for untracked files, counted again after T21

Observed 2026-12-24 from 19:31 to 20:31 EST on the shared clone, one-minute load average 49 at its start and 62 at
its end, 52 trees seen under a scan. T21 landed on 2026-12-22 at 23:38 EST. The entry that rests on this file: `docs/process/audits/untracked-scan.md`. The hour before is
`docs/records/measurements/2026-12-22/502-t21-untracked-scan/results.md`.

## The hour, before and after

Method: T21's `sample.py 3600 <tsv>`, changed only to keep 20 commands above each scan in place of 8, the further ones in a sixth
field; then `count.py <tsv> <gate start> <gate end>`, in this directory. The minutes are each process's wall time added up, so they
overlap. Whether work waited on a scan was not measured. A scan shorter than 30 ms can be missed, as before.

T21's own `count.py` cannot be used on the new code: it drops every command holding `no-optional`, then only that measurement's own
calls, and `last-run.sh` has asked `git --no-optional-locks status` since T21. It would have left out 992 scans of this hour.

| kind | before: scans | before: process-minutes | after: scans | after: process-minutes | after: longest, s |
|---|---|---|---|---|---|
| `ls-files --others` | 860 | 624.6 | 163 | 0.2 | 0 |
| `status`, every untracked file named | 28 | 24.8 | 90 | 1.4 | 6 |
| `status`, other | 170 | 16.6 | 3,741 | 24.3 | 18 |
| all | 1,058 | 666.0 | 3,994 | 25.9 | 18 |

- All 163 `ls-files --others` were limited to named directories; none walked a whole tree. The hour before was not split so.
- `last-run.sh`: 666 scans and 497.8 minutes before; 990 scans and 4.9 minutes after, the longest 15 s (357 s before).
- Over all 3,994 the median was 0.23 s and the 99th percentile 2.67 s; three took over 10 s.
- Claude Code's own `git status` is now the largest asker: 1,460 scans, 8.9 minutes. T21's table had no row for it.
- Of the 3,741, 135 (1.0 minute) looked for no untracked file at all.

What this does not show: how much of the fall is T21's. The load was lower than in T21's hour (65 to 99), and how busy the disk was
then was not recorded. T21's own runs of `last-run.sh --state` on one tree, 43 to 84 s before and 2.6 to 5.6 s after, are the nearer
comparison. Nor does the hour show whether any check missed a new file.

## One gate run told apart

The correctness tier's run check-3904 (`make check-tier`, green, 9.0 minutes, 19:46:36 to 19:55:36 EST by the lane's log) fell
wholly inside the hour. Its scans are those started in that time in the tree `check` or under `make check-tier`:

- on the project's tree: 6 scans, under 0.1 process-minute, the longest 2 s;
- in its tests' own small repositories: 394, left out of every figure above.

It ran `rust-changed` and `builder-steps`. No develop-to-main gate was looked for, so none is counted here.

## Processes blocked on the disk

Method: `blocked.py <seconds>`, here, reads every process of the container about three times a second and counts those in state D;
the pressure is the kernel's `io full` total over the same time. It is not Host's `git-disk-wait.py`, which is in the host user's
home, closed to this container, and was not run. Host's figures of 2026-12-22 (`specs/502-lane-builder-followups-9/request.md`) stand
beside these for their size only.

| when, EST | seconds | processes fully stalled | git's share of blocked samples | of them `ls-files` | of them `status` |
|---|---|---|---|---|---|
| 2026-12-22 10:44, Host's script | 114 | 53% | about half (of the top 12 programs) | 336, in 12 runs | not given |
| 2026-12-24 19:33 | 114 | 9% | 284 of 1,351 | at most 7, not in the top 12 | 37 |
| 2026-12-24 19:43 | 90 | 4% | 54 of 509 | at most 1, not in the top 12 | 13 |
| 2026-12-24 20:04 | 95 | 12% | 201 of 1,957 | 61, in 4 runs, none with `--others` | 24 |

## Every asker

`count.py`'s table: scans, process-minutes, the longest in seconds.

| kind | asked by | scans | process-minutes | longest, s |
|---|---|---|---|---|
| status | Claude Code itself | 1448 | 8.9 | 11 |
| status | last-run.sh | 887 | 4.8 | 15 |
| status | a session's shell | 238 | 2.6 | 8 |
| status | l7r-gate record record-owed | 120 | 1.0 | 1 |
| status | l7r-gate land --file-staged | 76 | 0.9 | 18 |
| status, every file | l7r-gate land --hand-in | 28 | 0.8 | 6 |
| status, no untracked | l7r-gate lane watchdog | 65 | 0.7 | 6 |
| status | l7r-gate land --hand-in | 136 | 0.6 | 1 |
| status | l7r-gate record check-bundle | 77 | 0.5 | 3 |
| status | l7r-guard PreToolUse | 44 | 0.4 | 8 |
| status | l7r-gate record apply-edits | 35 | 0.4 | 3 |
| status | l7r-gate check process-idents | 76 | 0.4 | 1 |
| status, every file | l7r-gate builder-brief | 11 | 0.3 | 4 |
| status | l7r-gate check file-scale | 45 | 0.3 | 1 |
| status | l7r-rust test --reaching | 71 | 0.3 | 1 |
| status | l7r-gate lane --work | 24 | 0.2 | 1 |
| status | l7r-gate record check | 22 | 0.2 | 2 |
| status | l7r-gate page-session --work | 24 | 0.2 | 3 |
| status | l7r-gate check spec-lint | 40 | 0.2 | 2 |
| status | l7r-gate check md-size | 38 | 0.2 | 1 |
| status, every file | l7r-guard PreToolUse | 37 | 0.2 | 2 |
| status | l7r-rust test --crate | 16 | 0.1 | 2 |
| status | l7r-gate tick | 19 | 0.1 | 2 |
| status | a test on the tree | 6 | 0.1 | 2 |
| status, every file | l7r-gate.sh | 12 | 0.1 | 2 |
| status | l7r-gate check question-size | 12 | 0.1 | 2 |
| status | l7r-gate check needs | 12 | 0.1 | 2 |
| status | l7r-rust comments --base | 28 | 0.1 | 0 |
| status, no untracked | l7r-gate land --file-staged | 20 | 0.1 | 1 |
| ls-files --others, named paths | last-run.sh | 103 | 0.1 | 0 |
| status, no untracked | l7r-gate lane --work | 13 | 0.1 | 1 |
| status | l7r-rust format --changed | 20 | 0.1 | 1 |
| status | l7r-gate check comment-form | 28 | 0.1 | 0 |
| status | l7r-gate check house-style-delta | 13 | 0.1 | 1 |
| status | l7r-rust test --own | 8 | 0.1 | 1 |
| status | l7r-gate record modal-bundle | 13 | 0.1 | 1 |
| status, no untracked | l7r-guard PreToolUse | 28 | 0.1 | 0 |
| status | l7r-gate paperwork-tree drop | 6 | 0.0 | 1 |
| status | l7r-gate plan decide | 14 | 0.0 | 0 |
| status | l7r-rust cover --crate | 3 | 0.0 | 1 |
| ls-files --others, named paths | l7r-gate land --hand-in | 11 | 0.0 | 0 |
| ls-files --others, named paths | Claude Code itself | 12 | 0.0 | 0 |
| status, every file | a session's shell | 2 | 0.0 | 0 |
| status | l7r-gate land --file-pages | 2 | 0.0 | 0 |
| status | l7r-gate claims --root | 4 | 0.0 | 0 |
| status, no untracked | l7r-gate tick | 4 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate record check-bundle | 9 | 0.0 | 0 |
| status, no untracked | l7r-gate page-session --take | 4 | 0.0 | 0 |
| status | l7r-rust fn-length --base | 1 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate record record-owed | 6 | 0.0 | 0 |
| ls-files --others, named paths | l7r-rust format --changed | 1 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate check spec-lint | 4 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate check process-idents | 4 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate record apply-edits | 2 | 0.0 | 0 |
| status, no untracked | a session's shell | 1 | 0.0 | 0 |
| ls-files --others, named paths | l7r-rust comments --base | 2 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate plan decide | 1 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate check comment-form | 2 | 0.0 | 0 |
| ls-files --others, named paths | l7r-rust test --reaching | 2 | 0.0 | 0 |
| ls-files --others, named paths | l7r-rust test --crate | 1 | 0.0 | 0 |
| ls-files --others, named paths | a session's shell | 1 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate check md-size | 1 | 0.0 | 0 |
| ls-files --others, named paths | l7r-gate record check | 1 | 0.0 | 0 |

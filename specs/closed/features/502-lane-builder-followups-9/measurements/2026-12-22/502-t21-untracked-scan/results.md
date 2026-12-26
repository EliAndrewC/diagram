# 502 T21: git's scans for untracked files, counted and timed

Observed 2026-12-22 on the shared clone, load average 65 to 99, about 16 trees in use. The entry that rests on this file:
`docs/process/audits/untracked-scan.md`.

## An hour's scans, by the program that asked

Method: `sample.py 3600 <tsv>` reads every process each 30 ms, from 11:46 EST for 60.0 minutes, and writes each `git status` or
`ls-files --others` with its wall time and the commands above it; `count.py <tsv>` groups them. The minutes are each process's wall
time added up, so they overlap: they are not time lost end to end. Tests' own repositories and this measurement's own calls are left
out. A scan already running when the hour began or ended is counted in part. One shorter than 30 ms can be missed.

| kind | scans | process-minutes |
|---|---|---|
| `ls-files --others` | 860 | 624.6 |
| `status`, every untracked file named | 28 | 24.8 |
| `status`, other | 170 | 16.6 |

| kind | asked by | scans | process-minutes | longest, s |
|---|---|---|---|---|
| ls-files --others | last-run.sh | 666 | 497.8 | 357 |
| ls-files --others | l7r-gate land --hand-in | 22 | 29.5 | 337 |
| ls-files --others | l7r-gate check process-idents | 37 | 22.1 | 285 |
| status, every file | l7r-gate land --hand-in | 7 | 18.1 | 281 |
| ls-files --others | l7r-gate record check-bundle | 28 | 13.0 | 190 |
| ls-files --others | l7r-gate land --file-staged | 16 | 9.9 | 232 |
| status | a session's shell | 47 | 9.8 | 138 |
| ls-files --others | l7r-gate check spec-lint | 12 | 8.3 | 281 |
| ls-files --others | l7r-rust test --crate | 2 | 8.0 | 483 |
| ls-files --others | l7r-gate check file-scale | 15 | 5.7 | 124 |
| ls-files --others | l7r-gate check needs | 4 | 5.3 | 281 |
| ls-files --others | l7r-gate check md-size | 4 | 5.1 | 268 |
| ls-files --others | l7r-gate plan decide | 5 | 4.6 | 134 |
| status | l7r-guard PreToolUse | 90 | 4.4 | 51 |
| ls-files --others | l7r-rust test --reaching | 5 | 3.9 | 208 |
| ls-files --others | l7r-rust prewarm --since | 3 | 3.4 | 100 |
| status, every file | l7r-gate builder-brief | 3 | 3.3 | 102 |
| ls-files --others | a session's shell | 4 | 2.5 | 87 |
| status | l7r-gate page-session --work | 22 | 2.4 | 39 |
| ls-files --others | l7r-rust comments --base | 5 | 1.7 | 72 |
| status, every file | l7r-gate land --file-staged | 2 | 1.7 | 55 |
| ls-files --others | a test on the tree | 10 | 1.6 | 32 |
| status, every file | l7r-gate.sh | 13 | 1.5 | 15 |
| ls-files --others | l7r-gate check house-style-delta | 3 | 0.9 | 27 |
| ls-files --others | l7r-rust fn-length --base | 2 | 0.4 | 23 |
| ls-files --others | l7r-gate record check | 6 | 0.4 | 9 |
| ls-files --others | l7r-gate check question-size | 4 | 0.3 | 6 |
| status, every file | l7r-guard PreToolUse | 3 | 0.2 | 7 |
| ls-files --others | l7r-gate record record-owed | 1 | 0.2 | 13 |
| ls-files --others | l7r-gate check comment-form | 3 | 0.1 | 6 |
| ls-files --others | l7r-rust format --changed | 3 | 0.0 | 2 |
| status | l7r-gate lane --work | 1 | 0.0 | 2 |
| status | a test on the tree | 2 | 0.0 | 0 |
| status | l7r-rust test --crate | 2 | 0.0 | 0 |
| status | l7r-rust format --changed | 1 | 0.0 | 0 |
| status | l7r-gate land --file-staged | 3 | 0.0 | 0 |
| status | l7r-gate land --hand-in | 1 | 0.0 | 0 |
| status | l7r-rust comments --base | 1 | 0.0 | 0 |

By tree, over the hour's first 59.6 minutes, every scan made under that command (`last-run.sh`'s own included):

| command | tree | scans | process-minutes |
|---|---|---|---|
| `make builder-checks` | b4 | 99 | 82.3 |
| `make builder-checks` | b10 | 64 | 59.7 |
| `make builder-checks` | b1 | 69 | 59.5 |
| `make builder-checks` | b3 | 64 | 57.0 |
| a hand-in | b6 | 29 | 33.9 |
| a hand-in | light1 | 23 | 28.7 |
| a hand-in | b2 | 15 | 15.0 |
| a hand-in | b9 | 9 | 11.4 |

Not answered: the scans of one full gate run. None could be told apart in the sample.

## The two commands on trees not read lately

Method: `/usr/bin/time`, each tree asked by one command first. How cold a tree was could not be controlled, and the two groups are
different trees, so this shows the size of the difference and not a ratio.

| first asked by | seconds, by tree |
|---|---|
| `ls-files --others --exclude-standard` | light1 25.86, light3 36.32, light5 86.15, pages2 90.75, b7 58.59, review 57.90 |
| `status --untracked-files=normal` | light4 3.80, light6 4.35, pages3 1.20, b11 1.03, land 11.36 |

Asked second, after `status` had read the tree, `ls-files` took 212.79 s on pages3 and 5.83 s on b11, but 0.35 on light4 and 0.12
on light6. All five indexes looked at held git's untracked cache. Of 16 trees whose directories opened by `status` were counted, 9
opened none and the most was 113, of about 3,000 tracked directories.

## `last-run.sh --state`, before and after

Method: three runs each on tree b5, the old script's first. The old ran first, so some of the difference may be a warmer tree.

| script | seconds | key |
|---|---|---|
| before | 43.1, 76.8, 84.3 | the same in all six |
| after | 2.6, 5.6, 5.3 | |

The count after the landing is not taken here: it needs an hour in which every tree runs the new code.

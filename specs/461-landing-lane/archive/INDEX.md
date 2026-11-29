# 461-landing-lane - its finished records, in parts

Load this file when: you need a finished (ticked) task of feature 461 - its archived plan section, or its task line and verify
note - or you are about to open, read or grep this feature's plan-done.md or tasks-done.md, which stand here in parts.

WHY: these records grew to megabytes (451's plan-done.md 3.6 MB, its tasks-done.md 0.6 MB); a session that read or grepped one whole
spent its context on it (the GM 2026-11-27; 451 T536, T537). `make archive-split` cut them, in their own order, into parts of about
65536 bytes (a task larger than that alone in its part); a part's name is its sequence and its lowest and highest id, and the ranges overlap, so find a task by index.json.

## How to find one task

- Its plan section: `make plan-section F=461 T=T<n>` - it opens only the part that holds the task.
- Its part by hand: `index.json` here maps each task to its part(s) (`tasks` -> the record -> `T<n>`); read that part alone.
- A task archived since the last fold is in the flat plan-done.md or tasks-done.md beside this directory (the tail; a tick folds it
  in).

## Do not

- Read every part, `cat archive/*`, or Read a part when one task's section is all you need (`make plan-section`).
- Grep this directory or the feature directory broadly: a common word matches thousands of lines. Grep with `-l` or `-c` first,
  then read the one part it names.
- Read the feature's plan-review.json whole, or its parts here: `make archive-split` keeps its live entries flat (451's stood at
  5.0 MB) and moves a closed task's verdicts and rounds to `plan-review/` parts, `index.json` naming each task's (462 T545).
  `make plan-section` and `make plan-delta` read it for you.

## The parts

| record | part | bytes |
|---|---|---|
| plan-done.md | `plan-done/001-T02-T42.md` | 62937 |
| plan-done.md | `plan-done/002-T08-T48.md` | 64430 |
| plan-done.md | `plan-done/003-T14-T21.md` | 62377 |
| plan-done.md | `plan-done/004-T32-T60.md` | 65029 |
| plan-done.md | `plan-done/005-T11-T73.md` | 63852 |
| plan-done.md | `plan-done/006-T26-T84.md` | 64712 |
| plan-done.md | `plan-done/007-T23-T93.md` | 60396 |
| plan-done.md | `plan-done/008-T36-T122.md` | 64591 |
| plan-done.md | `plan-done/009-T77-T125.md` | 54068 |
| plan-done.md | `plan-done/010-T126-T126.md` | 64257 |
| plan-done.md | `plan-done/011-T101-T147.md` | 54907 |
| plan-done.md | `plan-done/012-T35-T153.md` | 60517 |
| plan-done.md | `plan-done/013-T120-T152.md` | 46821 |
| tasks-done.md | `tasks-done/001-T01-T59.md` | 65614 |
| tasks-done.md | `tasks-done/002-T60-T152.md` | 64153 |
| tasks-done.md | `tasks-done/003-T153-T173.md` | 7172 |
| tasks-done.md | `tasks-done/004-T135-T172.md` | 7847 |
| tasks-done.md | `tasks-done/005-T136-T136.md` | 2133 |
| tasks-done.md | `tasks-done/006-T137-T137.md` | 1426 |
| tasks-done.md | `tasks-done/007-T150-T150.md` | 1221 |
| tasks-done.md | `tasks-done/008-T160-T160.md` | 1014 |
| tasks-done.md | `tasks-done/009-T164-T164.md` | 1183 |
| tasks-done.md | `tasks-done/010-T166-T166.md` | 1382 |
| tasks-done.md | `tasks-done/011-T175-T175.md` | 793 |
| tasks-done.md | `tasks-done/012-T176-T176.md` | 873 |
| tasks-done.md | `tasks-done/013-T178-T178.md` | 1187 |
| tasks-done.md | `tasks-done/014-T179-T179.md` | 980 |
| tasks-done.md | `tasks-done/015-T180-T180.md` | 871 |
| tasks-done.md | `tasks-done/016-T181-T181.md` | 799 |
| tasks-done.md | `tasks-done/017-T182-T182.md` | 1552 |
| tasks-done.md | `tasks-done/018-T188-T188.md` | 1448 |
| tasks-done.md | `tasks-done/019-T163-T190.md` | 6887 |
| tasks-done.md | `tasks-done/020-T167-T167.md` | 6278 |
| tasks-done.md | `tasks-done/021-T157-T157.md` | 924 |
| tasks-done.md | `tasks-done/022-T189-T189.md` | 1192 |
| plan-review.json | `plan-review/001-T02-T11.json` | 62959 |
| plan-review.json | `plan-review/002-T12-T14.json` | 39060 |
| plan-review.json | `plan-review/003-T15-T19.json` | 65333 |
| plan-review.json | `plan-review/004-T20-T24.json` | 61526 |
| plan-review.json | `plan-review/005-T25-T34.json` | 43716 |
| plan-review.json | `plan-review/006-T35-T42.json` | 58553 |
| plan-review.json | `plan-review/007-T43-T53.json` | 64404 |
| plan-review.json | `plan-review/008-T54-T67.json` | 57497 |
| plan-review.json | `plan-review/009-T68-T78.json` | 51260 |
| plan-review.json | `plan-review/010-T79-T79.json` | 48548 |
| plan-review.json | `plan-review/011-T81-T81.json` | 47719 |
| plan-review.json | `plan-review/012-T82-T94.json` | 55577 |
| plan-review.json | `plan-review/013-T95-T104.json` | 63780 |
| plan-review.json | `plan-review/014-T107-T113.json` | 62026 |
| plan-review.json | `plan-review/015-T120-T125.json` | 52195 |
| plan-review.json | `plan-review/016-T126-T130.json` | 62144 |
| plan-review.json | `plan-review/017-T143-T149.json` | 64920 |
| plan-review.json | `plan-review/018-T151-T152.json` | 53734 |
| plan-review.json | `plan-review/019-T153-T153.json` | 21068 |

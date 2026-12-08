# 481-guard-process-idents - its finished records, in parts

Load this file when: you need a finished (ticked) task of feature 481 - its archived plan section, or its task line and verify
note - or you are about to open, read or grep this feature's plan-done.md or tasks-done.md, which stand here in parts.

WHY: these records grew to megabytes (451's plan-done.md 3.6 MB, its tasks-done.md 0.6 MB); a session that read or grepped one whole
spent its context on it (the GM 2026-11-27; 451 T536, T537). `make archive-split` cut them, in their own order, into parts of about
65536 bytes (a task larger than that alone in its part); a part's name is its sequence and its lowest and highest id, and the ranges overlap, so find a task by index.json.

## How to find one task

- Its plan section: `make plan-section F=481 T=T<n>` - it opens only the part that holds the task.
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
| plan-done.md | `plan-done/001-T01-T11.md` | 33513 |
| plan-done.md | `plan-done/002-T07-T07.md` | 3610 |
| plan-done.md | `plan-done/003-T06-T06.md` | 3915 |
| plan-done.md | `plan-done/004-T20-T20.md` | 2596 |
| plan-done.md | `plan-done/005-T08-T08.md` | 3610 |
| plan-done.md | `plan-done/006-T09-T09.md` | 3610 |
| plan-done.md | `plan-done/007-T10-T10.md` | 3699 |
| plan-done.md | `plan-done/008-T12-T12.md` | 3610 |
| plan-done.md | `plan-done/009-T13-T13.md` | 3610 |
| plan-done.md | `plan-done/010-T14-T14.md` | 3760 |
| plan-done.md | `plan-done/011-T16-T16.md` | 3168 |
| plan-done.md | `plan-done/012-T15-T15.md` | 3145 |
| plan-done.md | `plan-done/013-T17-T17.md` | 3074 |
| plan-done.md | `plan-done/014-T26-T26.md` | 2597 |
| plan-done.md | `plan-done/015-T23-T23.md` | 2597 |
| plan-done.md | `plan-done/016-T21-T21.md` | 2597 |
| plan-done.md | `plan-done/017-T24-T24.md` | 2597 |
| plan-done.md | `plan-done/018-T25-T25.md` | 2686 |
| plan-done.md | `plan-done/019-T27-T27.md` | 2597 |
| plan-done.md | `plan-done/020-T18-T18.md` | 43896 |
| tasks-done.md | `tasks-done/001-T01-T19.md` | 7821 |
| tasks-done.md | `tasks-done/002-T07-T07.md` | 835 |
| tasks-done.md | `tasks-done/003-T06-T06.md` | 649 |
| tasks-done.md | `tasks-done/004-T20-T20.md` | 1292 |
| tasks-done.md | `tasks-done/005-T08-T08.md` | 1182 |
| tasks-done.md | `tasks-done/006-T09-T09.md` | 1304 |
| tasks-done.md | `tasks-done/007-T10-T10.md` | 1376 |
| tasks-done.md | `tasks-done/008-T12-T12.md` | 1254 |
| tasks-done.md | `tasks-done/009-T13-T13.md` | 823 |
| tasks-done.md | `tasks-done/010-T14-T14.md` | 855 |
| tasks-done.md | `tasks-done/011-T16-T16.md` | 739 |
| tasks-done.md | `tasks-done/012-T15-T15.md` | 781 |
| tasks-done.md | `tasks-done/013-T17-T17.md` | 1970 |
| tasks-done.md | `tasks-done/014-T26-T26.md` | 2093 |
| tasks-done.md | `tasks-done/015-T23-T23.md` | 2738 |
| tasks-done.md | `tasks-done/016-T21-T21.md` | 2361 |
| tasks-done.md | `tasks-done/017-T24-T24.md` | 2824 |
| tasks-done.md | `tasks-done/018-T25-T25.md` | 2209 |
| tasks-done.md | `tasks-done/019-T27-T27.md` | 903 |
| tasks-done.md | `tasks-done/020-T07a-T22.md` | 2973 |

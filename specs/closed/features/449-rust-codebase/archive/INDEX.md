# 449-rust-codebase - its finished records, in parts

Load this file when: you need a finished (ticked) task of feature 449 - its archived plan section, or its task line and verify
note - or you are about to open, read or grep this feature's plan-done.md or tasks-done.md, which stand here in parts.

WHY: these records grew to megabytes (451's plan-done.md 3.6 MB, its tasks-done.md 0.6 MB); a session that read or grepped one whole
spent its context on it (the GM 2026-11-27; 451 T536, T537). `make archive-split` cut them, in their own order, into parts of about
65536 bytes (a task larger than that alone in its part); a part's name is its sequence and its lowest and highest id, and the ranges overlap, so find a task by index.json.

## How to find one task

- Its plan section: `make plan-section F=449 T=T<n>` - it opens only the part that holds the task.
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
| plan-done.md | `plan-done/001-T001-T033.md` | 65434 |
| plan-done.md | `plan-done/002-T006-T054.md` | 60570 |
| plan-done.md | `plan-done/003-T050-T75.md` | 63671 |
| plan-done.md | `plan-done/004-T011-T86.md` | 56573 |
| plan-done.md | `plan-done/005-T82-T94.md` | 62137 |
| plan-done.md | `plan-done/006-T93-T107.md` | 63092 |
| plan-done.md | `plan-done/007-T83-T116.md` | 65462 |
| plan-done.md | `plan-done/008-T91-T126.md` | 62697 |
| plan-done.md | `plan-done/009-T90-T141.md` | 65629 |
| plan-done.md | `plan-done/010-T85-T146.md` | 64947 |
| plan-done.md | `plan-done/011-T138-T168.md` | 63828 |
| plan-done.md | `plan-done/012-T150-T181.md` | 64135 |
| plan-done.md | `plan-done/013-T182-T188.md` | 60131 |
| plan-done.md | `plan-done/014-T189-T192.md` | 58944 |
| plan-done.md | `plan-done/015-T185-T196.md` | 54352 |
| plan-done.md | `plan-done/016-T187-T207.md` | 64522 |
| plan-done.md | `plan-done/017-T152-T229.md` | 61274 |
| plan-done.md | `plan-done/018-T215-T237.md` | 65340 |
| plan-done.md | `plan-done/019-T162-T242.md` | 62132 |
| plan-done.md | `plan-done/020-T122-T203.md` | 60758 |
| plan-done.md | `plan-done/021-T216-T249.md` | 48040 |
| plan-done.md | `plan-done/022-T250-T271.md` | 63898 |
| plan-done.md | `plan-done/023-T252-T288.md` | 59706 |
| plan-done.md | `plan-done/024-T260-T326.md` | 59401 |
| plan-done.md | `plan-done/025-T317-T350.md` | 50014 |
| plan-done.md | `plan-done/026-T342-T379.md` | 63882 |
| plan-done.md | `plan-done/027-T371-T402.md` | 59855 |
| plan-done.md | `plan-done/028-T378-T421.md` | 60498 |
| plan-done.md | `plan-done/029-T418-T424.md` | 64293 |
| plan-done.md | `plan-done/030-T426-T430.md` | 49919 |
| plan-done.md | `plan-done/031-T374-T435.md` | 65361 |
| plan-done.md | `plan-done/032-T158-T439.md` | 61010 |
| plan-done.md | `plan-done/033-T061-T417.md` | 60489 |
| tasks-done.md | `tasks-done/001-T001-T147.md` | 65294 |
| tasks-done.md | `tasks-done/002-T148-T221.md` | 65446 |
| tasks-done.md | `tasks-done/003-T222-T288.md` | 64876 |
| tasks-done.md | `tasks-done/004-T289-T358.md` | 65496 |
| tasks-done.md | `tasks-done/005-T359-T424.md` | 63751 |
| tasks-done.md | `tasks-done/006-T425-T439.md` | 18516 |

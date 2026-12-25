# 464-develop-to-main-tier - its finished records, in parts

Load this file when: you need a finished (ticked) task of feature 464 - its archived plan section, or its task line and verify
note - or you are about to open, read or grep this feature's plan-done.md or tasks-done.md, which stand here in parts.

WHY: these records grew to megabytes (451's plan-done.md 3.6 MB, its tasks-done.md 0.6 MB); a session that read or grepped one whole
spent its context on it (the GM 2026-11-27; 451 T536, T537). `make archive-split` cut them, in their own order, into parts of about
65536 bytes (a task larger than that alone in its part); a part's name is its sequence and its lowest and highest id, and the ranges overlap, so find a task by index.json.

## How to find one task

- Its plan section: `make plan-section F=464 T=T<n>` - it opens only the part that holds the task.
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
| plan-done.md | `plan-done/001-T07-T50.md` | 64318 |
| plan-done.md | `plan-done/002-T51-T83.md` | 65138 |
| plan-done.md | `plan-done/003-T84-T117.md` | 65164 |
| plan-done.md | `plan-done/004-T118-T138.md` | 37916 |
| plan-done.md | `plan-done/005-T153-T153.md` | 2281 |
| plan-done.md | `plan-done/006-T143-T143.md` | 2281 |
| plan-done.md | `plan-done/007-T139-T139.md` | 2282 |
| plan-done.md | `plan-done/008-T144-T144.md` | 2281 |
| plan-done.md | `plan-done/009-T141-T141.md` | 2281 |
| plan-done.md | `plan-done/010-T142-T142.md` | 2464 |
| plan-done.md | `plan-done/011-T145-T145.md` | 2281 |
| plan-done.md | `plan-done/012-T146-T146.md` | 2282 |
| plan-done.md | `plan-done/013-T156-T156.md` | 2282 |
| plan-done.md | `plan-done/014-T157-T157.md` | 2281 |
| plan-done.md | `plan-done/015-T155-T155.md` | 2464 |
| plan-done.md | `plan-done/016-T158-T158.md` | 2282 |
| plan-done.md | `plan-done/017-T147-T147.md` | 2283 |
| plan-done.md | `plan-done/018-T150-T150.md` | 2282 |
| plan-done.md | `plan-done/019-T152-T152.md` | 2372 |
| plan-done.md | `plan-done/020-T154-T154.md` | 2373 |
| plan-done.md | `plan-done/021-T159-T159.md` | 2282 |
| plan-done.md | `plan-done/022-T160-T160.md` | 2282 |
| plan-done.md | `plan-done/023-T161-T161.md` | 2281 |
| plan-done.md | `plan-done/024-T162-T162.md` | 2282 |
| plan-done.md | `plan-done/025-T175-T175.md` | 2281 |
| plan-done.md | `plan-done/026-T172-T172.md` | 2282 |
| plan-done.md | `plan-done/027-T173-T173.md` | 2373 |
| plan-done.md | `plan-done/028-T163-T163.md` | 2282 |
| plan-done.md | `plan-done/029-T166-T166.md` | 2282 |
| plan-done.md | `plan-done/030-T167-T167.md` | 2282 |
| plan-done.md | `plan-done/031-T168-T168.md` | 2282 |
| plan-done.md | `plan-done/034-T124-T124.md` | 2372 |
| plan-done.md | `plan-done/035-T171-T171.md` | 2464 |
| plan-done.md | `plan-done/034-T169-T169.md` | 2282 |
| plan-done.md | `plan-done/035-T170-T170.md` | 2375 |
| plan-done.md | `plan-done/036-T71-T71.md` | 2459 |
| plan-done.md | `plan-done/037-T130-T130.md` | 3647 |
| plan-done.md | `plan-done/038-T177-T177.md` | 2281 |
| plan-done.md | `plan-done/039-T178-T178.md` | 2281 |
| plan-done.md | `plan-done/040-T180-T180.md` | 2601 |
| tasks-done.md | `tasks-done/001-T01-T21.md` | 64316 |
| tasks-done.md | `tasks-done/002-T22-T43.md` | 64222 |
| tasks-done.md | `tasks-done/003-T44-T125.md` | 64901 |
| tasks-done.md | `tasks-done/004-T126-T140.md` | 8256 |
| tasks-done.md | `tasks-done/005-T148-T153.md` | 2341 |
| tasks-done.md | `tasks-done/006-T143-T151.md` | 2403 |
| tasks-done.md | `tasks-done/007-T139-T139.md` | 931 |
| tasks-done.md | `tasks-done/008-T144-T144.md` | 1214 |
| tasks-done.md | `tasks-done/009-T141-T141.md` | 937 |
| tasks-done.md | `tasks-done/010-T142-T142.md` | 768 |
| tasks-done.md | `tasks-done/011-T145-T145.md` | 1817 |
| tasks-done.md | `tasks-done/012-T146-T146.md` | 1047 |
| tasks-done.md | `tasks-done/013-T156-T156.md` | 670 |
| tasks-done.md | `tasks-done/014-T157-T157.md` | 914 |
| tasks-done.md | `tasks-done/015-T155-T155.md` | 743 |
| tasks-done.md | `tasks-done/016-T158-T158.md` | 1179 |
| tasks-done.md | `tasks-done/017-T147-T147.md` | 728 |
| tasks-done.md | `tasks-done/018-T150-T150.md` | 692 |
| tasks-done.md | `tasks-done/019-T152-T152.md` | 740 |
| tasks-done.md | `tasks-done/020-T154-T154.md` | 524 |
| tasks-done.md | `tasks-done/021-T159-T159.md` | 948 |
| tasks-done.md | `tasks-done/022-T160-T160.md` | 762 |
| tasks-done.md | `tasks-done/023-T161-T161.md` | 802 |
| tasks-done.md | `tasks-done/024-T162-T162.md` | 747 |
| tasks-done.md | `tasks-done/025-T175-T175.md` | 952 |
| tasks-done.md | `tasks-done/026-T172-T172.md` | 654 |
| tasks-done.md | `tasks-done/027-T173-T173.md` | 790 |
| tasks-done.md | `tasks-done/028-T163-T163.md` | 791 |
| tasks-done.md | `tasks-done/029-T166-T166.md` | 1126 |
| tasks-done.md | `tasks-done/030-T167-T167.md` | 988 |
| tasks-done.md | `tasks-done/031-T168-T168.md` | 1889 |
| tasks-done.md | `tasks-done/034-T124-T124.md` | 854 |
| tasks-done.md | `tasks-done/035-T171-T171.md` | 605 |
| tasks-done.md | `tasks-done/034-T169-T176.md` | 2596 |
| tasks-done.md | `tasks-done/035-T170-T170.md` | 1307 |
| tasks-done.md | `tasks-done/036-T71-T71.md` | 646 |
| tasks-done.md | `tasks-done/037-T130-T130.md` | 717 |
| tasks-done.md | `tasks-done/038-T177-T177.md` | 1241 |
| tasks-done.md | `tasks-done/039-T178-T178.md` | 1155 |
| tasks-done.md | `tasks-done/040-T179-T180.md` | 1795 |

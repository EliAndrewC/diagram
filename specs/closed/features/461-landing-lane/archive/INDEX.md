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
| plan-done.md | `plan-done/014-T83-T83.md` | 2628 |
| plan-done.md | `plan-done/015-T100-T100.md` | 2366 |
| plan-done.md | `plan-done/016-T123-T123.md` | 2549 |
| plan-done.md | `plan-done/017-T127-T127.md` | 2550 |
| plan-done.md | `plan-done/018-T80-T80.md` | 2449 |
| plan-done.md | `plan-done/019-T91-T91.md` | 2452 |
| plan-done.md | `plan-done/020-T01-T155.md` | 65202 |
| plan-done.md | `plan-done/021-T128-T176.md` | 64791 |
| plan-done.md | `plan-done/022-T177-T214.md` | 64207 |
| plan-done.md | `plan-done/023-T215-T244.md` | 54702 |
| plan-done.md | `plan-done/024-T245-T245.md` | 2274 |
| plan-done.md | `plan-done/025-T247-T247.md` | 2364 |
| plan-done.md | `plan-done/026-T243-T243.md` | 2455 |
| plan-done.md | `plan-done/027-T249-T249.md` | 2274 |
| plan-done.md | `plan-done/028-T252-T252.md` | 3284 |
| plan-done.md | `plan-done/029-T255-T255.md` | 2048 |
| plan-done.md | `plan-done/030-T258-T258.md` | 499 |
| plan-done.md | `plan-done/031-T250-T250.md` | 273 |
| plan-done.md | `plan-done/032-T257-T257.md` | 2273 |
| plan-done.md | `plan-done/033-T254-T254.md` | 2365 |
| plan-done.md | `plan-done/034-T259-T259.md` | 2273 |
| plan-done.md | `plan-done/035-T261-T261.md` | 2273 |
| plan-done.md | `plan-done/036-T262-T262.md` | 2274 |
| plan-done.md | `plan-done/037-T263-T263.md` | 2274 |
| plan-done.md | `plan-done/038-T264-T264.md` | 2273 |
| plan-done.md | `plan-done/039-T253-T253.md` | 3284 |
| plan-done.md | `plan-done/040-T260-T260.md` | 2273 |
| plan-done.md | `plan-done/041-T265-T265.md` | 2273 |
| plan-done.md | `plan-done/042-T242-T242.md` | 2457 |
| plan-done.md | `plan-done/043-T256-T256.md` | 2456 |
| plan-done.md | `plan-done/044-T236-T236.md` | 2455 |
| plan-done.md | `plan-done/045-T248-T248.md` | 2456 |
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
| tasks-done.md | `tasks-done/023-T30-T206.md` | 5091 |
| tasks-done.md | `tasks-done/024-T31-T31.md` | 1113 |
| tasks-done.md | `tasks-done/025-T83-T83.md` | 757 |
| tasks-done.md | `tasks-done/026-T97-T97.md` | 952 |
| tasks-done.md | `tasks-done/027-T100-T100.md` | 1022 |
| tasks-done.md | `tasks-done/028-T102-T102.md` | 937 |
| tasks-done.md | `tasks-done/029-T111-T111.md` | 750 |
| tasks-done.md | `tasks-done/030-T114-T114.md` | 831 |
| tasks-done.md | `tasks-done/031-T117-T117.md` | 1168 |
| tasks-done.md | `tasks-done/032-T123-T123.md` | 1683 |
| tasks-done.md | `tasks-done/033-T127-T127.md` | 908 |
| tasks-done.md | `tasks-done/034-T128-T128.md` | 992 |
| tasks-done.md | `tasks-done/035-T148-T148.md` | 760 |
| tasks-done.md | `tasks-done/036-T156-T156.md` | 1728 |
| tasks-done.md | `tasks-done/037-T161-T161.md` | 948 |
| tasks-done.md | `tasks-done/038-T162-T162.md` | 921 |
| tasks-done.md | `tasks-done/039-T165-T165.md` | 1837 |
| tasks-done.md | `tasks-done/040-T168-T168.md` | 1345 |
| tasks-done.md | `tasks-done/041-T174-T174.md` | 980 |
| tasks-done.md | `tasks-done/042-T177-T177.md` | 1479 |
| tasks-done.md | `tasks-done/043-T184-T184.md` | 1221 |
| tasks-done.md | `tasks-done/044-T185-T185.md` | 756 |
| tasks-done.md | `tasks-done/045-T187-T187.md` | 1165 |
| tasks-done.md | `tasks-done/046-T205-T208.md` | 1208 |
| tasks-done.md | `tasks-done/047-T80-T80.md` | 662 |
| tasks-done.md | `tasks-done/048-T115-T115.md` | 707 |
| tasks-done.md | `tasks-done/049-T116-T116.md` | 671 |
| tasks-done.md | `tasks-done/050-T183-T183.md` | 469 |
| tasks-done.md | `tasks-done/051-T186-T186.md` | 764 |
| tasks-done.md | `tasks-done/052-T210-T212.md` | 1690 |
| tasks-done.md | `tasks-done/053-T211-T211.md` | 708 |
| tasks-done.md | `tasks-done/054-T214-T214.md` | 736 |
| tasks-done.md | `tasks-done/055-T215-T215.md` | 739 |
| tasks-done.md | `tasks-done/056-T216-T216.md` | 767 |
| tasks-done.md | `tasks-done/057-T217-T217.md` | 739 |
| tasks-done.md | `tasks-done/058-T218-T218.md` | 834 |
| tasks-done.md | `tasks-done/059-T219-T219.md` | 882 |
| tasks-done.md | `tasks-done/060-T159-T159.md` | 2881 |
| tasks-done.md | `tasks-done/061-T220-T220.md` | 1176 |
| tasks-done.md | `tasks-done/062-T221-T221.md` | 1017 |
| tasks-done.md | `tasks-done/063-T91-T91.md` | 858 |
| tasks-done.md | `tasks-done/064-T99-T99.md` | 768 |
| tasks-done.md | `tasks-done/065-T105-T105.md` | 651 |
| tasks-done.md | `tasks-done/066-T106-T106.md` | 832 |
| tasks-done.md | `tasks-done/067-T112-T112.md` | 588 |
| tasks-done.md | `tasks-done/068-T119-T119.md` | 523 |
| tasks-done.md | `tasks-done/069-T154-T154.md` | 846 |
| tasks-done.md | `tasks-done/070-T158-T158.md` | 1016 |
| tasks-done.md | `tasks-done/071-T207-T207.md` | 1192 |
| tasks-done.md | `tasks-done/072-T213-T213.md` | 934 |
| tasks-done.md | `tasks-done/073-T228-T228.md` | 1109 |
| tasks-done.md | `tasks-done/074-T225-T225.md` | 1251 |
| tasks-done.md | `tasks-done/075-T231-T231.md` | 1406 |
| tasks-done.md | `tasks-done/076-T230-T230.md` | 1909 |
| tasks-done.md | `tasks-done/077-T192-T192.md` | 765 |
| tasks-done.md | `tasks-done/078-T232-T232.md` | 883 |
| tasks-done.md | `tasks-done/079-T222-T222.md` | 751 |
| tasks-done.md | `tasks-done/080-T223-T223.md` | 751 |
| tasks-done.md | `tasks-done/081-T227-T227.md` | 725 |
| tasks-done.md | `tasks-done/082-T194-T194.md` | 893 |
| tasks-done.md | `tasks-done/083-T199-T199.md` | 973 |
| tasks-done.md | `tasks-done/084-T233-T233.md` | 897 |
| tasks-done.md | `tasks-done/085-T235-T235.md` | 808 |
| tasks-done.md | `tasks-done/086-T224-T224.md` | 1007 |
| tasks-done.md | `tasks-done/087-T229-T229.md` | 1007 |
| tasks-done.md | `tasks-done/088-T209-T209.md` | 778 |
| tasks-done.md | `tasks-done/089-T196-T196.md` | 962 |
| tasks-done.md | `tasks-done/090-T234-T234.md` | 624 |
| tasks-done.md | `tasks-done/091-T200-T200.md` | 813 |
| tasks-done.md | `tasks-done/092-T237-T237.md` | 913 |
| tasks-done.md | `tasks-done/093-T240-T240.md` | 734 |
| tasks-done.md | `tasks-done/094-T193-T193.md` | 835 |
| tasks-done.md | `tasks-done/095-T92-T92.md` | 758 |
| tasks-done.md | `tasks-done/096-T226-T226.md` | 464 |
| tasks-done.md | `tasks-done/097-T238-T238.md` | 977 |
| tasks-done.md | `tasks-done/098-T241-T241.md` | 718 |
| tasks-done.md | `tasks-done/099-T201-T201.md` | 849 |
| tasks-done.md | `tasks-done/100-T203-T203.md` | 1098 |
| tasks-done.md | `tasks-done/101-T191-T191.md` | 791 |
| tasks-done.md | `tasks-done/102-T198-T198.md` | 959 |
| tasks-done.md | `tasks-done/103-T202-T202.md` | 858 |
| tasks-done.md | `tasks-done/104-T244-T244.md` | 947 |
| tasks-done.md | `tasks-done/105-T246-T246.md` | 742 |
| tasks-done.md | `tasks-done/106-T245-T245.md` | 1033 |
| tasks-done.md | `tasks-done/107-T247-T247.md` | 690 |
| tasks-done.md | `tasks-done/108-T243-T243.md` | 1001 |
| tasks-done.md | `tasks-done/109-T249-T249.md` | 1538 |
| tasks-done.md | `tasks-done/110-T252-T252.md` | 1068 |
| tasks-done.md | `tasks-done/111-T255-T255.md` | 1297 |
| tasks-done.md | `tasks-done/112-T258-T258.md` | 837 |
| tasks-done.md | `tasks-done/113-T250-T250.md` | 768 |
| tasks-done.md | `tasks-done/114-T257-T257.md` | 1114 |
| tasks-done.md | `tasks-done/115-T254-T254.md` | 728 |
| tasks-done.md | `tasks-done/116-T259-T259.md` | 816 |
| tasks-done.md | `tasks-done/117-T261-T261.md` | 822 |
| tasks-done.md | `tasks-done/118-T262-T262.md` | 821 |
| tasks-done.md | `tasks-done/119-T263-T263.md` | 872 |
| tasks-done.md | `tasks-done/120-T264-T264.md` | 592 |
| tasks-done.md | `tasks-done/121-T251-T253.md` | 2400 |
| tasks-done.md | `tasks-done/122-T260-T260.md` | 771 |
| tasks-done.md | `tasks-done/123-T265-T265.md` | 861 |
| tasks-done.md | `tasks-done/124-T242-T242.md` | 954 |
| tasks-done.md | `tasks-done/125-T256-T256.md` | 1149 |
| tasks-done.md | `tasks-done/126-T236-T236.md` | 458 |
| tasks-done.md | `tasks-done/127-T248-T248.md` | 701 |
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
| plan-review.json | `plan-review/020-T01-T120.json` | 65026 |
| plan-review.json | `plan-review/021-T123-T155.json` | 19894 |

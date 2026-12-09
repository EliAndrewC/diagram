# 484-docs-dev-cleanup - its finished records, in parts

Load this file when: you need a finished (ticked) task of feature 484 - its archived plan section, or its task line and verify
note - or you are about to open, read or grep this feature's plan-done.md or tasks-done.md, which stand here in parts.

WHY: these records grew to megabytes (451's plan-done.md 3.6 MB, its tasks-done.md 0.6 MB); a session that read or grepped one whole
spent its context on it (the GM 2026-11-27; 451 T536, T537). `make archive-split` cut them, in their own order, into parts of about
20000 bytes at most (a task larger than that cut into parts of its own, each named for it); a part's name is its sequence and its lowest and highest id, and the ranges overlap, so find a task by index.json.

## How to find one task

- Its plan section: `make plan-section F=484 T=T<n>` - it opens only the part that holds the task.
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

One row a record, not a part: `index.json` lists every part (477 T214).

| record | parts | bytes | first | last |
|---|---|---|---|---|
| plan-done.md | 19 | 121721 | `plan-done/001-T01-T18.md` | `plan-done/019-T58-T58.md` |
| tasks-done.md | 17 | 36851 | `tasks-done/001-T01-T38.md` | `tasks-done/017-T58-T58.md` |
| plan-review.json | 1 | 2662 | `plan-review/001-T01-T05.json` | `plan-review/001-T01-T05.json` |

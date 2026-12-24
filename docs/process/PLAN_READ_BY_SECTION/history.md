## 2026-11-27: finished records cut into parts (451 T537)

- **Weighed**: leaving the records whole, against cutting them for the sessions that come back to them, as the GM asked (451 T537;
  his words in 451's `request.md`, under that task). For the cut: a fixed range of ids against a bound on bytes, and the order of
  the ids against the record's own.
- **Rejected**: ranges of ten ids, which ran to 152 KB against a 60 KB median on 451's `plan-done.md`; and sorting by id, which
  printed T352's bundle heading after its part B headings.
- **Taken**: `records_cut`, at 65,536 bytes a part then, with `part_by_index` and `note_for_reader`. On a copy of 451, one finished
  task's section read 56,874 bytes where the flat file cost 3,661,843.
- **Reopens**: a reader of one task that needs more than its own parts.

## 2026-11-27: one command for one task's plan sections (451 T501)

- **Weighed**: builders finding their sections by grep and sed over the whole plan, against a command that prints them. Over two
  days the plan text in 114 builders' tool results came to 3.68 MB, 14.7% of all they read, an upper bound.
- **Taken**: `make plan-section`, the plan's route in `part_by_index`.
- **Reopens**: builders' plan text back above 14.7% of their tool results over the last 100 landed tasks, a GUESS at the line.

## 2026-11-27: the review record's closed entries (462 T545)

- **Weighed**: cutting `plan-review.json` with the other two records, against leaving it whole, against moving its closed tasks'
  entries alone. 451 T537 had left it out as a live record; the round arbiter accepted the move to 462 T545
  (`ask:451-T537-plan-review-json`).
- **Rejected**: leaving it whole: 451's stood at 5,074,158 bytes, and the tools read it whole on every call.
- **Taken**: `review_cut`, with `BOUND` as 451 T537 set it. 451's flat record came to 129,646 bytes.
- **Reopens**: a change to the Read tool's cap for one call.

## 2026-11-30 and 2026-12-12: the numbers of the parts (464 T133, 477 T383)

- **Weighed**: a collision of two branches' parts settled by hand, against a merge rule; and a new part numbered by the count of
  parts, against the highest number held.
- **Rejected**: the hand: while a session renumbered one part, no builder's tree could be handed out. The count: it had given ten
  numbers twice in 477's archive.
- **Taken**: `part_numbers`.
- **Reopens**: two parts of one record with the same number.

## 2026-12-01: a large record cut with no one asking (473 T01)

- **Weighed**: a first cut only by `make archive-split`, against one a tick makes by size. 449's `plan-done.md` stood at 1.9 MB
  with no `archive/`.
- **Taken**: the cut by size in `cut_when`, past 1 MiB then.
- **Reopens**: a tick made slow or refused by the cut.

## 2026-12-08: parts within the md-size bar (477 T201, 477 T214)

- **Weighed**: Markdown parts of 65,536 bytes and a 1 MiB limit on a flat record, against the 20,000-byte bar for both; and a note
  with a row a part, against a row a record.
- **Rejected**: the larger bounds, which let a part and a flat record stand past the bar; and the row a part, which wrote a note
  of 219,451 bytes for 2,000 parts a record.
- **Taken**: 20,000 bytes in `records_cut` and `cut_when`, a task longer than a part now cut at line breaks where it had stood
  whole; the row a record in `note_for_reader`. `BOUND` stays for `review_cut`.
- **Reopens**: a change of the md-size bar, or a part that a cut made since stands past it. One does, grown by a merge: a fault of the
  code, filed as 524 T27.
- **Measurements**:
  - 2026-12-24T14-42-42Z: 144 of 3,254 Markdown parts and 29 flat records stand past 20,000 bytes, and one of 111 review parts
    past `BOUND`.

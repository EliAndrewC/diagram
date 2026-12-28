## 2026-11-27: finished records cut into parts (451 T537)

- **Weighed**: leaving the records whole, against cutting them for the sessions that come back to them, as the GM asked (451 T537;
  his words in 462's `request.md`, repeated in 451's under that task). For the cut: a fixed range of ids against a bound on bytes,
  and the order of the ids against the record's own.
- **Rejected**: ranges of ten ids, which ran to 152 KB against a 60 KB median on a copy of 451's `plan-done.md`; and sorting by
  id, which printed T352's bundle heading after its part B headings (both measured 2026-11-27, in 451 T537's plan section,
  `specs/451-time-retro-and-efficiency/archive/plan-done/062-T513-T537.md`).
- **Taken**: `records_cut`, at 65,536 bytes a part then, with `part_by_index` and `note_for_reader`. On a copy of 451, one
  finished task's section read 56,874 bytes where the flat file cost 3,661,843 (2026-11-27,
  `docs/process/PLAN_READ_BY_SECTION/measurements/2026-11-27/t536-record-readers/results.md`, "The AFTER figure"). A tick cut only a feature with an
  `archive/` (451 T537's plan section; the reason is `cut_when`'s in `why.md`). Answers RN-018 with `records_cut`.
  Answers RN-018 with `note_for_reader`. Answers RN-146 with `records_cut`. Answers RN-149 with `records_cut`.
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
- **Rejected**: leaving it whole: 451's stood at 5.0 MB, of which about 0.4 MB was live.
- **Taken**: `review_cut`, with `BOUND` as 451 T537 set it; its plan section gives no value for the Read tool's cap. Feature 312
  found that the tool returns about 60,000 characters of a file (2026-10-02, `specs/312-uncited-source-catalog/research.md`).
- **Reopens**: a change to the Read tool's cap for one call.

## 2026-11-30 and 2026-12-12: the numbers of the parts (464 T133, 477 T383)

- **Weighed**: a collision of two branches' parts settled by hand, against a merge rule; and a new part numbered by the count of
  parts, against the highest number held.
- **Rejected**: the hand: while a session renumbered one part, no builder's tree could be handed out. The count: it had given ten
  numbers twice in 477's archive, because a merge's renumbering and an eject leave gaps that put the count below the highest
  number (the cause found in 477 T383's plan section and d70663e2e6).
- **Taken**: `part_numbers`.
- **Reopens**: two parts of one record with the same number.

## 2026-12-01: a large record cut with no one asking (473 T01)

- **Weighed**: a first cut only by `make archive-split`, against one a tick makes by size. 449's `plan-done.md` stood at 1.9 MB
  with no `archive/`.
- **Taken**: the cut by size in `cut_when`, past 1 MiB then.
- **Reopens**: a tick made slow or refused by the cut.

## 2026-12-08: parts within the md-size bar (477 T201, 477 T214)

- **Weighed**: Markdown parts of 65,536 bytes and a 1 MiB limit on a flat record, against the 20,000-byte bar for both, the
  ruling 477 T201 carried out (484 spec US4 scenario 3); and a note with a row a part, against a row a record.
- **Rejected**: the larger bounds, which let a part and a flat record stand past the bar; and the row a part, at about
  60-80 bytes a row: 461's note stood at 12,714 bytes, and its part count was to rise about 3x.
- **Taken**: 20,000 bytes in `records_cut` and `cut_when`, a task longer than a part now cut at line breaks where it had stood
  whole. The ruling behind that is the bar itself, 20,000 bytes for every `.md` the repository tracks (484 spec US4 scenario 1);
  the spec does not mention dividing a task, which 477 T201 chose in order to keep to the bar (e1ba45ad51). Also taken: the row a
  record in `note_for_reader`. `BOUND` stays for `review_cut`. Older parts are left as they stand (484 spec US4 scenario 5;
  the reason is `records_cut`'s in `why.md`).
- **Reopens**: a change of the md-size bar, or a part that a cut made since stands past it. One does, grown by a merge: a fault of the
  code, filed as 524 T27.
- **Measurements**:
  - 2026-12-24T14-42-42Z: 144 of 3,254 Markdown parts and 29 flat records stand past 20,000 bytes, and one of 111 review parts
    past `BOUND`.

## Where the code and the text disagreed at the close-out (523 T78, drift run 3)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `cut` in `archive.rs` (524 T41): `Some(run) if run.0.contains(&lead)` joins a piece only to the run just before it, so a task shorter than a part whose sections stand apart can be divided among parts.
- **Taken**: the text stands, decided before the conversion ("cut, whole task by whole task, into parts of a bounded size"), and the code is to follow, filed as 524 T41.
- **Rejected**: the text brought to the code: it would accept what the faults do: a reader or tool wanting one such task opens several parts instead of one, though the index names them all and no text is lost.
- **Reopens**: a bundle member's sections, gathered into one part, are found read back in another order than the record wrote them (524 T41).

## The refusal of a builder's direct plan read placed here (2026-12-25, S89)

- **Weighed**: this ident, `BUILDER_CONTEXT_CAP` or `WHO_MAY_WRITE_WHERE` for `builder_confine_hooks/plan.rs`'s refusal (472 T23), which no
  card stated.
- **Taken**: this ident, `direct_read_refused`: it holds a builder to the route `part_by_index` names. No behavior changed.
- **Rejected**: `BUILDER_CONTEXT_CAP`: its bar is on the bytes of a call's reads, whatever the file.
- **Rejected**: `WHO_MAY_WRITE_WHERE`: it shares the guard and says where a builder writes, not what it reads.
- **Reopens**: a builder refused a plan read that `make plan-section` could not answer.

## The plan review cut no more (2026-12-25, S1498)

- **Weighed**: `make archive-split` still cutting the review's closed entries into parts under `archive/`, against leaving the record whole.
- **Taken**: whole. The record left git (`docs/process/PLAN_REVIEWED_BEFORE_TICK/`, `one_record_every_tree`), and a cut would write its verdicts
  back into it. `review_cut` and its `BOUND` go; the parts already cut are read still.
- **Rejected**: the cut kept: it was made for a checked-in file sessions and merges had to carry.
- **Reopens**: a record so large that reading it slows a tick or `make plan-delta`.

## The archive's index and note: checked in, or made when wanted (2026-12-26, S1519)

- **Weighed**: `archive/index.json` and `archive/INDEX.md` taken out of git and made from the parts, since 23 of the 184 hand-in conflicts of
  12-24T12Z to 12-25T17Z name them, against both kept checked in.
- **Taken**: checked in. No conflict was stopped by either: their merge rule settles them, and other files stopped all 23, in 16 the
  numbered parts alone. None of the 85 conflicts since names them, as open tasks are files of their own
  (`docs/process/PLAN_READ_BY_SECTION/measurements/2026-12-26/s1519-archive-index-conflicts/results.md`).
- **Rejected**: made when wanted. The parts would conflict as before, a reader of an old revision would have no index, and a piece of a divided
  task does not say whose it is.
- **Reopens**: a hand-in conflict that an index itself stops, or five in a week (a GUESS) that name one, by that directory's `count.sh`.

## 2026-12-27: what a record costs over the calls after it (S2167)

- **Weighed**: the bytes read, as counted before, or those tokens with every later call that reads them again (RN-018, RN-019).
- **Taken**: the second as the measure; no rule changes. Feature and task records are 14.2% of all builders' input and 5.7% of the
  coordinator's, read again 24 and 73 times over. They are not the main cause of builders reaching the cap: 12% of the context there, code 36%.
- **Rejected**: the estimate of 2026-11-27, which had half the reading and three times the calls.
- **Reopens**: the records' share of builders' input past 20% (a GUESS), by that folder's `carried.py`.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2167-four-measurements/results.md`, section 4.

## 2026-12-28: the closed features' flat records cut, and records by a feature's age (S2179)

- **Weighed**: leaving the flat records that no tick will cut again, or one run of `make archive-split` over them (RN-018); and a standing
  watch on how a feature's records grow, or one measurement of it (RN-019).
- **Taken**: the run, over the 21 features, 19 of them closed, that held a flat record past 20,000 bytes. Every
  closed one of them was last ticked by 2026-12-07, the day before `cut_when` came down to 20,000 bytes, so a tick leaves no more of them.
  And no watch: over ten features of 5 to 7 days, the last third of the builders read 0.97 times the records of the first third.
  Answers RN-018 with `cut_when`. Answers RN-019 with `records_cut`.
- **Rejected**: cutting every file past the bar in the closed features, 556 of them on that day: no tool cuts most, and the GM's words are of
  the records of features that landed many tasks.
- **Reopens**: a flat record past 20,000 bytes in `specs/closed/features/`; or that ratio past 1.5 (a GUESS), by `growth.py`.
- **Measurements**: `docs/process/PLAN_READ_BY_SECTION/measurements/2026-12-28/s2179-records-by-age/results.md`.

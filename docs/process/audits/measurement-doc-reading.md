---
kind: adopted
title: the measurement document's facts read against the code by a reader that did not write them
for: every fact docs/process/measurement.md states is true of the code, so a session, the process reviewer or an outside reader acting on it looks in the right place and reads a figure right (479 T34; spec FR-037, SC-024, SC-029; plan D31)
measured: 2026-12-07
measurement: read 2026-12-07 by 479 T34 at base be24675412 - ten measure-reader (Sonnet) dispatches, one a part of the document (the opening and section 1; sections 2, 3, 4 and 5; section 6 in two halves; sections 7 and 8; section 9; the reference tables), 426 claims judged on the first reading: 402 HOLDS, 13 WRONG, 11 CANNOT-TELL; every WRONG fixed in the text and every CANNOT-TELL checked or reworded, then two fresh dispatches read the changed passages and the reference tests (110 claims: 100 HOLDS, 3 WRONG, 7 CANNOT-TELL), those fixed too; a third fresh dispatch read them again (34 rows: 27 HOLDS, 5 WRONG, 2 CANNOT-TELL, recounted from its reply's table, whose own tally said 25 HOLDS; one HOLDS row, its #25, is the reader's own date check, not a claim of the document), those fixed too; a fourth read those fixes (19 claims: 14 HOLDS, 2 WRONG, 3 CANNOT-TELL outside its passages, the CANNOT-TELLs read whole by the fifth), the two fixed, and a fifth read the last passages (20 claims: 20 HOLDS); every claim now HOLDS; the rows below
command: one measure-reader dispatch a part of docs/process/measurement.md, told to list every factual claim and return HOLDS, WRONG or CANNOT-TELL with the file and line read, each list checked item by item against the code's own
falsifier: a fact of docs/process/measurement.md a later reading finds wrong at the commit it was read at, or a session misled by one
threshold: one WRONG found by a later reading of a passage this one judged HOLDS (GUESS)
cost: 15 measure-reader dispatches, about 790k subagent tokens and 35 minutes of agent time (2026-12-07)
last-audited: 2026-12-07
cadence-days: 30
---

479 T34 (the GM 2026-12-07: "the document's author is not its reviewer"). docs/process/measurement.md was written by 479 T32; its author
flagged two lists as only spot-checked, the review kinds and the program classes: the program classes were WRONG (two of ten
missing), the review kinds HOLD. Each row is one claim: the part, the document's line at the first reading (base be24675412),
the claim, the first verdict, the evidence, and where it was not HOLDS, the fix and the verdict on the fresh re-read. Bare module
paths are under `rust/gate/crates/measure/src/measure/`.

The claim that `l7r-gate check measurement-doc` and `docs/records/measurement-ruled-out.jsonl` exist (section 8) was WRONG at the base
read (be24675412): 479 T33 had not landed. The sentence now says "479 T33 builds the check", true whether T33 has landed or not:
T33 landed during this task (4b46564630) and was ejected red from the base before the hand-in (e3ee412a61). On T33's base its check
over the fixed document ran clean (`check-measurement-doc: clean - 47 measurement targets named (41 by rule 1, 6 by rule 2), 38
modules named, 241 targets ruled out`); on the hand-in's base it does not exist, so plan D31's "T33's check passing after the fixes"
is owed again when T33 lands. This record is `measurement-doc-reading.md`, not the plan's `measurement-doc.md`, because T33's own
audit entry takes that name.

## Parts

This file is split by its own headings into 3 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](measurement-doc-reading/part-1.md): The opening and section 1 (lines 1-70); Section 2, the units (lines 71-103); Section 3, minutes versus blocking minutes (lines 104-166); Section 4, categories (lines 167-194)
- [part-2.md](measurement-doc-reading/part-2.md): Section 5, how the data is captured (lines 195-252); Section 6, the reports, first half (lines 253-299); Section 6, the reports, second half (lines 300-356)
- [part-3.md](measurement-doc-reading/part-3.md): Sections 7 and 8 (lines 357-404); Section 9, porting (lines 405-443); Reference implementations (lines 444-512)

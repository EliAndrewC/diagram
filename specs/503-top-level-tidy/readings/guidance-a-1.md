# The first reading of the engine and research guidance sorting (T33, FR-021)

Load this file when: you correct the two sortings (T35) or judge the corrections (T36).

**Verdict, 2026-12-22, at be86bebc0c: neither list is CLEAN. 30 findings: 21 on the engine list (E1 to E21), 9 on the research list (R1 to
R9).** The reader did none of the sorting and corrected nothing.

**What was compared**: all 585 rows, 301 of the engine's and 284 of the research's, against 36 source files read whole (2,616 and 1,256
lines). A script found every line that is not blank in a row, no overlap past a shared line, and each index's count of rows by kind true.
**What was opened**: what is named as holding each of the 23 new engine decisions and the 31 research decisions; the files the
findings cite; and the source passage of all 121 rows called dead (85 and 36), each read again, with the tools, functions, targets and
documents they turn on searched for in the tree. 119 of the 121 are dead or stand elsewhere, as their rows say; E20 and R9 are the two
that are not, and E2, E3, E4 and E19 are rules or words of the GM's inside rows otherwise dead. What holds a decision
is there and bears on it as its row says, but for E12 to E14 and R2 to R4; no judging agent was run to see it catch a breach.

| looked for | engine | research |
|---|---|---|
| 1. lost, or covered short | E1 to E4, E19 | none |
| 2. a rule filed as reference | E5 to E7 | R1 |
| 3. a fact dressed as a decision | none | none |
| 4. two that are one, or one that is two | E8 to E11 | R2, R3 |
| 5. an answer that does not hold | E12 to E14 | R4 |
| 6. dead, but still there | E20 | R9 |
| 7. at odds with a ruling, or stale, and not marked so | E15, E21 | R5, R6 |
| 8. a place nobody would look | E16 to E18 | R7, R8 |

## The engine list

**Lost**

- **E1.** `loop.md` 26-28. The row covers timing one map and not the rest: never use the whole suite as the FIRST check of an engine change
  (17 minutes for what one map shows in about 6 s). Right: a second row, to `ONE_MAP_PROVEN_BEFORE_MANY`.
  - **T35**, applied: `loop.md` 27-28 has its own row, to `ONE_MAP_PROVEN_BEFORE_MANY`.
- **E2.** `performance/part-3.md` 41-45, dead because "the instruments are gone". Lines 41-42 also say to keep wall-clock seconds out of a
  map's record, or every drawing rewrites every map. That is no instrument, and it is true of any engine. Right: a row of its own.
  - **T35**, applied: line 42 has its own row, to a new decision, `COMMITTED_MAP_FILES_STEADY`.
- **E3.** `lessons/part-1.md` 70-114, dead as "Python code". Lines 84-86 hold a rule of method: a measurement taken on an uncommitted edit
  is worth nothing, commit first. The rows for 42-68 and 116-119 come near it and do not say it. Right: a row to the failed-fix document.
  - **T35**, applied: lines 84-86 have their own row, to the failed-fix document.
- **E4.** The GM's words. The research list names five passages of his that stand in no request or rulings file; the engine list has no such
  search. These were found in no `request.md`, rulings file or `docs/gm-rulings`: `test-cost.md` 11-14 and 24-26 (2026-08-26, feature 133
  T19), and `test-cost.md` 57, "the laptop runs several sessions at once", in a row called dead. `placement/part-3.md` 47, "I also approve
  the new principle for the constitution", stands in feature 417's `research.md` alone, and `lessons/part-2.md` 101 in feature 158's
  ledger alone. `loop.md` 40-41 and `test-cost.md` 21-22 quote words whose source names no speaker. Right: a table as the research list
  has, each passage written whole into a dated rulings file before its row moves.
  - **T35**, applied: a table in `guidance-engine.md`; the two unnamed quotes move as no words of his. Not so of `lessons/part-2.md` 101: his sentence stands in `specs/158-hamlet-test-cost/request.md` 31-34.

**A rule filed as reference**

- **E5.** `interactive-page.md` 74-93. "Do not flat-state 'only a sample'", and the pop-up "must be true under both": a must and a never whose
  breach tells a reader something false. `modal-depiction` judges that tab's truth. Right: split it, the rule a decision, the table reference.
  - **T35**, applied: lines 89-93 are a rule of `MODAL_ONE_FOR_EVERY_MAP` (T30's), the same choice; the table stays reference.
- **E6.** `interactive-page.md` 31-36 and 63-66. The 400 px cell answers the GM's complaint of a sluggish page, had priced alternatives (200
  and 800) and is claimed at `TILE` in `rust/mode_a/src/page/merge.rs`. A test's render is refused in `rust/mode_a/src/raster.rs`. All
  three parts are answered, as they are for the neighbors filed under `PAGE_PICTURE_AT_LOW_ZOOM`. Right: decisions, or the reason they differ.
  - **T35**, applied: both rows are decisions, under `PAGE_PICTURE_AT_LOW_ZOOM`, its row in the table widened to hold them.
- **E7.** `cache.md` 78-84. "A new read in the engine that skips `reads::note` is invisible to the cache": broken, it serves a stale map, which
  is what `MAP_CACHE_SERVES_NO_STALE_MAP` forbids. Right: that rule joins the decision; the rest stays reference.
  - **T35**, applied: lines 82-84 join `MAP_CACHE_SERVES_NO_STALE_MAP`.

**Two that are one, or one that is two**

- **E8.** `TEST_COST_EARNED` holds two choices, and its own table shows it: "roll maps freely, or mock the tooling", "a slow gate, or a fault
  the mock hides". `test-cost.md` 20-23 (tooling is tested on the real thing) is not about cost. Right: a decision of its own.
  - **T35**, applied: `TOOLING_TESTED_ON_REAL_THING` split off.
- **E9.** `KIND_DECLARES_ITS_OVERLAPS` holds two choices, and its `held by` answers them apart: the kind a page highlights a glyph under
  (`placement/part-2.md` 61-69) and what a footprint may lie on (71-117). Broken, they give different wrongs. Right: split it.
  - **T35**, applied: split; the kind is `DRAWN_INK_HAS_A_KIND`, one with T30's `SHEET_INK_HAS_A_KIND`, which takes that name.
- **E10.** `RENDERS_DERIVED_NOT_TRACKED` is given two rows that are other choices: `cache.md` 41-43 (a map that fails does not stop the index or
  the site) and `pool.md` 65-68 (a test restores the committed files it touches). "Stale pictures in git" is the breach of neither.
  - **T35**, applied: `FAILED_MAP_STOPS_NO_OTHER`, and `COMMITTED_MAP_FILES_STEADY`, which E2 shares.
- **E11.** `placement/part-3.md` 37-48 goes whole to `MAP_RULE_KEPT_BY_ITS_PLACER`, "more room where nothing fits" included. The research list
  says that sentence and `ROOM_BEFORE_PACKING` are one decision. Right: one home, named in both lists; the row split at that sentence.
  - **T35**, applied: lines 42-43 go to `ROOM_BEFORE_PACKING`, named in both lists.

**An answer that does not hold**

- **E12.** `PAGE_SEEN_AS_GM_READS_IT` is held by "the plan template's question 'A changed page is looked at as the GM sees it'". The template
  (`.tooling/templates/plan-template.md`) has no such question, and nothing in it names a page, a zoom or `interactive-page.md`, which
  the index says it names. The source says "No check holds this". Right: "a question, still to be written", and the index corrected.
  - **T35**, applied: "a question, still to be written"; the index says the template names two of the five files.
- **E13.** `KIND_DECLARES_ITS_OVERLAPS`: the test `every_mark_drawn_is_a_registry_kind_in_the_census` compares the ink with 24 kinds typed
  into the test, not with the registry. It holds that no mark is unnamed, and does not read the registry. Right: say so.
  - **T35**, applied: said in the row of `DRAWN_INK_HAS_A_KIND`.
- **E14.** `decisions.md` 37-48 joins `PLAN_LINTED_BEFORE_REVIEW.deferral_formed`. That rule asks why an item is not fixed here and where it is
  filed. The passage asks for a sketch: where the change lands, what holds it, what is left out. Nothing asks for that. Right: a rule of
  its own there, or a checklist question.
  - **T35**, applied: a rule of its own there, `open_decision_sketched`, its question to be written with it.

**At odds with a ruling**

- **E15.** `loop.md` 26-28 is marked at odds because "counted work is the measure", and `SPEED_JUDGED_BY_COUNTED_WORK` is named to match. The GM on
  2026-10-27 (feature 435's request) said that time is the goal and is no gate, and warned against serving the count.
  `docs/process/performance-checklist.md` keeps a two-sided timing as evidence. Right: the mark says a timing refuses nothing; the
  decision's name and summary say time is the goal and the count is what refuses.
  - **T35**, applied: the mark reworded; the decision is `TIME_THE_GOAL_COUNT_THE_GATE`.

**A place nobody would look**

- **E16.** `placement/part-1.md` 26-31 and 38-62, the frozen page and the table of 23 stages, go to `rust/parked/CLAUDE.md`. That folder holds
  `homesteads`, `track` and `appurtenances`, with `law` and `ways`. The water frame, field, sink, seat and waterward stages are live in
  `rust/phases/src/`, and the stages after the appurtenances are in neither. Right: live rows beside the driver; the parked and the
  undrawn rows in the parked folder, said to be so.
  - **T35**, applied: rows 1 to 5 and the page to `rust/phases/CLAUDE.md`; 6 to 8 parked; 9 to 23 there too, said to be in neither crate.
- **E17.** `lessons/part-2.md` 117-142, search for lists of folder names before adding a top folder, goes to the document for a fix that
  fails. Whoever adds a folder has no failed fix. Right: where the repository's layout is described.
  - **T35**, applied: to the root `CLAUDE.md`, "Folders".
- **E18.** `gate.md` 165-170, units and signs are measured and never guessed, goes to the same document. Its reader is writing a rule or a test.
  Right: with lines 158-163, its own section, in `GAPS_MEASURED_FROM_FOOTPRINTS` or `CHECK_PROVEN_TO_FIRE`.
  - **T35**, applied: to `GAPS_MEASURED_FROM_FOOTPRINTS`, with lines 158-163.

**From the rows called dead, each opened**

- **E19.** Lost. `performance/part-1.md` 131-169, dead as "the time budgets of the Python generators". Lines 164-169 also say that an
  override set in the environment must not silence the guard's own test, that the test clears it for itself, and that "any future
  env-driven escape hatch needs the same treatment". The budgets are gone and guards with overrides are not; a search of the documents
  finds the rule nowhere else. Right: a row of its own, to `CHECK_PROVEN_TO_FIRE`.
  - **T35**, applied: lines 164-169 have their own row, to `CHECK_PROVEN_TO_FIRE`.
- **E20.** Dead, but still there. `performance/part-1.md` 171-194, the lane router's case, dead as "Python code". The router was ported and
  is parked: `rust/parked/src/ways/route.rs` holds `clear_runs`, `route` and the index the passage tells of. The list sends the levers of the
  same stages (`performance/part-3.md` 112-126) to `rust/parked/CLAUDE.md`, for whoever takes one up. Right: this row there too, or the
  reason it differs.
  - **T35**, applied: reference, to `rust/parked/CLAUDE.md`.
- **E21.** Stale beside it, and not said. `diagnostics.md` 7-48 is rightly dead, `open_seat` and `why_placed` being gone. But
  `l7r/diagram/tools/CLAUDE.md` 38, 42 and 46-47 still tells the reader to use both, and sends them to `diagnostics.md` for how. The list
  names that file as what holds `DIAGNOSTIC_OBSERVES_NEVER_RESTATES`. Right: the list says those lines are corrected in the same move.
  - **T35**, applied: said in both rows and under "Corrected in the same move".

## The research list

**A rule filed as reference**

- **R1.** `research-doctrine/part-4.md` 105-107, the claims switch, goes to `docs/process/switches.md`. It says what refuses a landing, and one
  exception, a feature-444 phase task refused while a finding is open in a file it changes, which that document does not mention. Right:
  a rule of `RESEARCH_CLAIMS_CHECKED`, the exception kept, or shown to be over.
  - **T35**, applied: a rule of `RESEARCH_CLAIMS_CHECKED`. The exception is live (`open_claims_refusal`, `rust/gate/crates/land_run/src/cheap.rs`) and kept.

**One that is two**

- **R2.** `CHEAPER_CHECK_PROVED` joins what its source parts. `research-record-rules/part-1.md` 18-20: a tier downgrade "is a different decision, and
  its bar is not this one". One bar is every candidate ruled on, the other three runs a leg. Right: two decisions, the second beside
  the tier rule in `docs/process/feature-work/part-2.md`.
  - **T35**, applied: `CHEAPER_MODEL_PROVED_BY_RUNS` split off.
- **R3.** `ATTESTED_FORMS_ROLLED.drawing_measured` (`research-doctrine/part-1.md` 115-119). That a check measures the drawing and never the knob is
  about checks: broken, a wrong map passes, not "maps alike", and neither agent named holds it. Right: with the engine list's
  `MAP_RULE_KEPT_BY_ITS_PLACER` or `CHECK_PROVEN_TO_FIRE`.
  - **T35**, applied: split; the check to `CHECK_PROVEN_TO_FIRE`, the placer at fault to `MAP_RULE_KEPT_BY_ITS_PLACER`.

**An answer that does not hold**

- **R4.** `ATTESTED_FORMS_ROLLED.seed_and_name` (`research-doctrine/part-1.md` 100-102). `impl-drift` asks that forms be rolled, not that the value rest
  on the seed and the knob's name alone. Right: name `roll` in `rust/phases/src/pyrand.rs`, or say a question is to be written.
  - **T35**, applied: `roll` is named, in the row and in the table.

**Stale, and not marked so**

- **R5.** `research-record-rules/part-2.md` 124-126 says a note's form "is only counted". The build refuses a bad form
  (`rust/gate/crates/research/src/record/rules.rs`, doctrine rows 8, 10 and 13). The row sends the passage to `enforcement` unmarked.
  - **T35**, applied: marked A11.
- **R6.** `research-record-rules/part-3.md` 15 says of an unused glossary term "nothing refuses one". `make glossary CHECK=1` does
  (`rust/gate/crates/research/src/tools/glossary.rs`, row 45), and the push asks it. The row is unmarked.
  - **T35**, applied: marked A12.

**A place nobody would look, or that does not hold the passage**

- **R7.** `research-record-rules/part-1.md` 60-62. "Do not list the sources folder bare" is given to `built_not_edited`, which is about built pages.
  Its twin for the glossary folder, 35-36, is reference. Right: both reference; `research/CLAUDE.md` line 34 has the first.
  - **T35**, applied: split; the listing is reference, the edit of a built page stays with `built_not_edited`.
- **R8.** `research-doctrine/part-2.md` 5-15. "A NEW citation rule is added here with its tool in the same change" binds an author and moves
  as reference with the inventory. Its check holds that the files named exist, not that a new rule has a row. Right: say in the row
  that nothing holds it, and put the sentence where a rule is written, in `research/CLAUDE.md`.
  - **T35**, applied: the row says nothing holds it and sends the sentence to `research/CLAUDE.md`.

**Dead, but still there**

- **R9.** `research-record-rules/part-1.md` 164-167, dead because "`interactive/sources.py` is gone". `question_text`, which drops a dated
  tail from a heading, was ported: `rust/gate/crates/research/src/sources.rs`, asked by `rust/gate/crates/registry/src/open_questions.rs`.
  The conversion itself is over, and the comment above the function says what it does. Right: the row may stay dead, its reason corrected.
  - **T35**, applied: still dead, its reason corrected.

## What T35 owes

Each finding corrected in its list, or answered beside it with evidence. E4 comes first: the words are written down before anything
moves. E11 and R3 each touch both lists.

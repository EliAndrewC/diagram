# measurement-doc-reading - part 3 of 3

Part 3 of [measurement-doc-reading.md](../measurement-doc-reading.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Sections 7 and 8 (lines 357-404)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| H1 | 359-360 | idents in process-idents.md and docs/process/<IDENT>/ | HOLDS | docs/process/process-idents.md:77 | |
| H2 | 360 | labels MEASURED, RULED, CONVENTION, GUESS, UNMEASURED | HOLDS | docs/process/process-idents.md:100-107 | |
| H3 | 360-361 | MEASURED: a dated measurements.jsonl line with its command | HOLDS | docs/process/process-idents.md:77,102-103 | |
| H4 | 362 | self-assessment-bundle ROLE=measurer | HOLDS | Makefile:1189 | |
| H5 | 363 | builder-count.md states falsifier and threshold | HOLDS | docs/process/audits/builder-count.md:8-9 | |
| H6 | 364-365 | task-add BENEFIT= | HOLDS | Makefile:695 | |
| H7 | 365 | BENEFIT_OK=, [benefit: unknown, GUESS] | HOLDS | Makefile:695 | |
| H8 | 365 | its rank within the class | HOLDS | Makefile:695 | |
| H9 | 365-366 | the source is a figure from these reports (performance-checklist.md) | CANNOT-TELL | docs/process/performance-checklist.md has no BENEFIT rule | now cites `make task-add`'s help line, 461 T220, and the checklist only for question 7; re-read HOLDS (Makefile:695; performance-checklist.md:52,59-60) |
| H10 | 366 | a plan section states whether a measurement decided it | HOLDS | docs/process/performance-checklist.md:59 | |
| H11 | 367-368 | the builder count is set from these measurements | HOLDS | docs/process/audits/builder-count.md:6,8 | |
| H12 | 368 | its four inputs | HOLDS | docs/process/audits/builder-count.md:6 | |
| H13 | 369 | tool-yield, fix-yield, review-census, review-yield exist | HOLDS | Makefile:611,615,1408,1529 | |
| H14 | 369-371 | efficiency-tooling.md section 8 | HOLDS | docs/process/efficiency-tooling.md:193,196 | |
| H15 | 372 | measurements under docs/records/measurements/<date>/ | HOLDS | docs/records/measurements/ | |
| H16 | 372-373 | decisions in process-decisions.md with falsifier | HOLDS | docs/process/performance-checklist.md:55-58 | |
| H17 | 373 | figures re-runs the recorded ones | HOLDS | Makefile:1036 | |
| H18 | 378 | the defaults are GUESSES | HOLDS | docs/process/process-decisions.md:302 | |
| H19 | 379-380 | a clue overrides only where given | HOLDS | task_time/book/tier.rs:22-23 | |
| H20 | 380 | carry and build slot not told apart (451 T319) | HOLDS | docs/process/process-decisions.md:295 | |
| H21 | 382 | `--back`, 48 hours | HOLDS | task_time.rs:907-909 | |
| H22 | 382-383 | `BACK_H`, 2 hours | HOLDS | task_time/progress.rs:59-60 | |
| H23 | 383 | `CAP_S`, an hour, lints.rs | HOLDS | task_time/lints.rs:31-33 | |
| H24 | 383-384 | `SLACK_S`, an hour | HOLDS | where_time/columns.rs:211-212 | |
| H25 | 384-385 | `NOOP_BELOW_S`, 1 second | HOLDS | where_time/columns/ran.rs:42-43 | |
| H26 | 385 | a batch's gate held its whole span | HOLDS | task_time/tiers.rs:293 | |
| H27 | 385-386 | a task's table ends at the batch's first attempt | HOLDS | task_time/book/tier.rs:12 | |
| H28 | 386-387 | warm builder briefs' pairing | HOLDS | task_time/warm.rs:13 | |
| H29 | 387-388 | `TOLD_ENOUGH`, 20 | HOLDS | audit/fixtures.rs:45-47 | |
| H30 | 388 | `MAX_H`, 12 hours | HOLDS | sampler.rs:71-73 | |
| H31 | 388 | `MARGIN_GIB`, 7 GiB | HOLDS | sampler.rs:76-78 | |
| H32 | 388-389 | `MAX_S`, 4 hours | HOLDS | census.rs:25-27 | |
| H33 | 389 | `SECTION_LINES`, `GM_MESSAGES` | HOLDS | handover.rs:43-47 | |
| H34 | 381-382 | each knob in its module doc or comment | HOLDS | as H21-H33 | |
| H35 | 391-392 | "turn" means three things | HOLDS | docs/process/measurement.md:82-89 | |
| H36 | 392 | turn-time's turn; the turns table's model calls | HOLDS | task_time/turns.rs:5-18 | |
| H37 | 393-394 | `tok` short on 16 of 17 stops, 2026-11-21 | HOLDS | where_time/columns/spent.rs:19-22 | |
| H38 | 394-395 | the stop's sum only a fallback | HOLDS | spent.rs:19-20 | |
| H39 | 395-396 | before 451 T69 no advisor tokens | HOLDS | spent.rs:26,69 | |
| H40 | 396 | calls naming no task counted apart | HOLDS | task_time/turns.rs:18,100-111 | |
| H41 | 397-398 | lines before a field; a reader falls back to the defaults | CANNOT-TELL | `bg` unconfirmed | re-read: `blocks`, `bg`, `names` HOLD; `by` WRONG (task_phases.rs:128-146: the transcript's call id, else the subagent's window); now each field's fallback named; third reading HOLDS per field (task_time/book.rs:237-243; where_time/columns.rs:649; task_phases.rs:118-145; task_time/turns.rs:208-212) |
| H42 | 398 | `names` falls back to the transcript's call | HOLDS | task_time/turns.rs:208-212 | |
| H43 | 399 | `l7r-gate check measurement-doc` (479 T33) exists | WRONG | tasks.md:55 (T33 open); no such check at the base | now "479 T33 builds the check"; re-read HOLDS (tasks.md:55; plan D29), and holds with T33 landed or not (it landed and was ejected during this task) |
| H44 | 399-400 | it places each target by two rules or a ruled-out list | WRONG | not built at the base | as H43; the sentence states T33's design (plan D29), and T33's built check did so (its output: 41 by rule 1, 6 by rule 2, 241 ruled out) |
| H45 | 400 | `docs/records/measurement-ruled-out.jsonl` | WRONG | absent at the base | as H43; the spec'd name, which T33's commit created |
| H46 | 399 | spec FR-034 names the known limit | HOLDS | specs/479-process-idents/spec.md:338 | |
| H47 | 401-402 | a target wrongly ruled out is caught by no check | CANNOT-TELL | rests on H43-H45 | re-read HOLDS against spec.md:345-348 |

## Section 9, porting (lines 405-443)

All 35 claims HOLD on the first reading (the mapping's rows against docs/process/process-decisions.md:181-187 and the doc's own
definitions; the least capture's fields against event_log_hooks.rs:338-364 and fields.rs:193,245; the token kinds against
spent.rs:60-67; the phases against event_log/phase.rs; the blocking walk against task_time/book.rs:13-22). Its event list is a
proposal for another workflow and leaves out `PostToolUseFailure` on purpose; it was not changed.

| # | line | claim | first | evidence |
|---|---|---|---|---|
| I1-I9 | 414-422 | the mapping table and "rows past the first three are this file's proposal" | HOLDS | clue.rs:6-7; fields.rs:44-50,245; process-decisions.md:181-187; spec.md:333-335 |
| I10-I25 | 427-432 | the hook event line, its fields, count, duration, model time, waits, spans | HOLDS | event_log_hooks.rs:1-24,338-364; fields.rs:193,245; tree_idle.rs:10-11 |
| I26-I29 | 433-434 | transcripts: message id, model, time, usage; turns; tokens once each | HOLDS | spent.rs:60-67,154-194; task_time/turns.rs:1,5 |
| I30 | 435-436 | timed phases' line | HOLDS | event_log/phase.rs:10,37,44-53 |
| I31-I35 | 439-441 | minutes by category; the blocking walk; the defaults in section 3 | HOLDS | task_time/book.rs:1-3,13-22 |

## Reference implementations (lines 444-512)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| J1 | 446-447 | a test is in its module's tests.rs or the file named | HOLDS | every file named exists | |
| J2-J28 | 451-477 | the 27 rows: each file exists and its test is in the file named | HOLDS | e.g. task_time/book/tests.rs:213,348; event_log_hooks/tests.rs:443,898 | |
| J29 | 479-511 | the 30 report-module rows: each file and its test exist | HOLDS | each <m>/tests.rs | |
| J31 | 446 | paths from the repository root | HOLDS | all resolve | |
| J32 | 479 | the report modules of section 6, each with a test | CANNOT-TELL | the list was not checked against section 6 | checked: section 6 names 37 measure-crate modules, 30 in this table and 7 in the first; the sentence now says so; re-read HOLDS; third reading WRONG on two words (some are helpers, not reports; the first table holds two other-crate modules), now "the measure crate's other modules that section 6 names ... (modules of other crates are not listed here)"; fourth reading WRONG: `sampler/report.rs` in neither table; its row added (`a_row_for_each_count_of_trees_at_work`, sampler/report/tests.rs:234); fifth reading HOLDS (every section 6 path in exactly one table, all 31 tests found) |
| J33 | 449-477 | each test pins its row's concept | CANNOT-TELL | names matched only | a fresh dispatch read every test body: 26 HOLD; `events.rs`'s row WRONG (`an_event_is_read_as_the_python_read_its_dict` pins only the accessors) - now `events_load_deduplicated_and_in_time_order` (events/tests.rs:197-239), its concept now "the event log read back, deduplicated and in time order" ("every clone's" was WRONG on the third reading, G51); fourth reading HOLDS (events/tests.rs:197-258) |

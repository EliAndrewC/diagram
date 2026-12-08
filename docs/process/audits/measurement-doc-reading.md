---
kind: adopted
title: the measurement document's facts read against the code by a reader that did not write them
for: every fact docs/guidance/process/measurement.md states is true of the code, so a session, the process reviewer or an outside reader acting on it looks in the right place and reads a figure right (479 T34; spec FR-037, SC-024, SC-029; plan D31)
measured: 2026-12-07
measurement: read 2026-12-07 by 479 T34 at base be24675412 - ten measure-reader (Sonnet) dispatches, one a part of the document (the opening and section 1; sections 2, 3, 4 and 5; section 6 in two halves; sections 7 and 8; section 9; the reference tables), 426 claims judged on the first reading: 402 HOLDS, 13 WRONG, 11 CANNOT-TELL; every WRONG fixed in the text and every CANNOT-TELL checked or reworded, then two fresh dispatches read the changed passages and the reference tests (110 claims: 100 HOLDS, 3 WRONG, 7 CANNOT-TELL), those fixed too; a third fresh dispatch read them again (34 rows: 27 HOLDS, 5 WRONG, 2 CANNOT-TELL, recounted from its reply's table, whose own tally said 25 HOLDS; one HOLDS row, its #25, is the reader's own date check, not a claim of the document), those fixed too; a fourth read those fixes (19 claims: 14 HOLDS, 2 WRONG, 3 CANNOT-TELL outside its passages, the CANNOT-TELLs read whole by the fifth), the two fixed, and a fifth read the last passages (20 claims: 20 HOLDS); every claim now HOLDS; the rows below
command: one measure-reader dispatch a part of docs/guidance/process/measurement.md, told to list every factual claim and return HOLDS, WRONG or CANNOT-TELL with the file and line read, each list checked item by item against the code's own
falsifier: a fact of docs/guidance/process/measurement.md a later reading finds wrong at the commit it was read at, or a session misled by one
threshold: one WRONG found by a later reading of a passage this one judged HOLDS (GUESS)
cost: 15 measure-reader dispatches, about 790k subagent tokens and 35 minutes of agent time (2026-12-07)
last-audited: 2026-12-07
cadence-days: 30
---

479 T34 (the GM 2026-12-07: "the document's author is not its reviewer"). docs/guidance/process/measurement.md was written by 479 T32; its author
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

## The opening and section 1 (lines 1-70)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| A1 | 8-9 | process-idents.md holds the self-assessment runs | HOLDS | docs/process/process-idents.md:79-81 | |
| A2 | 10-12 | facts read from the code as built, 479 T32, 2026-12-07 | CANNOT-TELL | git log: be24675412, 2026-12-07 | re-read HOLDS (git log of the file); the sentence now also names this audit |
| A3 | 11-12 | the reference table names a module and a test per concept | HOLDS | docs/guidance/process/measurement.md:444-470 | |
| A4 | 17-18 | spec-kit tasks live in specs/<NNN-slug>/tasks.md | HOLDS | specs/479-process-idents/tasks.md | |
| A5 | 22-23 | a builder works in a pool tree | HOLDS | Makefile:878 | |
| A6 | 23 | a builder ends by handing in one commit, make builder-done | HOLDS | Makefile:878 | |
| A7 | 24-25 | review agents: a plan review, a claims check, a pop-up check, a round arbiter | WRONG | task_time/book/cats.rs:70-87 (`review_cat`) | now "a plan review, a claims round, a record or pop-up check, the round arbiter ... section 4 lists the kinds"; re-read HOLDS (cats.rs:68-88) |
| A8 | 26-27 | a runner script starts a headless page session | HOLDS | scripts/pages/page-session.sh:2,12 | |
| A9 | 28-31 | landing, gate, lane, first and second tier | HOLDS | Makefile:799; docs/process/process-decisions.md:170 | |
| A10 | 30 | process-decisions.md has "Two tiers of checking" | HOLDS | docs/process/process-decisions.md:170 | |
| A11 | 32-33 | the hooks are the guard, rust/guard/ | HOLDS | rust/guard/ | |
| A12 | 33 | one hook writes the event log (section 5) | HOLDS | rust/guard/shared/src/guards/event_log_hooks.rs | |
| A13 | 34 | make task-time and make land are root Makefile targets | HOLDS | Makefile:653,799 | |
| A14 | 34-35 | targets run l7r-gate through scripts/gates/l7r-gate.sh | HOLDS | Makefile:30-42 | |
| A15 | 36-37 | every clone shares /diagram/.git | HOLDS | /diagram/.git | |
| A16 | 42-44 | the GM's fifth message, 2026-11-27, in reviewer-notes.md | HOLDS | docs/process/reviewer-notes.md:103 | |
| A17 | 47 | the token-cost quotation is verbatim | HOLDS | docs/process/reviewer-notes.md:111 | |
| A18 | 50-54 | the blocking ruling's quotation, in "What counts as blocking time" | HOLDS | docs/process/process-decisions.md:268,302-303 | |
| A19 | 56-59 | the "supremacy" quotation at reviewer-notes.md line 268 | HOLDS | docs/process/reviewer-notes.md:268 | |
| A20 | 62-63 | root CLAUDE.md: when stuck, the next step is a measurement | HOLDS | CLAUDE.md:71 | |
| A21 | 63-64 | CLAUDE.md: a claim something cannot be done is settled by measuring first | CANNOT-TELL | CLAUDE.md:71 holds only the first sentence | sentence removed; now quotes CLAUDE.md:71 and docs/guidance/process/spec-kit-and-reviews.md:37, re-read HOLDS (verbatim); the parenthetical "the project's words, no words of the GM's" was CANNOT-TELL on the third reading (spec-kit-and-reviews.md:37 sits under a GM-dated heading) and is removed |
| A22 | 66-68 | efficiency-tooling.md: a profile put 78% of wall time in model turn latency | HOLDS | docs/guidance/process/efficiency-tooling.md:14-15 | |
| A23 | 66-68 | iterations are expensive in wall-clock time | HOLDS | docs/guidance/process/efficiency-tooling.md:10-14 | |

## Section 2, the units (lines 71-103)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| B1 | 75 | make task-time is the task time breakdown | HOLDS | Makefile:653-654 | |
| B2 | 75-77 | five actor kinds: main session, builder, review agent, Bash run, page session | HOLDS | task_time/book.rs:1-3,137; cats.rs:36 | |
| B3 | 77-78 | a builder is a subagent no review kind claims (`review_cat`) | HOLDS | task_time/book/cats.rs:68-88 | |
| B4 | 79 | a call's count is its PreToolUse lines | HOLDS | where_time/columns.rs:614,638 | |
| B5 | 80 | its duration is the PostToolUse `ms` | HOLDS | event_log_hooks.rs:356-357 | |
| B6 | 80 | `ms` is Claude Code's own duration | HOLDS | event_log_hooks.rs:356-357 | |
| B7 | 80-81 | a backgrounded call's PostToolUse carries `bg` | HOLDS | event_log_hooks.rs:19 | |
| B8 | 81 | the run's end is a separate BgEnd line | HOLDS | where_time/columns.rs:338,606 | |
| B9 | 83-84 | a model turn is the gap to the next tool call | HOLDS | task_time/book.rs:5-6 | |
| B10 | 83-84 | booked by the tool that call is | HOLDS | task_time/book/cats.rs:92-102 | |
| B11 | 84 | stated in book.rs's module doc | HOLDS | task_time/book.rs:1-8 | |
| B12 | 85-87 | measure turn-time is turn_time.rs | HOLDS | turn_time.rs:1-8 | |
| B13 | 85-87 | a turn there is a reply after a tool result | HOLDS | turn_time.rs:4 | |
| B14 | 85-87 | timed from the tool result to the reply | HOLDS | turn_time.rs:4 | |
| B15 | 86-87 | its context is cached, cache-written and fresh input | HOLDS | turn_time.rs:4-5 | |
| B16 | 88-89 | a task's turns are its distinct message ids (turns.rs) | HOLDS | task_time/turns.rs:1-5 | |
| B17 | 90-91 | each message id once, its first usage row | HOLDS | where_time/columns/spent.rs:154-155 | |
| B18 | 91 | a message is written once per content block | HOLDS | spent.rs:154-156 | |
| B19 | 91-92 | four kinds, the fields of `Tok` | WRONG | spent.rs:60-71: five fields, `adv` the fifth | now "four of the five fields of `Tok`" and `adv` named its fifth; re-read HOLDS (spent.rs:60-71) |
| B20 | 92 | fresh: input not read from the cache | HOLDS | spent.rs:61 | |
| B21 | 92 | cached: input read from the cache | HOLDS | spent.rs:63 | |
| B22 | 92-93 | created: input written to the cache | HOLDS | spent.rs:65 | |
| B23 | 93 | out: output | HOLDS | spent.rs:67 | |
| B24 | 93-94 | advisor calls apart in `adv` | HOLDS | spent.rs:57-58,69-75 | |
| B25 | 94 | the model is `message.model` | HOLDS | spent.rs:163 | |
| B26 | 94 | two other readers read tokens outside the measure crate | WRONG | trials subagent_cache.rs, model_trial.rs also read usage | now "other readers ... among them" review-cost, agent-census (via `model_trial::fold_usage`) and subagent-cache; re-read HOLDS (model_trial.rs:290; Makefile:1437) |
| B27 | 94-95 | make review-cost: one review agent's tokens for the ledger | HOLDS | Makefile:1404-1406 | |
| B28 | 95 | the review-cost reader is reviews/ledger.rs | WRONG | ledger.rs:1-3 is the command; the reading is rust/guard/shared/src/ledger/cost.rs | now names both; re-read HOLDS (ledger.rs:73-125; cost.rs:1-8) |
| B29 | 95-96 | make agent-census: each subagent check's cost by type | HOLDS | Makefile:1104-1107; agent_census.rs:3-7 | |
| B30 | 96 | agent-census is trials/src/record/agent_census.rs | HOLDS | agent_census.rs | |
| B31 | 97 | a Bash call's first make target is `make` | HOLDS | where_time/columns.rs:115,637 | |
| B32 | 97-98 | `makes` holds every target where more than one | HOLDS | where_time/columns.rs:109-115 | |
| B33 | 98-99 | phases: compile, tests, hook suites, map generation, a landing's gate | HOLDS | where_time/columns.rs:425-434 | |
| B34 | 99 | phases are written as Phase lines | HOLDS | where_time/columns/ran.rs:182,220 | |
| B35 | 100-101 | every actor's time twice, minutes and blocking minutes | HOLDS | task_time/book.rs:1-3,52-57 | |

## Section 3, minutes versus blocking minutes (lines 104-166)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| C1 | 108-109 | the ruling of 2026-11-25 under its heading | HOLDS | docs/process/process-decisions.md:268 | |
| C2 | 112 | the quotation is the GM's, verbatim | HOLDS | docs/process/process-decisions.md:273-278 | |
| C3 | 106-107 | each kind of work as minutes and blocking minutes | HOLDS | task_time/book.rs:1-3 | |
| C4 | 115 | blocking is a dependency | HOLDS | docs/process/process-decisions.md:282-283 | |
| C5 | 117-118 | rejected: a session's own idle waits summed | HOLDS | docs/process/process-decisions.md:280-281 | |
| C6 | 117-118 | it booked 949 minutes, half the working time | HOLDS | docs/process/process-decisions.md:281 | |
| C7 | 118 | it could exceed the clock | HOLDS | docs/process/process-decisions.md:281-282 | |
| C8 | 118-119 | rejected: the wall clock with nothing working | HOLDS | docs/process/process-decisions.md:282 | |
| C9 | 119 | it hides research a decision waits on | HOLDS | docs/process/process-decisions.md:282-283 | |
| C10 | 121 | the booking is task_time/book.rs | HOLDS | task_time/book.rs:1-3 | |
| C11 | 121-122 | it walks each main session's clock | HOLDS | task_time/book.rs:12-13 | |
| C12 | 122-123 | a wait goes to each task's work that ends last | HOLDS | task_time/book.rs:13-14 | |
| C13 | 123-124 | the walk descends into a builder's own time | HOLDS | task_time/book.rs:14-15 | |
| C14 | 124-126 | each task gets its own piece; sums can pass the clock | HOLDS | task_time/book.rs:30-33; task_time.rs:12-15 | |
| C15 | 125 | a wait with nothing in flight is booked by name | HOLDS | task_time/book.rs:15-16 | |
| C16 | 125-126 | work blocking no task is booked apart | HOLDS | task_time/book.rs:33-34,69-71 | |
| C17 | 128-129 | the tooling cannot tell a dependency from a target | HOLDS | docs/process/process-decisions.md:298-299 | |
| C18 | 131 | clue `Blocks: <feature> T<n>` | HOLDS | task_time/book/clue.rs:13-26 | |
| C19 | 131 | clue `Blocks: T<n>` | HOLDS | task_time/book/clue.rs:12,17 | |
| C20 | 131 | clue `Blocks: none` | HOLDS | task_time/book/clue.rs:11,16 | |
| C21 | 131 | read from a dispatch's prompt | HOLDS | event_log_hooks/fields.rs:245 | |
| C22 | 131-132 | read from a page session's brief | CANNOT-TELL | task_time/book.rs:22 ("a dispatch's or a page brief's `Blocks:`"), book.rs:107 | checked by this builder: HOLDS; no text change |
| C23 | 131-132 | parsed by task_time/book/clue.rs | HOLDS | clue.rs:1,10; fields.rs:49-52 | |
| C24 | 132 | a bare T<n> under the work's own feature | HOLDS | clue.rs:17 | |
| C25 | 133 | `L7R_BLOCKS=<feature>:T<n>` or none | HOLDS | fields.rs:38,55-60 | |
| C26 | 133-134 | recorded as the line's `blocks` | HOLDS | fields.rs:193 | |
| C27 | 134 | the writer is event_log_hooks/fields.rs | HOLDS | fields.rs | |
| C28 | 136 | the defaults are GUESSES held to "100% exact" | HOLDS | task_time/book.rs:24-25 | |
| C29 | 136-137 | a main session's time blocks the task its lines carry | HOLDS | task_time/book.rs:24-26 | |
| C30 | 137-138 | a builder's time blocks its own task, else its waiter's | HOLDS | task_time/book.rs:26-27 | |
| C31 | 138 | a run blocks its waiter's task | HOLDS | clue.rs:31-35 | |
| C32 | 138 | a review agent blocks its waiter's task | HOLDS | clue.rs:43-46 | |
| C33 | 138-139 | a background run only from when its waiter waits | HOLDS | task_time/book.rs:27-28 | |
| C34 | 139 | a page session or research pass blocks nothing unnamed | HOLDS | clue.rs:44,50-54 | |
| C35 | 139-140 | a stopped builder has no minutes | HOLDS | task_time/book.rs:17-18 | |
| C36 | 140-141 | a wait on it goes to its own work in flight | HOLDS | task_time/book.rs:18 | |
| C37 | 140-141 | else "builders: stopped, waiting to be resumed" | HOLDS | task_time/book/cats.rs:27 | |
| C38 | 143-144 | waiting on the GM out of the denominator | HOLDS | task_time.rs:7-9,400-405 | |
| C39 | 144-145 | the others are of the working time | HOLDS | task_time.rs:8-9,407 | |
| C40 | 145 | `is_gm` is in task_time.rs | HOLDS | task_time.rs:404 | |
| C41 | 145-146 | it leaves out "waiting on the soft cap" | HOLDS | task_time.rs:399,405 | |
| C42 | 146 | make where-time exists | HOLDS | Makefile:675 | |
| C43 | 146-147 | Stop to a GM prompt is "the GM" | HOLDS | where_time.rs:40,150-158 | |
| C44 | 147 | past an hour "the GM away" | HOLDS | where_time.rs:41,155-157 | |
| C45 | 147 | `IDLE_CAP_S` is in events.rs | HOLDS | events.rs:29 | |
| C46 | 147-148 | a gap ended by a notification is "waiting on work" | HOLDS | where_time.rs:37,152-163 | |
| C47 | 150 | landings apart: tiers.rs, book/tier.rs | HOLDS | task_time/tiers.rs:1; book/tier.rs:1 | |
| C48 | 151-153 | two sides, each its own denominator | HOLDS | task_time.rs:15-18 | |
| C49 | 152-153 | the landings' side is batches' and carries' cells | HOLDS | task_time.rs:17-18 | |
| C50 | 153 | a batch's gate blocks no task | HOLDS | task_time/book/tier.rs:17-18 | |
| C51 | 153 | it blocks the batch when waited on alone, foreground, a repair | HOLDS | task_time/book/tier.rs:18-21 | |
| C52 | 153-154 | the second tier's blocking expected near zero | HOLDS | task_time/book/tier.rs:13-14 | |
| C53 | 154 | a rise is the signal | HOLDS | task_time/book/tier.rs:14-15 | |
| C54 | 155 | cross-blocking is task_time/cross.rs | HOLDS | task_time/cross.rs:1-6 | |
| C55 | 155 | it is the one figure crossing the sides | HOLDS | task_time/cross.rs:3-6 | |
| C56 | 155-156 | minutes a task waited because a landing held the session | HOLDS | task_time/cross.rs:5-6 | |
| C57 | 156 | source: free trees not handed out during a landing | HOLDS | task_time/cross.rs:9-10 | |
| C58 | 156-157 | source: a refused handout, commit not carried | HOLDS | task_time/cross.rs:20-24 | |
| C59 | 157 | the larger of the two each second | HOLDS | task_time/cross.rs:30 | |
| C60 | 159 | working at once: 0, 1, 2, 3 or more | HOLDS | task_time.rs:557; book/window.rs:7-9 | |
| C61 | 160 | computed in book/window.rs, `at_once` | HOLDS | task_time/book/window.rs:9 | |
| C62 | 160-161 | a main session counts in its turn or run, never a wait | HOLDS | task_time/book/window.rs:23-27 | |
| C63 | 161 | an agent inside its spans | HOLDS | task_time/book/window.rs:36-40 | |
| C64 | 161 | a page session in its phases | HOLDS | task_time/book/window.rs:41-43 | |
| C65 | 163-164 | the falsifier is in the same section | HOLDS | docs/process/process-decisions.md:306-307 | |
| C66 | 164 | the falsifier: one time in ten | HOLDS | docs/process/process-decisions.md:306-307 | |
| C67 | 164 | then the clues or defaults are wrong | HOLDS | docs/process/process-decisions.md:307 | |

## Section 4, categories (lines 167-194)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| D1 | 171 | `tool_cat` maps a turn's tool | HOLDS | task_time/book/cats.rs:92 | |
| D2 | 171 | Read, Grep, Glob: reading code | HOLDS | cats.rs:94 | |
| D3 | 171-172 | Edit, Write, NotebookEdit, MultiEdit: writing code | HOLDS | cats.rs:95 | |
| D4 | 172 | Bash: running a command | HOLDS | cats.rs:96 | |
| D5 | 172 | Agent and Task: dispatching an agent | HOLDS | cats.rs:97 | |
| D6 | 173 | a gap ending at a Stop: writing its reply | HOLDS | cats.rs:98 | |
| D7 | 173 | any other tool: other tools (<tool>) | HOLDS | cats.rs:99 | |
| D8 | 173-174 | main session's and builders' apart | HOLDS | cats.rs:90,101 | |
| D9 | 174 | a tool's own run joins its turn's category | CANNOT-TELL | task_time/book.rs:7-8 ("A tool's own run joins its turn's category") | checked by this builder: HOLDS; no text change |
| D10 | 175 | `BUCKETS` in event_log_hooks/buckets.rs | HOLDS | buckets.rs:20 | |
| D11 | 175-176 | seven buckets, named | HOLDS | buckets.rs:20-169 | |
| D12 | 176-177 | `PRECEDENCE` in where_time/columns.rs | HOLDS | where_time/columns.rs:97 | |
| D13 | 177 | its order | HOLDS | where_time/columns.rs:97-105 | |
| D14 | 176-177 | the first in `PRECEDENCE` wins | HOLDS | where_time/columns.rs:123-132 | |
| D15 | 178 | Phase lines split compile, hook suites, map generation | HOLDS | where_time/columns.rs:423-432 | |
| D16 | 178 | a landing's gate split out | HOLDS | where_time/columns.rs:28-31 | |
| D17 | 179 | program classes in task_time/program.rs | HOLDS | task_time/program.rs:34 | |
| D18 | 179-180 | a wait loop: "wait loops (held open, no work)" | HOLDS | program.rs:18,38 | |
| D19 | 180-181 | the program classes listed | WRONG | program.rs:20,38-46: "wait loops on page sessions" and a scratch run.sh sweep, "map generation", missing | both added, "ten classes in all"; re-read HOLDS (program.rs:18-61, ten counted) |
| D20 | 180-181 | the classes are exactly those named | WRONG | as D19 | as D19 |
| D21 | 182 | `review_cat` gives a review agent's category | HOLDS | cats.rs:70 | |
| D22 | 182-184 | the eight review kinds | HOLDS | cats.rs:71-87 | the author's flagged list: all eight, none extra |
| D23 | 183 | the GM's filter is escalation-check | HOLDS | cats.rs:74 | |
| D24 | 184 | a subagent no kind claims is a builder | HOLDS | cats.rs:85 | |
| D25 | 185 | the waits: waiting on work, wait loops, the GM, the GM away, idle | WRONG | task_time/book.rs:426-449; cats.rs:13-29; segments.rs:63-64 | rewritten from the code: a wait on work goes to that work's categories; "waiting: nothing in flight" and its splits, "a monitor alone", the stopped builder's, the wait loops, the GM's three rows, "idle (over an hour)"; where-time's "waiting on work"; re-read HOLDS (rows 26-36 of the re-read) |
| D26 | 187 | `GROUPS` in task_time/beside.rs | HOLDS | task_time/beside.rs:313 | |
| D27 | 187-188 | pinned by `every_category_has_its_group` | HOLDS | task_time/sized_tests.rs:94-117 | |
| D28 | 188-189 | the seven groups | HOLDS | task_time/beside.rs:313-321 | |
| D29 | 189 | the GM's rows and a carry in no group | HOLDS | task_time/beside.rs:335-337 | |
| D30 | 190 | `BUCKET` maps a category to a column | HOLDS | where_time.rs:47,123 | |
| D31 | 191 | `COLUMNS` lists 24 | HOLDS | where_time.rs:93 | |
| D32 | 191-192 | the first and last columns named | HOLDS | where_time.rs:94-117 | |
| D33 | 190 | where-time and feature-report use these columns | CANNOT-TELL | feature_report.rs:21,226 (`where_time::columns_text`) | checked by this builder: HOLDS; no text change |

## Section 5, how the data is captured (lines 195-252)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| E1 | 199 | event-log-hooks is event_log_hooks.rs | HOLDS | event_log_hooks.rs:47 | |
| E2 | 199-200 | one JSON line a hook event | HOLDS | event_log_hooks.rs:2,9 | |
| E3 | 200 | the events: six named | WRONG | event_log_hooks.rs:48-57 also takes `PostToolUseFailure`; `ev` is the payload's | `PostToolUseFailure` added and `ev` named the payload's event; re-read HOLDS (event_log_hooks.rs:56-65,336-340) |
| E4 | 201 | the log's path | HOLDS | event_log_hooks.rs:10,453-468 | |
| E5 | 201 | `_unassigned.jsonl` with no feature | HOLDS | event_log_hooks.rs:468 | |
| E6 | 201 | never refuses, never prints | HOLDS | event_log_hooks.rs:3-4 | |
| E7 | 202-204 | the GM's 2026-10-10 words, quoted in the module | HOLDS | event_log_hooks.rs:7-8 | |
| E8 | 208 | `t` UTC | HOLDS | event_log_hooks.rs:10 | |
| E9 | 209 | `sid` | HOLDS | event_log_hooks.rs:339 | |
| E10 | 210 | `ev` | HOLDS | event_log_hooks.rs:341 | |
| E11 | 211 | `tool`, `id` | HOLDS | event_log_hooks.rs:347-348 | |
| E12 | 212 | `ms` | HOLDS | event_log_hooks.rs:356-357 | |
| E13 | 213 | `cat` by `BUCKETS` | HOLDS | event_log_hooks.rs:11,349 | |
| E14 | 214 | `make`, `makes` | HOLDS | fields.rs:186-201 | |
| E15 | 215 | `task`'s sources | HOLDS | event_log_hooks.rs:11-13 | |
| E16 | 216 | `fallback` | HOLDS | event_log_hooks.rs:13-14,565 | |
| E17 | 217 | `by` | HOLDS | event_log_hooks.rs:352-353 | |
| E18 | 218 | `agent`, `aid`, `manifest`, `unit`, `waiver` | HOLDS | fields.rs:238-268 | |
| E19 | 219 | `gm` | HOLDS | event_log_hooks.rs:360 | |
| E20 | 220 | `verdict` | HOLDS | event_log_hooks.rs:369-371 | |
| E21 | 221 | `blocks` | HOLDS | fields.rs:193,245 | |
| E22 | 222 | `bg` | HOLDS | fields.rs:288 | |
| E23 | 223 | `inflight` | HOLDS | fields.rs:290-305 | |
| E24 | 224 | `tok`, `ctx` | HOLDS | fields.rs:367,431-434 | |
| E25 | 225 | `path`, `old`, `new`, `heading`: path and digests | HOLDS | fields.rs:218-232: `heading` is a flag, not a digest | reworded: `heading` true where the new string is a heading alone; re-read HOLDS (fields.rs:227-229) |
| E26 | 227-228 | BgEnd's fields | HOLDS | event_log_hooks.rs:22-23,612-660 | |
| E27 | 228 | BgEnd written at the notification | HOLDS | event_log_hooks.rs:612-619 | |
| E28 | 229 | the model's time: PostToolUse to next PreToolUse | HOLDS | event_log_hooks.rs:24 | |
| E29 | 229-231 | measure event-log is event_log.rs | HOLDS | event_log.rs:24 | |
| E30 | 230 | `hook` | HOLDS | event_log.rs:37 | |
| E31 | 230-231 | `from-transcript` | HOLDS | event_log.rs:49 | |
| E32 | 231 | `refile`, make events-refile | HOLDS | event_log.rs:47; Makefile:650 | |
| E33 | 231 | `phase` | HOLDS | event_log.rs:48 | |
| E34 | 234 | the phase command's usage | HOLDS | event_log/phase.rs:35,40-100 | |
| E35 | 235 | written by event_log/phase.rs | HOLDS | event_log/phase.rs | |
| E36 | 235-236 | a Phase line's fields | HOLDS | event_log_hooks.rs:746-770 | |
| E37 | 236 | `nested` | HOLDS | event_log/phase.rs:18,113-114 | |
| E38 | 236 | `findings` | HOLDS | event_log/phase.rs:21,116-117 | |
| E39 | 236 | `crates` | HOLDS | rust/gate/crates/rustc/src/rustc/phase.rs:139,197 | |
| E40 | 237 | the checks' wrapper writes them | HOLDS | scripts/gates/closing-checks.sh:111 | |
| E41 | 237 | make land writes them | HOLDS | rust/gate/crates/land/src/land/phase.rs:31-56 | |
| E42 | 237 | make hooks-test, one a suite | HOLDS | Makefile:433-434 | |
| E43 | 237 | other recipes write them | HOLDS | Makefile:591; scripts/gates/static-run.sh:91 | |
| E44 | 237-239 | wake-calls-hooks is wake_calls_hooks.rs | HOLDS | rust/guard/src/guards/wake_calls_hooks.rs | |
| E45 | 238-239 | one coordinator-wake line a wake | HOLDS | wake_calls_hooks.rs:56,205-220 | |
| E46 | 239 | kind, `turns`, `calls` | HOLDS | wake_calls_hooks.rs:212-216 | |
| E47 | 239 | read by task_time/wakes.rs | HOLDS | task_time/wakes.rs:1-18 | |
| E48 | 241 | session transcripts' path | HOLDS | where_time/columns/spent.rs:19 | |
| E49 | 241-242 | subagent transcripts and meta.json | HOLDS | spent.rs:19,267,282 | |
| E50 | 242-243 | message id, model, time, usage | HOLDS | spent.rs:19 | |
| E51 | 243 | the one source of tokens and model calls | HOLDS | task_time/turns.rs:1-3 | |
| E52 | 244 | read by turns.rs and spent.rs | HOLDS | both exist | |
| E53 | 246 | the run log's path | HOLDS | rust/guard/shared/src/records.rs:4-27 | |
| E54 | 246-247 | elapsed seconds, scope, result, commit | CANNOT-TELL | rust/gate/crates/core/src/logs.rs:126-146 (`run_record`: target, scope, seconds, result, commit) | checked by this builder: HOLDS; no text change |
| E55 | 247 | a bypass log | HOLDS | audit.rs:2 | |
| E56 | 247 | the guard log's path | HOLDS | rust/guard/shared/src/log.rs:2 | |
| E57 | 247-248 | block, rewrite, reminder, escape | HOLDS | log.rs:16 | |
| E58 | 248 | the review ledger and its cost cells | HOLDS | rust/guard/shared/src/ledger.rs:1-4 | |
| E59 | 248 | the lane's log | HOLDS | rust/guard/shared/src/lane_wake.rs:25 | |
| E60 | 249 | the pool's log | HOLDS | rust/guard/shared/src/builder_queue.rs:94-95 | |
| E61 | 249 | the sampler's samples | HOLDS | sampler.rs:12 | |
| E62 | 197 | four sources | HOLDS | docs/guidance/process/measurement.md:199-246 | |

## Section 6, the reports, first half (lines 253-299)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| F0 | 255 | most reports only read; one that writes says so | WRONG | Makefile:653 (`SINCE=last`), 1093 (`WRITE=1`), 1104 (`OUT=`); turn_time.rs:247 (`--record`) | now names the targets whose work is writing and the four that write on an option, "most only read" dropped; re-read HOLDS (rows 47-53) |
| F0b | 256 | the measure crate's paths given whole | (re-read) | re-read WRONG: rows at 276, 277, 322 short | the three rows given whole; third reading WRONG on `sampler/report.rs` alone, given whole; fourth reading HOLDS (every section 6 path starts `rust/` and exists) |
| F1 | 262 | task-time's question | HOLDS | task_time.rs:1-20 | |
| F1b | 262 | landings apart; tokens by model | HOLDS | task_time/models.rs:1-5 | |
| F2 | 263 | task-progress's question | HOLDS | task_time/progress.rs:1-15 | |
| F2b | 263 | machine minutes, no blocking | HOLDS | task_time/progress.rs | |
| F3 | 264 | measure-compare | HOLDS | task_time/compare.rs:1-5 | |
| F4 | 265 | where-time, `BY=tick` | HOLDS | Makefile:677; where_time.rs:1-11 | |
| F5 | 266 | feature-report | HOLDS | feature_report.rs:9-14,280,345 | |
| F6 | 267 | turn-time's arguments | HOLDS | turn_time.rs:247-259 | |
| F6b | 267 | the least-squares fit | HOLDS | turn_time.rs:4-6 | |
| F6c | 267 | no make target runs it | HOLDS | Makefile (no `turn-time`) | |
| F7 | 268 | tree-idle | HOLDS | tree_idle.rs:1-15 | |
| F8 | 269 | pool-count | HOLDS | pool_count.rs:1-12 | |
| F9 | 270 | tier-counts, the knob's settings | HOLDS | tier_counts.rs:1-19 | |
| F9b | 270 | conflicts, waits, trees, load | HOLDS | tier_counts.rs:7-30 | |
| F10 | 271 | fixup-builders | HOLDS | fixup_builders.rs:1-14 | |
| F11 | 272 | fixup-prewarm | HOLDS | fixup_prewarm.rs:1-20 | |
| F12 | 273 | fixup-reruns | HOLDS | fixup_reruns.rs:1-13 | |
| F13 | 274 | coordinator-handover writes to l7r-handover/ | HOLDS | handover.rs:1-15 | |
| F14 | 280 | agent-census | HOLDS | agent_census.rs:1-8 | |
| F15 | 281 | review-cost | HOLDS | Makefile:1406 | |
| F16 | 282 | subagent-cache | HOLDS | trials/src/measure/subagent_cache.rs:1-3 | |
| F17 | 283 | wave-report | HOLDS | wave_report.rs:1-2 | |
| F18 | 284 | hook-output | HOLDS | hook_output.rs:1-12 | |
| F19 | 285 | reads | HOLDS | reads.rs:1-9 | |
| F20 | 286 | tool-yield | HOLDS | tool_yield.rs:1-11,441 | |
| F21 | 287 | guard-log | HOLDS | guard_log.rs:1-4 | |
| F22 | 288 | audit | HOLDS | audit.rs:1-3; Makefile:536-552 | |
| F23 | 294 | review-census | HOLDS | reviews/census.rs:1-5 | |
| F24 | 295 | review-yield | HOLDS | review_yield.rs:1-41 | |
| F25 | 296 | reviewer-calibration | HOLDS | reviews/calibration.rs:1-22 | |
| F26 | 297 | tier-findings | HOLDS | tier_findings.rs:1-3 | |
| F27 | 298 | fix-yield: did each fix save what it was meant to | HOLDS | fix_yield.rs:1-2 | |
| F27b | 298 | its measure's rate before its ruling and since | WRONG | fix_yield.rs:1-11,280,336: uses, interventions, misfires since the fix; five readings; no before-rate | rewritten from the module doc; re-read HOLDS (fix_yield.rs:8-11,280-311) |

## Section 6, the reports, second half (lines 300-356)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| G1 | 304 | test-times runs rustc times.rs | HOLDS | Makefile:1642-1644 | |
| G2 | 304 | each test alone, over 0.1 s listed | HOLDS | rustc/times.rs:1-2,23 | |
| G3 | 305 | cover-builds | HOLDS | Makefile:635-636 | |
| G4 | 305 | wall time, peak, tree, kills | HOLDS | cover_builds.rs:1-17,197 | |
| G5 | 306 | holder-peaks | HOLDS | Makefile:624-625 | |
| G6 | 306 | alone, beside no wide holder, upper bound | HOLDS | holders.rs:1,16-17 | |
| G7 | 307 | census | HOLDS | Makefile:662-663 | |
| G8 | 307 | tree, profile, crate, slot, origin | HOLDS | census.rs:1-20 | |
| G9 | 308 | sampler, -start, -stop | HOLDS | Makefile:845-850 | |
| G10 | 308 | a line every ten seconds | HOLDS | sampler.rs:12-14 | |
| G11 | 308 | into l7r-events/samples/ | HOLDS | sampler.rs:13-14 | |
| G12 | 309 | sampler-report is sampler's `report` | HOLDS | sampler.rs:23; sampler/report.rs | now named whole with `sampler/report.rs` (F0b) |
| G13 | 309 | a row per count of trees held | HOLDS | sampler/report.rs:1-15 | |
| G14 | 309 | memory, stalls, load, compilers, OOM kills | HOLDS | sampler/report.rs:2-5 | |
| G15 | 310 | callgrind.sh | HOLDS | Makefile:656-657 | |
| G16 | 310 | total instructions at a commit | HOLDS | scripts/measure/callgrind.sh:3-7 | |
| G17 | 311 | inline-census.sh | HOLDS | Makefile:488-489 | |
| G18 | 311 | inline Python sites in named groups | HOLDS | scripts/measure/inline-census.sh:3-18 | |
| G19 | 317 | work-budget | HOLDS | Makefile:29-30 | |
| G20 | 317 | 10, 20, 40, 80 households | HOLDS | trials/src/measure/work_budget.rs:3-19 | |
| G21 | 318 | work-budget-review | HOLDS | Makefile:35-36 | |
| G22 | 318 | held to its figure and twice its budget | HOLDS | work_budget_review.rs:1-9 | |
| G23 | 319 | budget-sheets reaches budget_change/ | HOLDS | Makefile:44-45 | |
| G24 | 319 | per-sheet budget, past twice it | HOLDS | budget_change/sheets.rs:1-11 | |
| G25 | 320 | fresh-tally | HOLDS | Makefile:1532-1533 | |
| G26 | 320 | failed share by form and cause | HOLDS | fresh_tally.rs:1-2 | |
| G27 | 321 | maps-moved | HOLDS | Makefile:227-228 | |
| G28 | 321 | moved against HEAD, else NOT COMPARED | HOLDS | maps_moved.rs:1-24 | |
| G29 | 327 | figures | HOLDS | Makefile:1036-1038 | |
| G30 | 327 | a moved count fails, a timing reported | HOLDS | figures.rs:1-6 | |
| G31 | 329 | no target runs push-check-times or measure spec | HOLDS | Makefile (no match) | |
| G32 | 329 | figures re-runs push-check-times | HOLDS | specs/449-rust-codebase/measurements.json | |
| G33 | 329-330 | push-check-times times each push check | HOLDS | push_check_times.rs:1-6 | |
| G34 | 330-331 | measure spec: ported measurement scripts | HOLDS | spec.rs:1-4 | |
| G35 | 330-331 | figures re-runs measure spec | HOLDS | specs/239-*/measurements.json:3 | |
| G36 | 335 | make done is the whole gate, tier 3 | HOLDS | Makefile:74 | |
| G37 | 335-336 | runstats: snapshot, failures, phases | HOLDS | Makefile:81-91; runstats.rs:1-6 | |
| G38 | 337 | the runtime ratchet, the median of green runs | HOLDS | Makefile:121-123; gatecost.rs:5-6 | |
| G39 | 337-338 | gatecost.rs, tree ratchet.rs | HOLDS | both exist | |
| G40 | 339 | make help lists every target | HOLDS | Makefile:558-559 | |
| G41 | 339 | help prints done's median | HOLDS | Makefile:560-562 | |
| G42 | 340 | make map draws one pool map | HOLDS | Makefile:214 | |
| G43 | 340 | then maps-moved | HOLDS | Makefile:216 | |
| G44 | 341 | hooks-test runs every suite | HOLDS | Makefile:360-372 | |
| G45 | 341 | one Phase line a suite | HOLDS | Makefile:428-434 | |
| G46 | 342-343 | events-refile re-files pre-451-T26 lines | HOLDS | Makefile:650-651 | |
| G47 | 342-343 | it prints its counts | HOLDS | Makefile:650 | |
| G48 | 344 | coordinator-handover in the first table | HOLDS | docs/guidance/process/measurement.md:274 | |
| G49 | 346 | step-back writes the arbiter's bundle | HOLDS | stepback_bundle.rs:1-2 | |
| G50 | 346-347 | time, dispatches, refusals, fix yields | HOLDS | stepback_bundle.rs:11-13 | |
| G51 | 349-350 | events.rs: every clone's log, deduplicated, in order | HOLDS | events.rs:1-5 | third reading WRONG: `event_logs` (events.rs:368-374) reads the one log in the common directory since 476 T79; the module doc's "every clone's" is stale (filed: T38); fourth reading WRONG on "one for every tree" (events.rs:374-381 returns one path); now "the one log in the git common directory that every tree writes to, and any transcript"; fifth reading HOLDS (events.rs:370-391,538-564) |
| G52 | 350-351 | lean.rs reads a few fields | HOLDS | lean.rs:1-4 | |
| G53 | 351 | for transcripts and event logs | HOLDS | lean.rs:6-8 | |
| G54 | 351-352 | task_phases.rs tells session's from subagents' | HOLDS | task_phases.rs:1-10 | |
| G55 | 352 | for feature-report and where-time | HOLDS | feature_report.rs:45; where_time.rs:33 | |
| G56 | 353-354 | regressions.rs: `REGRESSES=` per task landed | HOLDS | regressions.rs:1-9 | |
| G57 | 353-354 | for task-time and feature-report | HOLDS | regressions.rs:1-4 | |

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
| H9 | 365-366 | the source is a figure from these reports (performance-checklist.md) | CANNOT-TELL | docs/guidance/process/performance-checklist.md has no BENEFIT rule | now cites `make task-add`'s help line, 461 T220, and the checklist only for question 7; re-read HOLDS (Makefile:695; performance-checklist.md:52,59-60) |
| H10 | 366 | a plan section states whether a measurement decided it | HOLDS | docs/guidance/process/performance-checklist.md:59 | |
| H11 | 367-368 | the builder count is set from these measurements | HOLDS | docs/process/audits/builder-count.md:6,8 | |
| H12 | 368 | its four inputs | HOLDS | docs/process/audits/builder-count.md:6 | |
| H13 | 369 | tool-yield, fix-yield, review-census, review-yield exist | HOLDS | Makefile:611,615,1408,1529 | |
| H14 | 369-371 | efficiency-tooling.md section 8 | HOLDS | docs/guidance/process/efficiency-tooling.md:193,196 | |
| H15 | 372 | measurements under docs/records/measurements/<date>/ | HOLDS | docs/records/measurements/ | |
| H16 | 372-373 | decisions in process-decisions.md with falsifier | HOLDS | docs/guidance/process/performance-checklist.md:55-58 | |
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
| H35 | 391-392 | "turn" means three things | HOLDS | docs/guidance/process/measurement.md:82-89 | |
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

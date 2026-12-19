# measurement-doc-reading - part 1 of 3

Part 1 of [measurement-doc-reading.md](../measurement-doc-reading.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The opening and section 1 (lines 1-70)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| A1 | 8-9 | process-idents.md holds the self-assessment runs | HOLDS | docs/process/process-idents.md:79-81 | |
| A2 | 10-12 | facts read from the code as built, 479 T32, 2026-12-07 | CANNOT-TELL | git log: be24675412, 2026-12-07 | re-read HOLDS (git log of the file); the sentence now also names this audit |
| A3 | 11-12 | the reference table names a module and a test per concept | HOLDS | docs/process/measurement.md:444-470 | |
| A4 | 17-18 | spec-kit tasks live in specs/<NNN-slug>/tasks.md | HOLDS | specs/479-process-idents/tasks.md | |
| A5 | 22-23 | a builder works in a pool tree | HOLDS | Makefile:878 | |
| A6 | 23 | a builder ends by handing in one commit, make builder-done | HOLDS | Makefile:878 | |
| A7 | 24-25 | review agents: a plan review, a claims check, a pop-up check, a round arbiter | WRONG | task_time/book/cats.rs:70-87 (`review_cat`) | now "a plan review, a claims round, a record or pop-up check, the round arbiter ... section 4 lists the kinds"; re-read HOLDS (cats.rs:68-88) |
| A8 | 26-27 | a runner script starts a headless page session | HOLDS | scripts/pages/page-session.sh:2,12 | |
| A9 | 28-31 | landing, gate, lane, first and second tier | HOLDS | Makefile:799; docs/process/process-decisions.md:170 | |
| A10 | 30 | process-decisions.md has "Two tiers of checking" | HOLDS | docs/process/process-decisions.md:170 | |
| A11 | 32-33 | the hooks are the guard, rust/guard/ | HOLDS | rust/guard/ | |
| A12 | 33 | one hook writes the event log (section 5) | HOLDS | rust/guard/shared/queue/src/guards/event_log_hooks.rs | |
| A13 | 34 | make task-time and make land are root Makefile targets | HOLDS | Makefile:653,799 | |
| A14 | 34-35 | targets run l7r-gate through scripts/gates/l7r-gate.sh | HOLDS | Makefile:30-42 | |
| A15 | 36-37 | every clone shares /diagram/.git | HOLDS | /diagram/.git | |
| A16 | 42-44 | the GM's fifth message, 2026-11-27, in reviewer-notes.md | HOLDS | docs/process/reviewer-notes.md:103 | |
| A17 | 47 | the token-cost quotation is verbatim | HOLDS | docs/process/reviewer-notes.md:111 | |
| A18 | 50-54 | the blocking ruling's quotation, in "What counts as blocking time" | HOLDS | docs/process/process-decisions.md:268,302-303 | |
| A19 | 56-59 | the "supremacy" quotation at reviewer-notes.md line 268 | HOLDS | docs/process/reviewer-notes.md:268 | |
| A20 | 62-63 | root CLAUDE.md: when stuck, the next step is a measurement | HOLDS | CLAUDE.md:71 | |
| A21 | 63-64 | CLAUDE.md: a claim something cannot be done is settled by measuring first | CANNOT-TELL | CLAUDE.md:71 holds only the first sentence | sentence removed; now quotes CLAUDE.md:71 and docs/process/spec-kit-and-reviews.md:37, re-read HOLDS (verbatim); the parenthetical "the project's words, no words of the GM's" was CANNOT-TELL on the third reading (spec-kit-and-reviews.md:37 sits under a GM-dated heading) and is removed |
| A22 | 66-68 | efficiency-tooling.md: a profile put 78% of wall time in model turn latency | HOLDS | docs/process/efficiency-tooling.md:14-15 | |
| A23 | 66-68 | iterations are expensive in wall-clock time | HOLDS | docs/process/efficiency-tooling.md:10-14 | |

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
| B28 | 95 | the review-cost reader is reviews/ledger.rs | WRONG | ledger.rs:1-3 is the command; the reading is rust/guard/shared/records/src/ledger/cost.rs | now names both; re-read HOLDS (ledger.rs:73-125; cost.rs:1-8) |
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

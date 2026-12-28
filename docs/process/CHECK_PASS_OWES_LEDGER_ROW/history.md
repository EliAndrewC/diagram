## 2026-12-20: a workflow agent's subject is its task (495 T51)

- **Weighed**: the harness's own first line logged as each workflow agent's subject, so that `SUBJECT=` took none and a close-out
  wrote 0 rows (495 T51).
- **Taken**: `return_logged` and `row_from_reply`, the prompt read past that line, in the log and in the passes logged before.
- **Reopens**: the harness words that line another way.

## 2026-12-22: the card states the decision where the code does less (502 T70)

- **Weighed**: five places where the code does less than the decision: the session's own passes refused nowhere, another open task's
  pass left unasked at a push, a log line that is no JSON ending the logging, one row on `staging` answering two passes of
  equal cells, and judging agents newer than `CHECKS` left out of it.
- **Taken**: `push_refuses`, `own_tasks_only`, `return_logged` and `row_answers_pass` stand as decided, the code's faults filed as
  502 T71, 502 T72, 502 T73 and 511 T07.
- **Reopens**: one of the five is answered by a ruling and not by code.

## 2026-12-23: three of those faults are left as they are (502 T72, 502 T73, 511 T07)

- **Weighed**: each fault mended, or left. The three tasks were withdrawn on the GM's word of 2026-12-23, after the audit of the filings
  of 2026-12-22; their lines hold the reasons.
- **Rejected**: a log line that is no JSON skipped (502 T72): no such line stood in 10,064.
- **Rejected**: the newer judging agents added to `CHECKS` (502 T73): it would add rows while the owed ones go unwritten.
- **Rejected**: `staging`'s rows counted once each (511 T07): it needs two passes of identical cost, and loses one row.
- **Taken**: the rules of the card stand, `why.md` saying where the code does less.
- **Reopens**: a log line that is no JSON found in `check-passes.jsonl`. Set here, no source giving a trigger.

## 2026-12-23: the session's passes are asked at its filing (502 T71)

- **Weighed**: where the session's own passes are refused, now that every push is the lane's: 111 passes tied to no open task, dated
  2026-12-12 to 2026-12-21, had no row and no stop named them, beside 44 of 2026-12-22 and 190 of the day itself. And whether a push
  goes on leaving another open task's pass.
- **Taken**: `push_refuses`, the session's `make file-staged MSG=` refused on a pass older than a day (`FILING_WAIT_DAYS`, a GUESS), and
  a push that is not the lane's on every pass, as 371 FR-004 has it; `row_from_reply`, `BEFORE=`, a write of every session's old passes;
  `staging_row_counts`, a filing taking `staging`'s rows too. `own_tasks_only` stands: the lane's push asks for its own tasks' alone,
  since asking it for every task in flight would stop every batch (502 T71's plan section, decision A). The task's line offered that
  exemption to the GM; it was not put to him, and no ruling recorded it before that of 2026-12-25.
- **Rejected**: every pass at the filing, the day's own too, since most are of sessions still running, which write their rows at their end.
- **Rejected**: `COMMITTED=1` asked as well, a tool's own filing that the refusal would stop with nobody there to write the row.
- **Reopens**: `LEDGER_ROWS_OK` used at a filing more than 2 times over the span of the last 100 landed tasks (2%, a GUESS; a bound from
  above, each use taken as a task of its own).

## 2026-12-23: a commit does not wait for the list (commit 2a677c85c3)

- **Weighed**: the list of passes with no row run while each commit waits, against one that runs on by itself. The change was made
  by hand on the GM's word, as that commit records; no task holds it.
- **Taken**: `slow_listing_told_late`, its second and its hour both GUESSES; `why.md` has the timings.
- **Reopens**: a commit found to wait more than the second, or a list whose words no later commit showed.

## 2026-12-23: the ledger's readers are a list, not a test (501 T36)

- **Weighed**: a unit test that walked every source for a reader of the ledger (461 T136), against a check of the files a change touches.
- **Rejected**: the test: a new reader turned a promotion red, not the change that added it (check-3124 and check-3579).
- **Rejected**: a step of `make builder-checks`: every builder would pay for it (`docs/process/BUILDER_STEP_WEIGHED/`).
- **Taken**: `row_never_a_task_state`, asked at the push. The rule itself is the test's, unchanged.
- **Reopens**: no reader refused for what it read over the last 1,000 landed tasks (0%, a GUESS); `docs/process/audits/ledger-readers.md`
  asks the same by days.

## 2026-12-25: whose rule the readers' list is (528 T63's plan section, D6)

- **Weighed**: this decision and `FOREIGN_RED_EJECTS_NOTHING`, since the rows a taken-back change keeps are what the list protects.
- **Taken**: this one: the rule says what a row is, which every rule of this card rests on (D6; the survey's finding 09.31).
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: it says whose red takes a change back, not what is kept of it. This reason was set with the
  entry, and D6 does not hold it.
- **Reopens**: the rows of a change taken back no longer kept.

## 2026-12-25: the lane's push stays exempt from other tasks' passes (S85)

- **Weighed**: the lane's push asking for its own tasks' passes alone, as it has since 461 T122, against every pass, as 371 FR-004 has a
  push do, now that every push is the lane's.
- **Taken**: `own_tasks_only`, the exemption kept, and `push_refuses` worded for a push that is not the lane's. The coordinating session
  ruled it on 2026-12-25 (commit f132d9d11c, in S85's title); it is that session's ruling, and no words of the GM's record it. `why.md`
  has the reason.
- **Rejected**: every pass asked at the lane's push: one row missing for any task in flight would stop every batch (502 T71's plan
  section, decision A).
- **Reopens**: a pass older than a day found with no row that `make ledger-owed` does not name. Set here, the ruling giving no trigger.

## 2026-12-25: its escapes and false refusals reopen it by a share, not at one (S1732)

- **Weighed**: any one escape or false refusal, as the trigger stood, or a share of the last landed tasks, as `task_share_thresholds`
  (`docs/process/process-format.md`) asks. One case says nothing of how the decision works.
- **Taken**: more than 2 of the last 100 landed tasks, the line this file already gives `LEDGER_LINT_OK` and `LEDGER_ROWS_OK` each, now
  for both together and the refusals where no row was owed.
- **Rejected**: 10%, the line most decisions with an escape have: it would stand looser than this file's own.
- **Measurements**: by the method of `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1719-escape-triggers/`.
  - 1 escape in the seven days to 2026-12-25T22:00Z over 1,510 landed tasks, none in the newest 100. Refusals where no row was
    owed were not counted.
- **Reopens**: the line passed by escapes that were each right, which would say the line is too tight.

## 2026-12-26: a write that names its passes takes any session's (S1340)

- **Weighed**: a further attempt after 395, 451 T151, 495 T51, 502 T71, not enough because of a plain bug: 495 T51 made a close-out's head
  match its passes and 502 T71 let a write by date past the session, and a write that names its passes was still kept to the running one.
  A close-out stopped and finished by a second builder wrote 0 of its 7 rows on 2026-12-24 (522 T11): the passes were the first builder's.
- **Taken**: `row_from_reply`, `SUBJECT=` and `AGENT=` take the passes they name from every session, so a tier-cycle or spec-cycle
  resumed elsewhere is mended too. The narrowing to the feature `WRITE=` names (395) is lifted for such a write alone: its writer names the
  passes it acted on, so no row claims another feature's place.
- **Rejected**: `BEFORE=<tomorrow>` in the close-out's command alone: it mends one of the three cycles that write so, by a date that
  means nothing there.
- **Reopens**: a filtered write found to have put its words on another cycle's pass.

## 2026-12-26: a check that counts its findings is read by its counts (S1447)

- **Weighed**: a further attempt after 477 T93, 477 T98, 489 T88 and 527 T08, not enough because 489 T88 mended the class of a verdict
  rightly read alone, and the others each taught the reader one more wording and left
  its search for a verdict word first. A check quotes the words it judges, so 3 of the 5 rows of 524 T59 said FAITHFUL and `nothing`
  over 1 to 4 findings.
- **Taken**: `row_from_reply`, the counts a check's reply opens with are read before any word, for the 13 checks that open so; a label or
  prose the reader does not know, or an EDIT the reply writes out, reads as findings.
- **Rejected**: the two checks of the close-out alone: `translation-check` counts its passes under the label FAITHFUL, and 42 of its
  replies with a finding were read as FAITHFUL.
- **Measurements**: on 2026-12-26, 443 of the ledger's 3,099 rows with a counted finding gave a clean verdict.
- **Reopens**: a check's reply with a finding logged clean.

## 2026-12-26: the old rows that called findings clean are put right (S2096)

- **Weighed**: a further attempt after 477 T96, 526 T01, not enough because each put right only the rows before it, 89 of `message-check` and
  3 of one close-out. S1447 mended the reader for new rows and left the old ones to this task.
- **Taken**: `row_from_reply`, 463 rows filled in from a reply now say `findings`, and `judgment` where they said `nothing`: 441 whose own
  finding cell counts a finding, 22 whose reply does where the cell was cut short or shows a clean bundle first.
- **Rejected**: the readers of the ledger taught to doubt such a row: each of them would need it, and the file would still say it.
- **Measurements**: `translation-check`'s rows with a finding went from 14 to 470 of its 939 in `make review-census`.
- **Reopens**: a row of before 2026-12-27 found clean over a finding its agent's kept reply counts.

## 2026-12-26: a ledger that cannot be read is refused as that (S1676)

- **Weighed**: no further attempt: the entry of 2026-10-01 (294) is about rows written without their cells, another trouble. A plain
  bug: the guard refused a ledger it could not read, as meant, but in the words for a short row, over an empty list.
- **Taken**: `row_complete`, the refusal of an unreadable ledger has words of its own, naming the month file and the error, and a log
  rule of its own, `ledger-unreadable`. The same commits are refused as before and the same escape passes them; the card now says so.
- **Rejected**: such a commit let through: whether its rows are whole cannot be told.
- **Measurements**: none in the guard log could be told from a short row; a test on the old code showed the wrong words.
- **Reopens**: a refusal of a ledger that could not be read which does not name the file.

## 2026-12-27: a reply that gives no verdict is a row with none (S2157)

- **Weighed**: a further attempt after 477 T93, T96 and T98, 526 T01, 527 T08, S1447 and S2096, not enough because they mended the replies that open with counts, a NOT
  in markup and the rows of those. The reader still took a verdict word from a reply that says it gives none and names the words it does not give. 33 rows said FAITHFUL, CLEAR, BLOCKED, findings or `see reply` over such a reply.
- **Taken**: `row_from_reply`: such a reply's row says `no verdict`, class `nothing`, as do the 33 older rows, put right once.
- **Rejected**: the words sought anywhere in the reply, since one that rules on 16 of 17 blocks says so of the last.
- **Reopens**: a row with a verdict over a reply that gives none, in an opening the reader does not know.

## 2026-12-28: a hand-in writes its own passes' rows, and none where it finds no ledger (S1926)

- **Weighed**: no further attempt: 503 T67's move and S1923's clearing dealt with where the rows stand, not with who writes them. On 2026-12-26 hand-ins
  run on a build from before the ledger's move found none at the old path and wrote every pass since October there, 9,982 rows under
  S1900's name alone. Two causes: an absent ledger was read as an empty one, and a standalone hand-in, whose records' directory carries
  no feature number to trace, took every session's passes.
- **Taken**: `no_ledger_no_write`, whichever of the build and the tree is the older; `own_tasks_only`, the writer held to the split its refusal
  already asks.
- **Rejected**: the old path read as well: a build from before a move cannot know the new one.
- **Rejected**: the hand-in refused: its builder can mend neither the build nor the move, and the landing writes the rows it lacks.
- **Reopens**: a ledger folder that a hand-in made anew, or a standalone hand-in's row for a pass of another task.

## 2026-12-28: a commit's notice is one line, once while unchanged (S139)

- **Weighed**: the notice with its first row and the open tasks' line at each commit, against one line, said once a session.
- **Taken**: `commit_told` and `notice_once_unchanged`. Of 2,620 notices of 2026-12-21 to 2026-12-28, 972 gave a count that the session's
  transcript had not just been given.
- **Rejected**: no notice at all: the filing's refusal comes a day later, when the session that ran the check may have ended.
- **Reopens**: `make file-staged` refused under `push_refuses` more often than before, for passes of a session that was told once.
- **Measurements**: F494's `measurements/2026-12-25/494-t15-hook-output-cost/results.md`;
  `measurements/2026-12-28/s139-notices/results.md`.

## 2026-12-28: which check agents need to exist (S2603)

- **Weighed**: the GM asked which of the agents need to exist at all. Each of the 51 files of `.claude/agents` was judged on its runs,
  its price, who asks for it and what the records hold of what it changed.
- **Taken**: none is ended on our own reading. Three become scripts or are renamed by tasks of their own (close-out-runner,
  spec-cycle, coverage-check), the arbiter's first part is measured, and `record-style`, its feature closed, is kept: its finds are
  over the bars of `PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds` (it is idle only while research is off), so the GM is told,
  not asked (escalation-check, 2026-12-28).
- **Rejected**: ending an agent for running 0 times, where maps and research are on hold; joining pairs that differ in model or in
  what they are blind to.
- **Reopens**: an agent started on no occasion for 30 days after maps and research are back on.
- **Measurements**: `measurements/2026-12-28/s2603-check-agents/results.md`: the table of the 51, with `runs.py`.

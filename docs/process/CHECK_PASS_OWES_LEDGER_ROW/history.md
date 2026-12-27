## 2026-10-01: a measured row carries its cells (294)

- **Weighed**: whether the ledger's total can be read by a script or stays an impression: 7 of 133 settlement-review rows had a wall
  time and none a token count (294 spec, User Story 7), and the author-missed column was empty from 2026-09-27 (294 spec, R0).
- **Taken**: `row_complete`, a commit of a row without cost, class or check refused (294 spec, User Story 7), and one whose
  author-missed cell is not filled with it (294 T31).
- **Reopens**: `LEDGER_LINT_OK` used more than 2 times over the span of the last 100 landed tasks (2%, a GUESS; a bound from above,
  each use taken as a task of its own).

## 2026-10-10: every pass owes its row (371)

- **Weighed**: which passes owe a row, what answers one, and where it is asked. The GM's words are in 371's `request.md`; feature 328 ran
  26 glyph checks and wrote none of their rows (371 spec, Summary).
- **Taken**: `return_logged`, `row_answers_pass`, `commit_told` and `push_refuses`: every check the ledger names, each return a pass,
  answered by its check and cost cells, told at a commit and refused at the push.
- **Rejected**: the map reviews alone, since record and plan checks were 60% of the table's rows (371 spec, round 1).
- **Rejected**: a match on date and subject, which cannot tell two rounds of one day apart (371 spec, round 1).
- **Rejected**: one pass an agent, which dropped a resumed agent's first return (371 plan review, round 2).
- **Reopens**: `LEDGER_ROWS_OK` used more than 2 times over the span of the last 100 landed tasks (2%, a GUESS; a bound from above,
  each use taken as a task of its own).
- **Measurements**:
  - `measurements/results/2026-12-22T23-18-52Z/` - of 9,710 passes logged since 2026-10-11, 547 had no row in `staging`'s ledger, 436 of them the day's own and 111 from
    2026-12-12 to 2026-12-21; `LEDGER_ROWS_OK` was used 5 times and `LEDGER_LINT_OK` once since 2026-10-10.

## 2026-10-18: a plan review's row is written by the tooling (385 T72)

- **Weighed**: who writes the row of a review that records its own verdict: 81 `make ledger-owed WRITE=` calls were run by hand in one
  day, nearly all for these, and two landings were refused for one (385 T72's plan section).
- **Taken**: `row_from_reply`, the tooling writes a recorded plan review's row; any other check's still needs the session's word on
  what was acted on. Its other half, `WRITE=`, is 385 FR-019's.
- **Reopens**: a check other than the plan review begins to record its own verdict.

## 2026-10-18: a tooling landing asks first (385 T53)

- **Weighed**: `make land-tooling` learning of an owed row from the push, after its other checks, or before them.
- **Taken**: before them (`push_refuses`), on the ledger as committed; the round arbiter's fix (385 T53).
- **Reopens**: the push's ledger row is asked before every other check there too.

## 2026-10-19: a write naming a feature takes that feature's passes (395, the round arbiter's ruling on `hour:395@1`)

- **Weighed**: `WRITE=` with a feature's specs directory writing every owed pass, or only those traced to that feature.
- **Rejected**: every owed pass: a row written for another feature's pass would claim this feature's file as where it was acted on (the
  opening comment of `ledger_passes/trace.rs`).
- **Taken**: `row_from_reply`, the passes traced to the feature, the rest left owed: the ruling's tooling fix (395's
  `gm-review.jsonl`), built in commit 3ca27fe1a2.
- **Reopens**: a feature's own pass that no write of that feature takes. Set here, no source giving a trigger.

## 2026-11-21: a plan review's row is refused by hand (451 T105)

- **Weighed**: one row written by the session in its tree and again by the landing: the T82-T101 landing had the same four rows on
  both sides and the session's tree could not take the tip (451 T105).
- **Taken**: `row_from_reply`, `WRITE=` refuses a recorded plan review's row, the tooling its one writer.
- **Reopens**: a recorded plan review's row is written by no tool again.

## 2026-11-22: another open task's pass is left to it (451 T147, T157, T231, T305)

- **Weighed**: a landing refused on passes of tasks it does not land, whose rows nothing could write before those tasks landed: first
  another feature's plan reviews (451 T147), then other tasks' record checks (451 T157), then a builder's message-check, which
  refused one landing once and another three times (451 T305).
- **Weighed**: a page session's pass, whose brief named its task by a session step and not by its id, so 19 passes of one open task
  refused another's landing (477 T95).
- **Taken**: `own_tasks_only`, a pass owed by the landing of the task it ran for, read the same way by the refusals, the writes and the
  listing (451 T231). No ruling then allowed a push to let such a pass by, so `push_refuses` stood as decided (371 FR-004), the code's
  difference filed in 502 T71; the lane's push has one since 2026-12-25.
- **Rejected**: `LEDGER_ROWS_OK` as the route, which the landing's first pass does not take (451 T157).
- **Reopens**: a landing is refused on a pass of a task it does not land.

## 2026-11-22: a workflow agent's row is its session's (451 T151)

- **Weighed**: 35 passes of check waves that no write traced to the session that ran them, so they stayed owed with no writer.
- **Taken**: `row_from_reply`, a workflow agent's pass is the launching session's, its row filled from the run's journal.
- **Reopens**: a workflow agent's pass is owed that no session's write takes.

## 2026-11-23: a commit's notice is one row (451 T170)

- **Weighed**: every owed row printed at each commit, or a count: a notice ran to 7,547 characters (451 T170's comment in
  `ledger_passes.rs`).
- **Taken**: `commit_told`, the count, the first row and the command that lists all.
- **Reopens**: a session is refused at a push for a pass no notice of its commits counted.

## 2026-11-28: a lane batch and a hand-in answer for their own tasks (461 T122, T124)

- **Weighed**: a batch and a builder's hand-in stopped by the session's own passes, which only the session can write: batch 461-7
  stopped twice (461 T122), and T122's own hand-in once (461 T124).
- **Taken**: `own_tasks_only`, the session's passes left to the session's own push, counted in a note.
- **Rejected**: the lane's variable read alone, or any variable for a hand-in: one anyone can set is an unrecorded escape (461 T124's
  comment in `left/hand_in.rs`).
- **Reopens**: the session's own push no longer comes, as the 2026-12-22 run shows; filed as 502 T71.

## 2026-11-29: a write takes the passes it names (461 T166, 464 T87)

- **Weighed**: 58 rows repeated an earlier row's pass under another acted-on cell, a pass written by two writers (461 T166); and
  `WRITE=` wrote every owed pass under one description, so the `spec-cycle` and `tier-cycle` agents could write theirs only when
  every listed pass was their own (464 T87).
- **Taken**: `row_from_reply`, a write by hand leaves another open task's pass, and `SUBJECT=` or `AGENT=` names the passes.
- **Reopens**: one pass stands in two rows again.

## 2026-12-07: one row answers one pass (477 T80)

- **Weighed**: two message-checks with the same cost cells read as answered by two older rows, so neither got a row (477 T80).
- **Taken**: `row_answers_pass`, the rows counted by their cells and each spent once.
- **Rejected**: a match on the agent's id, the task's other choice: a row carries none (the comment of `unanswered`, `settle.rs`).
- **Reopens**: the measured table gains a column naming the agent.

## 2026-12-07: a knob of the check state's read kept here (481 T15)

- **Weighed**: the knob kept here, where 481 T15 sorted it by its folder, or moved to the decision that owns the check state's read.
- **Rejected**: the move: 502 T75, filed for it, was withdrawn on the GM's word of 2026-12-23, since it moves one comment.
- **Taken**: `state_read_chunk`, 64 KiB, a GUESS (451 T508), kept here.
- **Reopens**: a change to how the check state is read, which would weigh the knob again. Set here, no source giving a trigger.

## 2026-12-09: the notice builds nothing (477 T284)

- **Weighed**: a stale gate rebuilt inside the commit's hook, 45.0 and 49.9 s (477 T284's comment in `ledger_hooks.rs`), or the notice
  worded by the binary there is.
- **Taken**: `commit_told`, the binary there is, no notice where there is none. The GM's words in 477 T284's line, that the hooks still
  took a really long time, asked for the cut; that a tree with no binary is told nothing is the task's own choice under them, the
  notice refusing nothing (commit 7530be67f6).
- **Reopens**: a tree commits with no gate binary built.

## 2026-12-13: the hand-in carries the rows (486 T09)

- **Weighed**: the landing writing ledger rows onto main, or the rows riding with the work.
- **Taken**: `row_from_reply`, written by the hand-in into its commit or by `make file-staged`, the landing checking and writing none; and
  `staging_row_counts`, so that a row filed there answers the landing. `make land-tooling` still writes its own in its one commit.
- **Reopens**: a landing is refused on a row that stands on `staging`.

## 2026-12-16: a stand-in owes the typed check's row (485 T147)

- **Weighed**: whether a close-out stage run as a general-purpose agent, its type missing in an older session, owes a row (485 T147).
- **Taken**: `return_logged`, logged under the check whose agent file it was told to act as; a stand-in for no check owes none.
- **Reopens**: a check is dispatched as a stand-in under another opening line.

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

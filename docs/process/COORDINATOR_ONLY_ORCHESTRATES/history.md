## A guard on the session's calls, or its promise to hand work off (2026-11-28, 461 T129)

- **Weighed**: the session's own undertaking to hand amendments, code and carries to agents, made after it wrote two amendments
  through ten review rounds and hand-landed five changes that day, against a guard refusing those calls.
- **Taken**: the guard, since the undertaking held nothing the next session reads. Replayed before landing on the day's 817
  main-session Bash, Edit and Write calls: 110 refused (49 spec or plan writes, 37 code writes, 24 carries), 707 passed; none of
  the 11 request.md appends, 27 task filings, 12 port-talk notes and 5 tasks.md edits refused; 1 held write missed, a `git apply`
  of 462's plan.md at 17:03:53Z.
- **Reopens**: the escapes used as routine (escapes recorded over the last 50 landed tasks above 10% of those tasks, the escapes
  by `make guard-log GUARD=coordinator`, the tasks by main's tick commits in the same span; `docs/process/audits/coordinator-guard.md`),
  or the agent's amendments taking more review rounds than the session's own (over a quarter of its last 20 amendments taking more
  than five rounds, by the specs' Review history lines); each figure a GUESS.
- **Measurements**:
  - `measurements/results/2026-12-09T15-33-17Z/` - the guard's firings since 2026-11-28 by event and case (483 T06): 663, of them
    187 refusals and 476 escapes (253 `coordinator-edit-ok`, 181 `carry-here-ok`); not yet weighed against this entry's Reopens
    (483 T10).

## Every main session, or only one with a builder pool (2026-11-28, 461 T129)

- **Weighed**: holding every main session, or only one with a builder pool.
- **Taken**: only one with a pool, `pool_required`, for the reason why.md gives; pool-idle's guard draws the same line. No figure.
- **Rejected**: every main session.
- **Reopens**: a session without a pool found doing builder work it could have handed off, as a pool of its own would.

## The Edit tool's escape: a token in the text, or a permit opened from Bash (2026-11-28, 461 T129)

- **Weighed**: a marker inside the edited text, as other guards take.
- **Rejected**: it would stand in the spec or file written.
- **Taken**: a reason stated in any Bash command opens the Edit and Write tools for `PERMIT_SECONDS` (600), a GUESS, no figure
  behind it.
- **Weighed**: one escape for both carries and writes.
- **Taken**: two, `CARRY_HERE_OK` and `COORDINATOR_EDIT_OK`: the repairs after a carry are writes, a different act from the carry,
  so each escape counts its own; 12 of the replay's 110 refusals were such repairs (10 plan.md, 2 code).
- **Rejected**: one escape, under which a carry's token would pass those repairs as the carry.
- **Reopens**: guard-log showing permits used past their reason, or repairs refused that one token would have passed.

## Rule `carries` in the gate's carry beside `LAND_HERE_OK`, or in the hook (2026-11-28, 461 T129)

- **Weighed**: refusing a carry inside `make carry`.
- **Rejected**: only a hook's payload tells the main session from a subagent. No figure.
- **Reopens**: the gate learning which session runs it.

## Git writes: none, some, or all of them (2026-11-29, 461 T148)

- **Weighed**: at 461 T129, reading no git write (their paths lie in git's objects or a patch, so seeing them means running git in
  the hook), the two forms a command can spell (`apply <file>`, `checkout <rev> -- <path>`), or all. T129 took none, since a guard
  seeing some reads as seeing all, and left T148 to see them if the escapes were found gone around.
- **Taken**: all - a git write's files judged as an Edit's, and `git merge` and `git cherry-pick` joining `carries`.
- **Reopens**: a git form found writing a held file unseen, or the hook's cost per call rising past what a carry saves.
- **Measurements**:
  - `measurements/results/2026-11-29T17-29-52Z/` - the main session's git writes over its 893 Bash calls since the guard stood,
    from its transcript (`git-writes.py`), the guard log and the clone's reflog: 90 git writes, of which 4 single-file writes of a
    held file and 37 merges writing 431 held paths passed with no escape and no log row, while 41 escapes were still logged, so
    the guard was blind to git.

## An amendment's review loop: the session's turns, or one agent's dispatch (2026-11-30, 464 T84)

- **Weighed**: `spec_and_plan_writes` refusing the session's writes while the session still drove each review round, six turns a
  review.
- **Taken**: one `spec-cycle` dispatch running the loop to FAITHFUL and returning a line. Of the replay's refusals, 8 were a first
  spec or a Review history line, which the agent takes too.
- **Reopens**: an amendment the agent cannot carry to FAITHFUL without the session.

## The session's writes: a list of what it keeps, or of what it may not touch (2026-11-30, 461 T255)

- **Weighed**: widening the refused list file by file, against refusing every write but the session's own files.
- **Taken**: the allow-list, after the session wrote `docs/process/audits/lane-end-carry-tries.md` itself on 2026-11-30 while
  `spec_and_plan_writes` and `code_writes` stood. No figure.
- **Reopens**: a file the session keeps found needing a builder's review, or a kept file whose hand fix recurs with no task
  automating it.

## Scripts over the logs: refused past a line count (2026-11-30, 461 T255)

- **Weighed**: reading the logs freely, or refusing any script over them.
- **Taken**: a one-line read free, a script past `ONE_LINE_COMMANDS` (2) commands refused to a measurement agent - a GUESS, no
  figure, after the session computed task-time and lint figures by hand that morning.
- **Reopens**: a refusal of a read the session needed in its own context, or long log scripts passing under the count.

## The shell's writes under the same list, a git discard left free (2026-11-30, 461 T260)

- **Weighed**: judging the shell only for the held paths of `spec_and_plan_writes` and `code_writes`.
- **Rejected**: a heredoc or redirect into `docs/process/audits/` passed where the Edit tool was refused. No figure.
- **Taken**: the shell under the same list; a git discard puts the committed text back, so it was left free.
- **Reopens**: a discard found used to write something new.

## A hand-briefed builder in the coordinator's tree (2026-12-02, 470 T13)

- **Weighed**: holding it at the dispatch (its first Edit or Write judged by the dispatch record), refusing the clone's edits to
  any subagent without a brief marker, or recording why not. Of 357 hand dispatches of 2026-11-20 to 27 that wrote source naming
  no pool tree, the STOP POINT rule refused 23 and missed 334 (331 before that line existed).
- **Taken**: the coordinator's tree's files refused to a subagent whose dispatch carried no `BUILDER-BRIEF` line,
  `BUILDER_BRIEF_OK` its escape: a rule reading the dispatch cannot see a builder whose prompt names nothing, as the 334 missed
  ones did, while every builder's edit of the tree is seen, and a reader, judged by no edit, is never refused.
- **Reopens**: a reader refused, or a builder getting a brief line without `make builder-brief`.

## Scratchpad files: the Read tool refused, a Bash read free (2026-12-04, 470 T102)

- **Weighed**: leaving the Read tool free.
- **Rejected**: a file it read is re-attached whole after every compaction; on 2026-12-04 four stale scratchpad files, 20,886
  bytes, came back into the session's context a day after they were read.
- **Taken**: the main session's Read of a scratchpad file refused to `cat` or `sed -n`, a subagent's left free, `SCRATCH_READ_OK`
  a ten-minute permit for an image.
- **Reopens**: `SCRATCH_READ_OK` used for a file that is not an image in over 10% of the last 50 landed tasks, a GUESS.

## A small doc edit: a builder task, the escape, or a route the guard names (2026-12-09, 477 T273)

- **Weighed**: a builder task per doc tweak (477 T272 sent a three-line note through a brief, a builder, its checks and a
  hand-in), the escape (it counts against the falsifier), or letting a small Edit of a `.md` doc through, filed onto `staging` by
  `make file-staged`.
- **Taken**: the small Edit, at most `SMALL_LINES` (6) lines and `SMALL_BYTES` (1,200) bytes a side, both GUESS: the live case
  was four lines, six leaves room for a sentence rewrapped, and 1,200 bytes is six lines of the docs' wrap.
- **Rejected**: a Write or shell write (only an Edit states its old and new text); a changed quotation, a generated file, a pool
  map's notes and a fixture; and offering the route on a file refused for what it is (message-check failed that wording).
- **Reopens**: a doc edit filed so that a later check refuses or reverts, or the knobs passing an edit a builder's review would
  have caught.

## The first entry's Reopens: counts in calendar time, or a share of tasks (2026-12-11, 483 T15)

- **Weighed**: the thresholds as first set, three escapes in a day and a weekly median above five review rounds, against shares
  of a window of recent work.
- **Taken**: shares of tasks - escapes above 10% of the last 50 landed tasks, and over a quarter of the agent's last 20 amendments
  taking more than five rounds; each N and share a GUESS, no figure behind it.
- **Rejected**: counts in calendar time: the guard's 476 escapes of 2026-11-28 to 12-09 (the run below the first entry) average
  over 40 a day, thirteen times the three-a-day line, which on this guard reads its pace of work and not a misuse.
- **Reopens**: a window too short to hold one escape at the work's pace, or a share that a known misuse of the escapes stays under.

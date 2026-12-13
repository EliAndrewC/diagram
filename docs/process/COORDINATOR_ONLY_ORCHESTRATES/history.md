## A guard on the session's calls, or its promise to hand work off (2026-11-28, 461 T129)

- **Weighed**: the session's own undertaking to hand amendments, code and carries to agents, made after it wrote two amendments
  through ten review rounds and hand-landed five changes that day, against a guard refusing those calls.
- **Rejected**: the undertaking: it held nothing the next session reads.
- **Taken**: the guard, for the reason why.md opens with. Replayed before landing on the day's 817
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
- **Taken**: a permit opened from Bash, `edit_permit`, for the reason why.md gives; `PERMIT_SECONDS` (600) a GUESS, no figure
  behind it.
- **Weighed**: one escape for both carries and writes.
- **Taken**: two, `CARRY_HERE_OK` and `COORDINATOR_EDIT_OK`, `escapes_separate`, for the reason why.md gives; 12 of the replay's
  110 refusals were such repairs (10 plan.md, 2 code).
- **Rejected**: one escape: the 12 repairs were shell writes (a script stripping the conflict markers), which the Edit tool's
  permit does not cover, so one escape would need a second permit store read on every shell write.
- **Reopens**: guard-log showing permits used past their reason, or repairs refused that one token would have passed.

## Rule `carries` in the gate's carry beside `LAND_HERE_OK`, or in the hook (2026-11-28, 461 T129)

- **Weighed**: refusing a carry inside `make carry`.
- **Rejected**: only a hook's payload tells the main session from a subagent. No figure.
- **Taken**: the hook, `carries` judged on its payload as `main_session_alone` is.
- **Reopens**: the gate learning which session runs it.

## Git writes: none, some, or all of them (2026-11-29, 461 T148)

- **Weighed**: at 461 T129, reading no git write (their paths lie in git's objects or a patch, so seeing them means running git in
  the hook), the two forms a command can spell (`apply <file>`, `checkout <rev> -- <path>`), or all. T129 took none and left T148
  to see them if the escapes were found gone around.
- **Rejected**: the two forms alone: a guard that sees some git writes and not others reads as one that sees them all.
- **Rejected**: none, as T129 had it: the run below found the guard blind to git.
- **Taken**: all, `git_writes`, for the reason why.md gives, and `git merge` and `git cherry-pick` joining `carries`.
- **Reopens**: a git form found writing a held file unseen, or the hook's cost per call rising past what a carry saves.
- **Measurements**:
  - `measurements/results/2026-11-29T17-29-52Z/` - the main session's git writes over its 893 Bash calls since the guard stood,
    from its transcript (`git-writes.py`), the guard log and the clone's reflog: 90 git writes, of which 4 single-file writes of a
    held file and 37 merges writing 431 held paths passed with no escape and no log row, while 41 escapes were still logged, so
    the guard was blind to git.

## An amendment's review loop: the session's turns, or one agent's dispatch (2026-11-30, 464 T84)

- **Weighed**: `spec_and_plan_writes` refusing the session's writes while the session still drove each review round, against
  one agent's dispatch. The session drove the rounds because 461 T129's amendment agent only drafted: as T129 built it, a
  subagent could not dispatch, so the session dispatched `spec-fidelity` and sent each verdict back to the agent to apply.
- **Rejected**: the session driving the rounds: six of its turns a review.
- **Taken**: one `spec-cycle` dispatch, for the reason why.md gives under `spec_and_plan_writes`. Of the replay's refusals, 8 were
  a first spec or a Review history line, which the agent takes too.
- **Reopens**: an amendment the agent cannot carry to FAITHFUL without the session.

## The session's writes: a list of what it keeps, or of what it may not touch (2026-11-30, 461 T255)

- **Weighed**: widening the refused list file by file, against refusing every write but the session's own files.
- **Rejected**: widening file by file: the session wrote `docs/process/audits/lane-end-carry-tries.md` itself on 2026-11-30, a
  file no refused list named, while `spec_and_plan_writes` and `code_writes` stood.
- **Taken**: the allow-list, `other_writes`, for the reason why.md gives. No figure.
- **Reopens**: a file the session keeps found needing a builder's review, or a kept file whose hand fix recurs with no task
  automating it.

## Scripts over the logs: refused past a line count (2026-11-30, 461 T255)

- **Weighed**: reading the logs freely, or refusing any script over them.
- **Rejected**: reading them freely: the session computed task-time and lint figures by hand over the logs that morning, a
  measurement spent in its own context.
- **Rejected**: refusing any script, a one-line read with it: the task drew the line past a one-line read, sending only the
  longer script to a measurement brief or a read agent.
- **Taken**: a one-line read free, a script past `ONE_LINE_COMMANDS` (2) commands refused to a measurement agent, `log_scripts`,
  for the reason why.md gives; the 2 a GUESS, no figure.
- **Reopens**: a refusal of a read the session needed in its own context, or long log scripts passing under the count.

## The shell's writes under the same list, a git discard left free (2026-11-30, 461 T260)

- **Weighed**: judging the shell only for the held paths of `spec_and_plan_writes` and `code_writes`.
- **Rejected**: a heredoc or redirect into `docs/process/audits/` passed where the Edit tool was refused. No figure.
- **Weighed**: refusing a git discard of such a file with the shell's other writes.
- **Rejected**: refusing the discard: the replay's discards (of `dev/guard-messages.tsv` and `arbiter.jsonl`) were housekeeping
  after a make target's stray rewrite of a file the session does not keep, and refusing them would only teach the escape.
- **Taken**: the shell under the same list, and a git discard left free, `git_discards`, for the reason why.md gives.
- **Reopens**: a discard found used to write something new.

## `make file-staged` beside an agent's draft: commit only the session's files, or refuse (2026-12-01, 462 T626)

- **Weighed**: after a dispatched `spec-amend`'s half-written draft of 346's spec was swept into a filing commit and
  fast-forwarded to main, committing only the session's own files, or refusing while an agent's edits stand in the tree.
- **Rejected**: refusing: it would hold the session's filings, and every builder handout behind them, for the whole of a
  `spec-amend` run.
- **Taken**: only the session's own files and the paths `FILES` names, another agent's draft left and named; the kept list
  shared with `other_writes`, for the reason why.md gives there.
- **Reopens**: a filing found to carry another agent's file, or to leave out one of the session's own.

## A hand-briefed builder in the coordinator's tree (2026-12-02, 470 T13)

- **Weighed**: holding it at the dispatch (its first Edit or Write judged by the dispatch record), refusing the clone's edits to
  any subagent without a brief marker, or recording why not. Of 357 hand dispatches of 2026-11-20 to 27 that wrote source naming
  no pool tree, the STOP POINT rule refused 23 and missed 334 (331 before that line existed).
- **Rejected**: holding it at the dispatch: a rule reading the dispatch cannot see a builder whose prompt names nothing, as the
  334 missed ones did.
- **Taken**: the coordinator's tree's files refused to a subagent whose dispatch carried no `BUILDER-BRIEF` line,
  `unbriefed_edits`, `BUILDER_BRIEF_OK` its escape, for the reason why.md gives.
- **Reopens**: a reader refused, or a builder getting a brief line without `make builder-brief`.

## Scratchpad files: the Read tool refused, a Bash read free (2026-12-04, 470 T102)

- **Weighed**: leaving the Read tool free.
- **Rejected**: leaving it free: a file it read is re-attached whole after every compaction; on 2026-12-04 four stale scratchpad
  files, 20,886 bytes, came back into the session's context a day after they were read.
- **Taken**: the Read tool refused, `scratchpad_reads`, for the reason why.md gives; `SCRATCH_READ_OK` a ten-minute permit for an
  image.
- **Reopens**: `SCRATCH_READ_OK` used for a file that is not an image in over 10% of the last 50 landed tasks, a GUESS.

## Folded into `WHO_MAY_WRITE_WHERE`, or standing alone (2026-12-07, 481 T10, T20)

- **Weighed**: the coordinator-edit, make-only and builder-tree guards as three idents, as the count first gave them, or one
  who-may-write-where decision, the grouping the GM approved (481 spec FR-003).
- **Rejected**: three idents alone: the count recorded no reason for departing from that grouping (481 T20, tier-review finding
  f354).
- **Taken**: both: the guard's row folded into `WHO_MAY_WRITE_WHERE` (481 T10, cited in `coordinator_hooks.rs`), and this ident
  kept beside it as the narrower decision, since FR-003 lets one guard serve two decisions.
- **Reopens**: the three guards found not to be one decision, brought to the coordinating session as an exception for
  spec-fidelity, not recorded and passed over.

## A small doc edit: a builder task, the escape, or a route the guard names (2026-12-09, 477 T273)

- **Weighed**: a builder task per doc tweak, the escape, or letting a small Edit of a `.md` doc through, filed onto `staging` by
  `make file-staged`.
- **Rejected**: a builder task: 477 T272 sent a three-line note through a brief, a builder, its checks and a hand-in.
- **Rejected**: the escape: it counts against the guard's falsifier.
- **Taken**: the small Edit, `small_doc_edits`, for the reason why.md gives; `SMALL_LINES` (6) lines and `SMALL_BYTES` (1,200)
  bytes a side, both GUESS: the live case was four lines, six leaves room for a sentence rewrapped, and 1,200 bytes is six lines
  of the docs' wrap.
- **Rejected**: a Write or shell write: only an Edit states its old and new text, so only an Edit can be judged small.
- **Rejected**: letting through a changed quotation, a generated file, a pool map's notes (the engine reads them) or a fixture:
  none is a small tweak.
- **Rejected**: offering the small edit on a file refused for its kind: it would send the session down a route that file cannot
  take, where the refusal names the file's own route.
- **Reopens**: a doc edit filed so that a later check refuses or reverts, or the knobs passing an edit a builder's review would
  have caught.

## The small doc edit's quotation bar: the Edit's strings, an overlap, or the whole file (2026-12-09, 477 T306, T334)

- **Weighed**: T273's bar, a quotation changed judged from the Edit's two strings line by line and an added quotation let
  through; refusing wherever `old_string` overlaps a quotation, as tier-review finding f427 proposed; or comparing the whole
  file's quotations before and after the replacement.
- **Rejected**: T273's bar: a fragment of a `>` line without its `>`, a fragment of a quoted span without its marks and a span
  wrapped over two lines all passed; adding a quotation passing was withdrawn with it.
- **Rejected**: the overlap: it would also refuse an edit that leaves every quotation's words whole, such as one taking a
  closing mark into its span.
- **Taken**: the whole file before and after, `small_doc_edits`, for the reason why.md gives; it caught every f427 case red
  first (5 of 5 and 3 of 3), and marks re-paired.
- **Rejected**: counting a quote in a fenced code block or inline code, dropped by 477 T334: a doc holding a quoted shell command or JSON
  was refused, against the GM's ask that a doc wording tweak need no task.
- **Reopens**: a quotation's words changed by an edit that passed, or a stray mark barring edits it should not.

## A tooling fix in code: the session's own, or a builder's (2026-12-09, 477 T309)

- **Weighed**: the session writing a code fix itself under `COORDINATOR_EDIT_OK` when a round-arbiter ruling tells it to, or
  filing it to one builder.
- **Rejected**: the session writing it: the coordinator's tree has no hand-in route for code, so the escape lets it write the
  fix but not land it (ruling ask:lane-ejects-develop-ticks). When ask:pre-review-switch-blocks-old-ticks told it to, so the
  fix would not wait in a blocked queue, the fix spanned the task and plan crates with new code owing its tests, and main
  repair r430 blocked every develop-based handout in any case.
- **Taken**: a builder's, `code_writes` holding even against an arbiter's ruling, for the reason why.md gives; 477 T309 the
  builder task, settled with `ARBITER_FIX`.
- **Reopens**: an arbiter fix that cannot wait for a pool tree to free.

## The first entry's Reopens: counts in calendar time, or a share of tasks (2026-12-11, 483 T15)

- **Weighed**: the thresholds as first set, three escapes in a day and a weekly median above five review rounds, against shares
  of a window of recent work.
- **Taken**: shares of tasks - escapes above 10% of the last 50 landed tasks, and over a quarter of the agent's last 20 amendments
  taking more than five rounds; each N and share a GUESS, no figure behind it.
- **Rejected**: counts in calendar time: the GM ruled on 2026-12-11, reviewing the pilot (483 request.md, built as 483 T15), that
  such a threshold is a share of tasks, not of hours or days. The run below the first entry, 476 escapes, was indexed by 483 T07
  and not weighed against either threshold; 483 T10 weighs it.
- **Reopens**: a window too short to hold one escape at the work's pace, or a share that a known misuse of the escapes stays under.

## An archive in a merge: the escape, or no escape (2026-12-13, 477 T451)

- **Weighed**: `COORDINATOR_EDIT_OK` passing a write under a feature's `archive/` while a merge is in progress, as it passes
  `other_writes`, against no escape there, `archive_merge`.
- **Taken**: no escape, the refusal naming `git merge --abort` then `make archive-split F=<feature>`: the session's hand merges
  of 477's archive on 2026-12-12 renumbered parts and left an `index.json` that was not JSON in a merge base, and with a
  fast-forward filing stopped the correctness runner twice (escalation-check EXTEND, 2026-12-13). `make file-staged`'s stop on an
  archive path names the same route, not a hand merge.
- **Rejected**: the escape: it passes the very hand merge this entry is about.
- **Reopens**: a merge whose archive conflict `make archive-split` cannot settle, met in use.

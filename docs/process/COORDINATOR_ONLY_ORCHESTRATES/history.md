## A guard on the session's calls, or its promise to hand work off (2026-11-28, 461 T129)

- **Weighed**: the session's undertaking to hand amendments, code and carries to agents, made after it wrote two amendments
  through ten review rounds and hand-landed five changes that day (461 request.md, the session's answer of 2026-11-28),
  against a guard refusing those calls.
- **Rejected**: the undertaking: the GM ruled that day (461 T129's line) that a promise to do something differently is
  presumed not to be remembered.
- **Taken**: the guard, for the reason why.md opens with. Replayed before landing on the day's 817 main-session Bash, Edit and
  Write calls: 110 refused (49 spec or plan writes, 37 code writes, 24 carries), 707 passed; none of the 11 request.md appends,
  27 task filings, 12 port-talk notes and 5 tasks.md edits refused; 1 held write missed, a `git apply` of 462's plan.md at
  17:03:53Z.
- **Reopens**: escapes (`make guard-log GUARD=coordinator`) above 10% of the last 50 landed tasks (main's tick commits), a
  bound from above, each escape counted as a task; or over a quarter of the agent's last 20 amendments taking more than five
  review rounds (the specs' Review history lines); each figure a GUESS (`docs/process/audits/coordinator-guard.md`).
- **Measurements**:
  - `measurements/results/2026-12-09T15-33-17Z/` - the guard's firings since 2026-11-28 by event and case (483 T06): 663, of them
    187 refusals and 476 escapes (253 `coordinator-edit-ok`, 181 `carry-here-ok`); not yet weighed against this entry's Reopens
    (483 T10).

## Every main session, or only one with a builder pool (2026-11-28, 461 T129)

- **Weighed**: holding every main session, or only one with a builder pool.
- **Taken**: only one with a pool, `pool_required`, for the reason why.md gives; pool-idle's guard draws the same line.
- **Rejected**: every main session: a session with no pool would be refused work it has no builder to hand to.
- **Reopens**: a session with no pool found doing builder work.

## The Edit tool's escape: a token in the text, or a permit opened from Bash (2026-11-28, 461 T129)

- **Weighed**: a marker inside the edited text, as other guards take.
- **Rejected**: it would stand in the spec or file written.
- **Taken**: a permit opened from Bash, `edit_permit`, for the reason why.md gives; `PERMIT_SECONDS` (600) a GUESS; each
  escape's reason two words or more, `escapes_separate`, as 461 T129's line set it; no figure behind either.
- **Weighed**: one escape for both carries and writes.
- **Taken**: two, `CARRY_HERE_OK` and `COORDINATOR_EDIT_OK`, `escapes_separate`, for the reason why.md gives; 12 of the replay's
  110 refusals were such repairs (10 plan.md, 2 code).
- **Rejected**: one escape: the 12 repairs were shell writes (a script stripping the conflict markers), which the Edit tool's
  permit does not cover, so one escape would need a second permit store read on every shell write (461 T129's plan section's
  replay, as `coordinator_hooks.rs`'s `refusal` doc gives it).
- **Reopens**: permits used past their reason, or repairs one token would have passed refused.

## `carries` in the gate's carry, or in the hook (2026-11-28, 461 T129)

- **Weighed**: refusing a carry inside `make carry`.
- **Rejected**: only a hook's payload tells the main session from a subagent.
- **Taken**: the hook, `carries` judged on its payload as `main_session_alone` is.
- **Reopens**: the gate learning which session runs it.

## Git writes: none, some, or all of them (2026-11-29, 461 T148)

- **Weighed**: reading no git write (their paths lie in git's objects or a patch), as T129 had it, the two forms a command
  spells (`apply <file>`, `checkout <rev> -- <path>`), or all.
- **Rejected**: the two forms alone: a guard that sees some git writes and not others reads as one that sees them all.
- **Rejected**: none, as T129 had it: the run below found the guard blind to git.
- **Taken**: all, `git_writes`, for the reason why.md gives, and `git merge` and `git cherry-pick` joining `carries`.
- **Reopens**: a git form found writing a held file unseen, or the hook's cost per call past what a carry saves.
- **Measurements**:
  - `measurements/results/2026-11-29T17-29-52Z/` - the session's git writes over its 893 Bash calls since the guard stood
    (`git-writes.py`, the guard log, the reflog): of 90, 4 single-file writes of a held file and 37 merges writing 431 held paths
    passed with no escape and no log row, while 41 escapes were logged.

## An amendment's review loop: the session's turns, or one agent's dispatch (2026-11-30, 464 T84)

- **Weighed**: the session still driving each review round (T129's agent only drafted, a subagent then unable to
  dispatch), against one agent's dispatch.
- **Rejected**: the session driving the rounds: six of its turns a review.
- **Taken**: one `spec-cycle` dispatch, for the reason why.md gives under `spec_and_plan_writes`. Of the replay's refusals, 8 were
  a first spec or a Review history line, which the agent takes too (461 T129's plan section, as the `refusal` doc gives it).
- **Reopens**: an amendment the agent cannot carry to FAITHFUL alone.

## The session's writes: a list of what it keeps, or of what it may not (2026-11-30, 461 T255)

- **Weighed**: widening the refused list file by file, against refusing every write but the session's own files.
- **Rejected**: widening file by file: the session wrote `docs/process/audits/lane-end-carry-tries.md` itself on 2026-11-30, a
  file no refused list named, while `spec_and_plan_writes` and `code_writes` stood.
- **Taken**: the allow-list, `other_writes`, for the reason why.md gives.
- **Reopens**: a kept file needing a builder's review, or a hand fix of one recurring with no task automating it.

## Scripts over the logs: refused past a line count (2026-11-30, 461 T255)

- **Weighed**: reading the logs freely, or refusing any script over them.
- **Rejected**: reading them freely: the session computed task-time and lint figures by hand over the logs that morning, a
  measurement spent in its own context.
- **Rejected**: refusing any script, a one-line read with it: the task drew the line past a one-line read.
- **Taken**: a one-line read free, a script past `ONE_LINE_COMMANDS` (2) commands refused, `log_scripts`, for the reason why.md
  gives; the 2 a GUESS, no figure.
- **Reopens**: a read the session needed refused, or long log scripts passing under the count.

## The shell's writes under the same list, a git discard left free (2026-11-30, 461 T260)

- **Weighed**: judging the shell only for the held paths of `spec_and_plan_writes` and `code_writes`.
- **Rejected**: a heredoc or redirect into `docs/process/audits/` passed where the Edit tool was refused.
- **Weighed**: refusing a git discard of such a file with the shell's other writes.
- **Rejected**: refusing the discard: the replay's discards (of `dev/guard-messages.tsv` and `arbiter.jsonl`) were housekeeping
  after a make target's stray rewrite, and refusing them would only teach the escape (commit b8b3f69a8d's Decisions).
- **Taken**: the shell under the same list, and a git discard left free, `git_discards`, for the reason why.md gives.
- **Weighed**: what `log_scripts` counts as one read: T255's count over the whole command, or one pipeline wherever it sits.
- **Taken**: one pipeline, `log_scripts`, for the reason why.md gives (the same Decisions); the replay over 9,090 main-session
  Bash calls took log-script refusals from 373 to 259, a one-line heartbeat and status read among those freed.
- **Rejected**: T255's whole-command count: it refused a one-line read beside other commands.
- **Reopens**: a discard found used to write something new.

## A diff then an apply in one command: held, or read by the diff's files (2026-11-30, 461 T203)

- **Weighed**: holding `git diff -- <files> > p; git apply p` in one call as a patch the hook cannot read, as T148 built it,
  or reading it by the diff's files.
- **Rejected**: holding it: a free file's diff and apply was held and needed `COORDINATOR_EDIT_OK` (the round arbiter's
  ask:lane-24-fixup, `git-writes.tsv` 04:44:24Z).
- **Taken**: the diff's files, `git_writes`, for the reason why.md gives; 17:03:53Z's held-file shape stays refused, both pinned
  in the tests.
- **Weighed**: building readers for `pull`, `reset`, `revert`, `clean`, a whole-tree `checkout` and a patch on stdin, as
  461 T203's line asked if one wrote a held file.
- **Rejected**: building them: of the session's 506 Bash calls after T148 landed, none wrote a held file (4 pulls up to date,
  a `reset --keep` of 1 free file, one `git show | git apply` of a free file; commit 7dde64a441's Decisions).
- **Taken**: left unread, `git_writes`' limit as why.md states it.
- **Reopens**: a diff and apply writing a held file its diff does not name.

## `make file-staged` beside an agent's draft: commit the session's files, or refuse (2026-12-01, 462 T626)

- **Weighed**: after a `spec-amend`'s half-written draft of 346's spec was swept into a filing that reached main, committing
  only the session's own files, or refusing while an agent's edits stand.
- **Rejected**: refusing: it would hold the session's filings, and every builder handout behind them, for the whole of a
  `spec-amend` run (462 T626's commit, its Decisions).
- **Taken**: only the session's own files and the paths `FILES` names, `filings_own_files`, for the reason why.md gives.
- **Reopens**: a filing carrying another agent's file, or leaving out one of the session's.

## A session the lane's runner started: held, or passed (2026-12-02, 468 T81)

- **Weighed**: holding a session the lane's runner started (`L7R_LANE_AGENT`, no `agent_id`, as the coordinator), or passing
  it as clone-sync and pool-idle did.
- **Rejected**: holding it: 468 T81's line asked whether any hook read such a session as the coordinator, and this guard was one
  of four that did; the runner's headless session talks to no GM.
- **Taken**: passing it, `main_session_alone`, for the reason why.md gives; the rules every session meets still hold it.
- **Reopens**: a runner-started session doing hand work this guard sends to a builder.

## A hand-briefed builder in the coordinator's tree (2026-12-02, 470 T13)

- **Weighed**: judging it by the dispatch record at its first edit, refusing the tree's edits to any subagent without a brief
  marker, or recording why not from a week since the pool. Of 357 hand dispatches of 2026-11-20 to 27 writing source in no
  pool tree, the STOP POINT rule refused 23 and missed 334 (331 before that line existed); none since the pool landed.
- **Rejected**: the dispatch and the record: no source records why; the commit (b098f0c09b) took the second option with no
  reason against either.
- **Taken**: the coordinator's tree's files refused to a subagent whose dispatch carried no `BUILDER-BRIEF` line,
  `unbriefed_edits`, `BUILDER_BRIEF_OK` its escape, for the reason why.md gives.
- **Reopens**: a reader refused, or a brief line got without `make builder-brief`.

## Scratchpad files: the Read tool refused, a Bash read free (2026-12-04, 470 T102)

- **Weighed**: leaving the Read tool free.
- **Rejected**: leaving it free: a file it read is re-attached whole after every compaction; on 2026-12-04 four stale scratchpad
  files, 20,886 bytes, came back into the session's context a day after they were read.
- **Taken**: the Read tool refused, `scratchpad_reads`, for the reason why.md gives; `SCRATCH_READ_OK` for an image.
- **Weighed**: the session's own scratchpad, as 470 T102's line names it, or any Claude scratchpad.
- **Taken**: any, `scratchpad_reads`, built so by 470 T102 itself (`scratch.rs`).
- **Rejected**: the session's own alone: a handover it reads is often an earlier session's, re-attached as its own would be.
- **Reopens**: `SCRATCH_READ_OK` used for a file that is not an image in over 10% of the last 50 landed tasks (a bound from
  above, each escape counted as a task), a GUESS.

## The `builder` agent with no brief line: passed, or held (2026-12-04, 470 T103)

- **Weighed**: passing the new defined `builder` agent as any defined agent, or holding it unbriefed as an ad-hoc builder.
- **Rejected**: passing it: a builder briefed by hand under the defined name would build in the coordinator's tree unseen, the
  case 470 T13 drew the rule for; red first, the old code passed a builder-typed agent as a check.
- **Taken**: held, `unbriefed_edits`, for the reason why.md gives; one helper (`builder_brief::defined_check`) never counts
  `builder` as a check, so every guard agrees.
- **Reopens**: another defined agent found building in the coordinator's tree by hand.

## Folded into `WHO_MAY_WRITE_WHERE`, or standing alone (2026-12-07, 481 T10, T20)

- **Weighed**: the coordinator-edit, make-only and builder-tree guards as three idents, or one who-may-write-where decision,
  the grouping the GM approved (481 spec FR-003).
- **Rejected**: three idents alone: the count recorded no reason to depart from it (481 T20, tier-review finding f354).
- **Taken**: both: the guard's row folded into `WHO_MAY_WRITE_WHERE` (481 T10), this ident kept beside it as the narrower
  decision, since FR-003 lets one guard serve two.
- **Reopens**: the three guards found not one decision, brought to spec-fidelity as an exception.

## The coverage ledger and its rulings: kept by the session, or a builder's (2026-12-07, 479 T02, T18)

- **Weighed**: keeping `coverage.jsonl` (479 T02) and `coverage-rulings.jsonl` beside the reviewer notes, or leaving them to a
  builder or `FILES=`.
- **Rejected**: the rulings off the list: `make coverage-checked` writes them in the coordinator's tree, so their filing was not
  spec-only and `make file-staged` needed `FILES=` (479 T18).
- **Taken**: both kept, `other_writes` and `filings_own_files`, for the reason why.md gives.
- **Reopens**: as the 461 T255 entry's.

## A split file's parts: kept as the whole file, or a builder's (2026-12-08 and 09, 484 T04, T34, 477 T294, T330)

- **Weighed**: keeping the parts a kept file is cut into - the review ledger's month files (484 T04), the reviewer notes' parts
  (484 T34), `request/` parts (477 T294), `tasks/` parts (477 T330) - as the whole file is, or leaving them to `other_writes`.
- **Taken**: kept as the whole file, `other_writes`, for the reason why.md gives; each task carried the kept list
  (`l7r_shared::coordinator`) to its parts.
- **Rejected**: leaving them out: each split was for the size bar alone, and the session's own records would be refused
  (484 T34's line; 477 T294's parts hold the GM's words as `request.md` does).
- **Reopens**: a kept file split with its parts left off the list.

## A small doc edit: a builder task, the escape, or a named route (2026-12-09, 477 T273)

- **Weighed**: a builder task per doc tweak, the escape, or a small Edit of a `.md` doc filed by `make file-staged`.
- **Rejected**: a builder task: 477 T272 sent a three-line note through a brief, a builder, its checks and a hand-in.
- **Rejected**: the escape: it counts against the guard's falsifier.
- **Taken**: the small Edit, `small_doc_edits`, for the reason why.md gives; `SMALL_LINES` (6) lines and `SMALL_BYTES` (1,200)
  bytes a side, both GUESS: the live case's Edit was four lines, a three-line note and the line it anchors on; six leaves room
  for a sentence rewrapped, and 1,200 bytes is six lines of the docs' wrap.
- **Weighed**: counting a straight-quoted value after `=` (`KEY="value"`) as a quotation, or not.
- **Taken**: not, as the commit's Decisions drew it with a code span's quotes, for the reason why.md gives.
- **Rejected**: a Write or shell write: only an Edit states its old and new text, so only an Edit can be judged small.
- **Rejected**: letting through a changed quotation, a generated file, a pool map's notes (the engine reads them) or a fixture:
  none is a small tweak.
- **Rejected**: offering the small edit on a file refused for its kind: the refusal names the file's own route.
- **Reopens**: a doc edit a later check refuses or reverts, or the knobs passing an edit a builder's review would catch.

## The quotation bar: the Edit's strings, an overlap, or the whole file (2026-12-09, 477 T306, T334)

- **Weighed**: T273's bar (the Edit's two strings judged line by line, an added quotation let through), refusing wherever
  `old_string` overlaps a quotation (tier-review finding f427), or the whole file's quotations before and after.
- **Rejected**: T273's bar: a fragment of a `>` line without its `>`, a fragment of a quoted span without its marks and a span
  wrapped over two lines all passed; adding a quotation passing was withdrawn with it.
- **Rejected**: the overlap: it would refuse an edit leaving every quotation's words whole, as one taking a closing mark in.
- **Taken**: the whole file, `small_doc_edits`, for the reason why.md gives; it caught every f427 case red first (5 of 5 and 3
  of 3; commit 7015e753a3), and marks re-paired.
- **Rejected**: counting a quote in a fenced code block or inline code, dropped by 477 T334: a doc holding a quoted command or
  JSON was refused, against the GM's ask that a doc wording tweak need no task.
- **Reopens**: a quotation changed by an edit that passed, or a stray mark barring an edit.

## A tooling fix in code: the session's own, or a builder's (2026-12-09, 477 T309)

- **Weighed**: the session writing a code fix under `COORDINATOR_EDIT_OK` when a round-arbiter ruling tells it to, or a builder.
- **Rejected**: the session writing it: the coordinator's tree has no hand-in route for code, so the escape lets it write the
  fix but not land it (ruling ask:lane-ejects-develop-ticks); the fix
  ask:pre-review-switch-blocks-old-ticks ordered spanned the task and plan crates, new code owing its tests.
- **Taken**: a builder's, `code_writes` holding even against an arbiter's ruling, for the reason why.md gives; 477 T309 the
  builder task, settled with `ARBITER_FIX`.
- **Reopens**: an arbiter fix that cannot wait for a free pool tree.

## A plan rolled over into `plan/` parts: held as `plan.md`, or not (2026-12-09, 477 T329)

- **Weighed**: holding a part under a feature's `plan/` as `plan.md` is held, or leaving it to `other_writes`.
- **Taken**: held, `spec_and_plan_writes`, for the reason why.md gives; 477 T329 carried every reader of `plan.md` to the parts
  477 T238 rolls a plan into.
- **Rejected**: leaving them out: a section rolled into a part would be the session's to edit where `plan.md` is not (477
  T329's line names this rule among the readers that missed a part).
- **Reopens**: a plan part found edited by the session past the rule.

## The first entry's Reopens: counts in calendar time, or a share of tasks (2026-12-11, 483 T15)

- **Weighed**: the thresholds as first set, three escapes in a day and a weekly median above five review rounds, against shares
  of a window of recent work.
- **Taken**: shares of tasks, as the first entry's Reopens states them; each N and share a GUESS.
- **Rejected**: counts in calendar time: the GM ruled on 2026-12-11, reviewing the pilot (483 request.md, built as 483 T15), that
  such a threshold is a share of tasks, not of hours or days.
- **Reopens**: a window too short to hold one escape, or a share a known misuse stays under.

## An archive in a merge: the escape, or no escape (2026-12-13, 477 T451)

- **Weighed**: `COORDINATOR_EDIT_OK` passing a write under a feature's `archive/` in a merge, as it passes `other_writes`,
  against no escape there.
- **Taken**: no escape, `archive_merge`, its refusal naming `git merge --abort` then `make archive-split F=<feature>`, for the
  reason why.md gives: 477's archive hand-merged on 2026-12-12, with a fast-forward filing, stopped the correctness runner
  twice (escalation-check EXTEND, 2026-12-13).
- **Rejected**: the escape: it passes the very hand merge this entry is about.
- **Reopens**: an archive conflict `make archive-split` cannot settle.

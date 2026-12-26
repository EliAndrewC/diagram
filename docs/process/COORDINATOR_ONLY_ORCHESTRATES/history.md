## The coverage ledger and its rulings: kept by the session, or a builder's (2026-12-07, 479 T02, T18)

- **Weighed**: keeping `coverage.jsonl` (479 T02) and `coverage-rulings.jsonl` beside the reviewer notes, or leaving them to a
  builder or `FILES=`.
- **Rejected**: the rulings off the list: `make coverage-checked` writes them in the coordinator's tree, so their filing was not
  spec-only and `make file-staged` needed `FILES=` (479 T18).
- **Taken**: both kept, `other_writes` and `filings_own_files` (why.md).
- **Reopens**: as the entry on the session's writes, its kept list.

## A split file's parts: kept as the whole file, or a builder's (2026-12-08 and 09, 484 T04, T34, 477 T294, T330)

- **Weighed**: keeping the parts a kept file is cut into - the review ledger's month files (484 T04), the reviewer notes' parts
  (484 T34), `request/` parts (477 T294), `tasks/` parts (477 T330) - as the whole file is, or leaving them to `other_writes`.
- **Taken**: kept as the whole file, `other_writes` (why.md).
- **Rejected**: leaving them out: each split was for the size bar alone, and the session's own records would be refused
  (484 T34's line; 477 T294's parts hold the GM's words as `request.md` does).
- **Reopens**: a kept file split with its parts left off the list.

## A small doc edit: a builder task, the escape, or a named route (2026-12-09, 477 T273)

- **Weighed**: a builder task per doc tweak, the escape, or a small Edit of a `.md` doc filed by `make file-staged`.
- **Rejected**: a builder task: 477 T272 sent a three-line note through a brief, a builder, its checks and a hand-in.
- **Rejected**: the escape: it counts against the guard's falsifier.
- **Taken**: the small Edit, `small_doc_edits` (why.md), its knobs GUESSes: the live case's Edit was four lines, a
  three-line note and the line it anchors on; six leaves room for a sentence rewrapped, and 1,200 bytes is six lines of the
  docs' wrap.
- **Weighed**: counting a straight-quoted value after `=` (`KEY="value"`) as a quotation, or not.
- **Taken**: not, as commit f6fd10bb69's Decisions drew it with a code span's quotes (why.md).
- **Rejected**: a Write or shell write: only an Edit states its old and new text, so only an Edit can be judged small.
- **Rejected**: letting through a changed quotation, a generated file, a pool map's notes (the engine reads them) or a fixture:
  none is a small tweak.
- **Rejected**: offering the small edit on a file refused for its kind, departing from 477 T273's line: message-check's FAIL
  (commit f6fd10bb69's Decisions); the refusal names the file's own route.
- **Reopens**: a doc edit a later check refuses or reverts, or the knobs passing an edit a builder's review would catch.

## The quotation bar: the Edit's strings, an overlap, or the whole file (2026-12-09, 477 T306, T334)

- **Weighed**: T273's bar (the Edit's two strings judged line by line, an added quotation let through), refusing wherever
  `old_string` overlaps a quotation (tier-review finding f427), or the whole file's quotations before and after.
- **Rejected**: T273's bar: a fragment of a `>` line without its `>`, a fragment of a quoted span without its marks and a span
  wrapped over two lines all passed; adding a quotation passing was withdrawn with it.
- **Rejected**: the overlap: it would refuse an edit leaving every quotation's words whole, as one taking a closing mark in.
- **Taken**: the whole file, `small_doc_edits` (why.md); it caught every f427 case red first (5 of 5 and 3
  of 3; commit 7015e753a3), and marks re-paired.
- **Rejected**: counting a quote in a fenced code block or inline code, dropped by 477 T334: a doc holding a quoted command or
  JSON was refused, against the GM's ask that a doc wording tweak need no task.
- **Reopens**: a quotation changed by an edit that passed, or a stray mark barring an edit.

## A tooling fix in code: the session's own, or a builder's (2026-12-09, 477 T309)

- **Weighed**: the session writing a code fix under `COORDINATOR_EDIT_OK` when a round-arbiter ruling tells it to, or a builder.
- **Rejected**: the session writing it: the coordinator's tree has no hand-in route for code, so the escape lets it write the
  fix but not land it (ruling ask:lane-ejects-develop-ticks); the fix
  ask:pre-review-switch-blocks-old-ticks ordered spanned the task and plan crates, new code owing its tests.
- **Taken**: a builder's, `code_writes` holding even against an arbiter's ruling (why.md).
- **Reopens**: an arbiter fix that cannot wait for a free pool tree.

## A plan rolled over into `plan/` parts: held as `plan.md`, or not (2026-12-09, 477 T329)

- **Weighed**: holding a part under a feature's `plan/` as `plan.md` is held, or leaving it to `other_writes`.
- **Taken**: held, `spec_and_plan_writes` (why.md).
- **Rejected**: leaving them out: a section rolled into a part would be the session's to edit where `plan.md` is not (477
  T329's line names this rule among the readers that missed a part).
- **Reopens**: a plan part found edited by the session past the rule.

## The first entry's Reopens: counts in calendar time, or a share of tasks (2026-12-11, 483 T15)

- **Weighed**: the thresholds as first set, three escapes in a day and a weekly median above five review rounds, against shares
  of a window of recent work.
- **Taken**: shares of tasks, as the first entry's Reopens states them; each N and share a GUESS.
- **Rejected**: counts in calendar time: the GM ruled on 2026-12-11 (483 request.md, built as 483 T15), that
  such a threshold is a share of tasks, not of hours or days.
- **Reopens**: a window too short to hold one escape, or a share a known misuse stays under.

## An archive in a merge: the escape, or no escape (2026-12-13, 477 T451)

- **Weighed**: `COORDINATOR_EDIT_OK` passing a write under a feature's `archive/` in a merge, as it passes `other_writes`,
  against no escape there.
- **Taken**: no escape, `archive_merge` (why.md): 477's archive hand-merged on 2026-12-12, with a fast-forward filing,
  stopped the correctness runner twice (escalation-check EXTEND, 2026-12-13).
- **Rejected**: the escape: it passes the hand merge at issue.
- **Reopens**: an archive conflict `make archive-split` cannot settle.

## The escapes past the Reopens: the threshold, their causes, or the rule (2026-12-21, 483 T10)

- **Weighed**: the escapes against the first entry's Reopens, 10% of the last 50 landed tasks (history/01.md): raising the
  threshold, giving the escapes' causes routes of their own, or dropping the rule. The 2026-12-09 run's 476 (about 40 a day)
  can no longer be read by cause, the 2026-11-28 bypass's carries among them: the guard log held only 2026-12-21's entries
  (filed as 483 T62). The main session's transcripts give 462 from 2026-12-12 to 2026-12-21 against 423 tasks ticked on
  main, about one escape a task, ten times the bar; 135 of them carries the tooling sent the session to or their conflicts'
  repairs, 99 a procedure's close-out or trial record, 116 the GM's words, task or queue lines and rulings.
- **Taken**: the rule and its threshold kept, the breach read as routes missing, not misuse: most escapes are calls the
  tooling or a procedure itself names the session's. Each such route to get a pass of its own (filed as 483 T63, the carries
  and their repairs, and 483 T64, the session's own records), so the count measures misuse again.
- **Rejected**: raising the threshold: the GM ruled it a share of tasks (483 T15), and a bar set over the prescribed routes
  would hide the misuse among them.
- **Rejected**: dropping the rule: about nine of the 462 still wrote code, the work the rule hands to builders.
- **Reopens**: escapes still above 10% of the last 50 landed tasks once 483 T63 and T64 land.
- **Measurements**:
  - `measurements/results/2026-12-21T10-37-27Z/` - each `COORDINATOR_EDIT_OK` and `CARRY_HERE_OK` in the main session's Bash
    calls, 2026-12-12T19:16Z to 2026-12-21T05:46Z, with its reason: 462 (342 and 120); by cause 59 merges a tool's stop
    names, 39 fast-forwards, 37 repairs of a carry's conflict, 22 other carries, 99 procedure records, 116 the GM's words
    and task lines, 90 other edits (md-size splits, arbiter remedies, plan stubs); 423 tasks newly ticked on main.

## The session's own records: an escape each, or kept (2026-12-21, 483 T64)

- **Weighed**: leaving a feature's `queue.txt` and a conversion's run figures to `COORDINATOR_EDIT_OK`, or
  keeping them as the session's own: `queue.txt`'s header opens it to a plain edit, and the conversion procedure and
  `conversion-figures.md` name the session the figures' writer.
- **Rejected**: leaving them: such records and the GM's words were 215 of 462 escapes of 2026-12-12..21 (483 T10), so the
  count stopped measuring misuse.
- **Taken**: the three kept, `other_writes` and `filings_own_files` (why.md), the list growing for a record the session's
  filing or a procedure names it the writer of.
- **Rejected**: keeping a feature's `arbiter.jsonl`: `make arbiter-ask` records its rulings, which the guard does not see, its
  escapes were a conflict's repair or wrote nothing, and a filing leaves a ruling line in it named, not committed (477 T262).
  Quiz records stay out too: `make decision-quiz` and its agents write them.
- **Reopens**: a session record a procedure names refused again, or one of these three written by a builder's work.
- **Measurements**: none new; 483 T64's replay of the same transcripts and window as 483 T10's run (its plan section): 206
  escapes found, 19 wrote only kept files and these routes', 28 only files already kept, 52 no tracked file (filed as 483 T65).

## The tools' own carries and their repairs, passed by rule (2026-12-21, 483 T63)

- **Weighed**: leaving the merges the tools' stops name, the fast-forwards to a tip and those merges' conflict repairs to
  `CARRY_HERE_OK` and `COORDINATOR_EDIT_OK`, or giving each its own pass.
- **Rejected**: leaving them: they were 135 of 462 escapes of 2026-12-12..21 (483 T10), so the count stopped measuring misuse.
- **Taken**: `tip_takes`, a merge of `staging` or `develop` by name, and `conflict_repairs`, a write of files git lists as
  unmerged, each recorded `passed` in the guard log (why.md).
- **Rejected**: judging a take by what its revision resolves to (a sha at a tip): the routes print the branch's name, and a
  name keeps the judgment free of a git call per merge.
- **Reopens**: a carry of other work made by merging it into `staging` or `develop` first, or a held file written unseen in a
  conflict's repair.
- **Measurements**: none new; 483 T10's run (`measurements/results/2026-12-21T10-37-27Z/`).

## A token no rule held the call for: an escape, or not (2026-12-21, 483 T65)

- **Weighed**: recording `escaped` wherever a token stands, or only where a rule held the call it passed.
- **Rejected**: wherever it stands: 80 of the 206 escapes 483 T64 replayed wrote only files already kept (28) or no tracked file
  (52), so the count overstated the bypass; and a permit counted twice, at its opening and at each edit.
- **Taken**: the call judged with its token left aside; not held, it is recorded `passed` (`escapes_separate`, why.md), as a
  `SCRATCH_READ_OK` that opens a permit is. `make guard-log EVENT=passed` lists them.
- **Rejected**: a notice to the session at each such token: the call is not wrong, and the count is what misled.
- **Reopens**: a held write recorded `passed`.
- **Measurements**: none new; 483 T64's replay (its plan section), whose 206 are the escapes 483 T10 counted as 215, the window
  cut a little differently. Rows logged before this change keep `escaped`, so a count
  across it starts at its landing.

## A builder dispatched as a session of its own: held, or passed (2026-12-21, 499 T74)

- **Weighed**: holding a top-level session whose first prompt is a builder's brief, as every session with no `agent_id` was, or passing it.
- **Rejected**: holding it: on 2026-12-21 a measurement builder in its own pool tree was refused its scripts over the event logs three
  times as the coordinator's, and only one-line reads passed (499 T74's line).
- **Taken**: passing it, `main_session_alone` (why.md).
- **Reopens**: a coordinating session found passing by a brief in its first prompt. Set here, no source giving a trigger.

## A trial's paragraph in a file of its own, kept as its line was (2026-12-22, 500 T89)

- **Weighed**: every trial's paragraph at one place of `docs/process/audits/citation-trials.md`, or a file a trial under
  `docs/process/audits/citation-trials/`.
- **Rejected**: the one place: two close-outs at once each wrote there, and the second's filing stopped, 19 min lost by 500 T58.
- **Taken**: a file a trial, kept by `other_writes` as the line in the entry is (why.md): the same record, the same writer.
- **Reopens**: two close-outs' filings that meet in a file both wrote.
- **Measurements**: none new; 500 T58's close-out findings, 2026-12-22.

## The status line's format is the session's to edit (2026-12-22, 502 T02)

- **Weighed**: the format, `docs/settings/status-line.jinja`, left to a builder's task, to `COORDINATOR_EDIT_OK`, or kept.
- **Rejected**: a task a wording: the GM, 2026-12-22, wants to try wordings with no new task. An escape
  each time: it would record as a bypass what he asked for.
- **Taken**: kept, `other_writes` and `filings_own_files` (why.md); `make status-line DRAFT=<file>` names a draft's errors, and a
  broken file shows the last good format.
- **Reopens**: a format filed that its test (`the_tracked_format_reads`) finds broken.
- **Measurements**: none; the GM's words, `specs/502-lane-builder-followups-9/request.md`.

## A new part of the notes is filed with its index line (2026-12-24, 499 T82's repair r711)

- **Weighed**: a kept file newly opened under `docs/` left for `FILES` to name, or taken by the filing; an arbiter's ruling
  filed with every kept file standing changed, or its row alone.
- **Rejected**: leaving the new file: a filing took the notes' index line without its new part, and the dead link turned a
  promotion red. The ruling's wide filing: that was the filing, run while the session was still writing the note.
- **Taken**: the new file under `docs/` is taken, `filings_own_files` (why.md), and a ruling commits its row alone.
- **Reopens**: a new kept file under `specs/` left behind that a filed page links, or an agent's draft under `docs/` taken.
- **Measurements**: none; the one red, correctness batch check-3863, 2026-12-24.

## A filed task's box and stub: left for the next filing, or sent at once (2026-12-15, 477 T542)

- **Weighed**: `make task-add` leaving its writes uncommitted for a later `make file-staged`, or committing and filing them itself.
- **Rejected**: leaving them: about four hand merges on 2026-12-14, each under `CARRY_HERE_OK` or `COORDINATOR_EDIT_OK`, of a stub
  that landed beside its builder's filled section (477 T542).
- **Taken**: filed at once, `task_filed_at_once` (why.md); a paperwork dispatch's tree joined with 477 T656.
- **Reopens**: a stub found on `staging` beside its task's filled section.

## A paperwork dispatch's filings: the coordinator's tree, or one of its own (2026-12-16, 477 T656)

- **Weighed**: agents that draft and file working in the coordinator's tree, or each in a light worktree made for its dispatch.
- **Rejected**: the coordinator's tree: the session kept out while they committed, so its own filings waited, and on 2026-12-16 a
  git lock collision and a tree move lost commits (477 T656's line).
- **Taken**: a tree of its own, from which `make file-staged` files as from the coordinator's, `filings_own_files` (why.md).
- **Reopens**: the session's filings waiting on such an agent again. Set here, no source giving a trigger.

## The session's long calls: remembered, refused, or moved out of its turn (2026-12-21, 501 T30)

- **Weighed**: the session choosing each `timeout` with care, a refusal of a long one, or the call rewritten.
- **Rejected**: care: a `make file-staged` held the turn 7 min 45 s under a 500 s `timeout`, and the GM asked that tooling, not the
  session's memory, see to it (`specs/501-lane-builder-followups-8/request.md`).
- **Rejected**: a refusal: it costs a turn for a call the guard can rebuild.
- **Taken**: the rewrite, `long_calls_leave_turn` (why.md). In the session's transcript of 2026-12-18 to 12-21, 1,456 of 3,978
  foreground calls ran past 5 s and held the turn 962.3 minutes beyond it; 23 were moved by their `timeout` and none was killed.
- **Weighed**: a cap of 15 s, the task line's, or of 5 s.
- **Taken**: 5 s, the GM's figure; the 15 s was the session's own guess (501 T30's plan section).
- **Reopens**: a moved call killed, or its work run a second time (`docs/process/audits/coordinator-foreground-cap.md`).

## Ending a session it started: the GM's leave, or its own judgment (2026-12-24, RN-263)

- **Weighed**: asking the GM before it ends another Claude session, or ending one it started on its own judgment.
- **Rejected**: asking: no rule of the project had asked it, and a duplicate session started by mistake held compile places for 23
  minutes meanwhile.
- **Taken**: its own judgment, `ends_own_sessions` (why.md), by the GM's ruling
  (`specs/526-lane-builder-followups-16/request.md`).
- **Reopens**: a session ended that it had not started, or work lost with one it had.

## Three rules placed here, one beside (2026-12-25, 528 T54)

- **Weighed**: which decision owns each rule above, none of which any card stated: this one, or for the filed task
  `FILING_REPLAYED_NEVER_MERGED`, for the long calls `COORDINATOR_KEPT_AWAKE`, for the ended session `CONTAINER_KILL_REFUSED`.
- **Rejected**: `FILING_REPLAYED_NEVER_MERGED`: it says how commits are laid on `staging`, whenever they are sent.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: it says what must wake the session, and would stand unchanged were no call ever moved.
- **Rejected**: `CONTAINER_KILL_REFUSED`: it says which signals nobody may send, not whose sessions the coordinator may end.
- **Taken**: this ident, weighed together with what it holds: what the session files, and that its turn is for the GM and for
  handing out work. That a document agent works in a tree of its own went to `WHO_MAY_WRITE_WHERE.paperwork_own_tree`, whose
  subject is each writer's place.
- **Reopens**: any of the three claimed by a narrower ident.

## A hunt or a mend past 8 commands is handed over (2026-12-25, S1780)

- **Weighed**: what to take away once the GM found the session too chatty and asked whether it runs too much itself: its wakes, by holding the
  watchdog's lines back, or its own work by hand.
- **Rejected**: rounds of 30 minutes for the watchdog. The GM: "If there is genuinely something valid that the watchdog lets you know
  about, then it's bad to wait!"
- **Rejected**: a rule for the session to remember. The GM: "we want process based enforced fixes for all of this".
- **Taken**: `hunt_handed_over`, a refusal that prints the hand-over, and
  `busy_day_filed`, a day's task that asks first whether its number is wrong, since the GM said not to
  presume it (`docs/records/measurements/2026-12-25/standalone-s1780-by-hand/results.md`).
- **Reopens**: looked at on 2027-01-08 (`rows.py`; `make guard-log GUARD=wake-calls`): 30 rows past 8 a day now, and it comes out at 30
  or more then, or with `BY_HAND_OK` on more than one refusal in four.

## The line a day of wakes is held to (2026-12-26, S1844)

- **Weighed**: 12 an hour kept, or the 4 put to the GM on 2026-12-25, with the wakes that bring them news left out of the count.
- **Rejected**: 12: the hours they complained of late that evening ran at 13 (`make session-turns`).
- **Taken**: `busy_day_filed`, as it now stands.
- **Reopens**: the GM names another number.

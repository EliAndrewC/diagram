## One documentation tree (2026-12-07, 484 request.md, "His filing, and his view on two documentation directories"; 484 FR-006)

- **Weighed**: `docs/` and `dev/` kept as two directories with the difference between them written down; or one tree with a folder a kind.
- **Rejected**: two directories: the root guide did state a difference, and `dev/` held process documents all the same. The GM wanted a
  compelling reason for a second directory, and none was given.
- **Taken**: `one_tree_nested_by_kind`; `dev/` was dissolved into `docs/`.
- **Reopens**: a compelling reason for a second directory, put to the GM.

## Records placed by citation (2026-12-07, 484 request.md, "Go-ahead for the spec"; 484 spec US2 scenario 1; 484 T10, T12)

- **Weighed**: where the records and logs in `dev/` go: all in the repository, all in the tooling-state repository, or each by whether anything
  reviewed cites it. And whether a measurement behind a process decision stays with the records.
- **Rejected**: all in the repository: the GM asked why such files were not in the separate repository (484 request.md); no source gives a
  further reason.
- **Rejected**: all in the tooling-state repository: no source gives a reason.
- **Taken**: `record_placed_by_who_cites_it`, the session's proposal in the defaults the GM accepted. 484 T12 moved two logs to the store.
- **Taken**: `measurement_with_its_decision`, which the GM had asked for in his request. 484 T10 moved the 5 units a decision then cited.
- **Rejected**: engine and performance measurements in the decisions' folders: no decision cites them (484 request.md, the session's answer).
- **Reopens**: a record needed by a review and found only in the store.

## One process folder (2026-12-08, 484 request.md, "One process folder, and a per-file audit")

- **Weighed**: the process guidance in a folder of `guidance/`, apart from the decisions in `process/`; or both in `process/`.
- **Rejected**: two folders: the GM did not want them as separate things.
- **Taken**: the last sentence of `one_tree_nested_by_kind`.
- **Reopens**: the GM's word.

## An ident of its own (2026-12-25, 528 T88)

- **Weighed**: which decision owns where a document stands: `MARKDOWN_SIZE_CAPPED`, `LOG_ENTRY_IN_ITS_OWN_FILE`, `DECISION_RECORDED_WHERE_MADE`,
  or an ident of its own.
- **Rejected**: `MARKDOWN_SIZE_CAPPED`: it came of the same cleanup, but it bounds a file's length wherever the file stands.
- **Rejected**: `LOG_ENTRY_IN_ITS_OWN_FILE`: it says what form the store's logs take, not which records belong there.
- **Rejected**: `DECISION_RECORDED_WHERE_MADE`: it asks that a decision be written down, and would stand unchanged with two directories.
- **Taken**: this ident, its rules as the sources have them; no behavior changed. The units still to move are 528 T108.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-31-32Z/` - `docs/` holds five folders and there is no `dev/`; 24 units that a decision's files name are still
    in the records and 40 stand in a decision's folder; 7 more are named at a path they have left.
  - 528 T108, later that day: `units.py` then listed 33 in the records, more decisions having been written; 19 were moved and 14 stay, four for
    good and ten filed as S56.
- **Reopens**: a rule on where a document stands that this card does not hold.

## A folder for instructions (2026-12-26, 503 T58; F503 FR-012, 503 request.md, 10:15)

- **Weighed**: where the Markdown of `scripts/container/` goes, since `scripts/` is to hold scripts alone: into `guidance/`, into
  `process/`, or into a folder of its own.
- **Rejected**: `guidance/` and `process/`: people and sessions look things up there. These files are handed to a session or a builder by
  the program that starts it, so a change to them is reviewed as code is, and one folder lets that rule name them.
- **Taken**: `one_tree_nested_by_kind` gains the kind `instructions/`.
- **Reopens**: the GM's word on where these files stand.

## The tools' logs in one folder of their own (2026-12-26, 503 T67; 503 FR-022)

- **Weighed**: where the logs that tools write and read stand once `docs/records/` goes: at the root, in `.tooling/`, or in the store
  outside the repository.
- **Rejected**: the root: 503 FR-022 rules it out.
- **Rejected**: the store: reviews and decisions cite these logs, and a review of a change reads them with it.
- **Taken**: `record_placed_by_who_cites_it` names `.tooling/logs/` for them. The old path is refused at the hand-in, since nothing reads it.
- **Reopens**: a log whose reader cannot find it there.

## No folder of measurements alone (2026-12-26, 503 T68 and S56; F503 FR-022, 503 request.md, 10:44 and 11:10)

- **Weighed**: engine and performance figures, and a unit several decisions rest on, left in `docs/records/measurements/`, against every
  measurement standing with what it was made for.
- **Taken**: `measurement_with_its_decision` holds for all of them. The last 207 units went to 31 decisions, 20 features and the standalone
  tasks' folder; four that nothing in force rests on were deleted. The old folder is refused.
- **Rejected**: the figures of standalone tasks in the closed tasks' folder: a path that changes as a task closes would break each citation.
- **Reopens**: a measurement made for none of the three, or units found in the wrong place more often than they are looked for.

## No folder of records (2026-12-26, 503 T69; F503 FR-022, 503 request.md, 10:44 and 11:10)

- **Weighed**: a further attempt after 484 T10, 484 T12, 503 T67 and 503 T68, not enough because one folder for every cited record filled
  with whatever had no other home, and the last two each took one part. Where the last of `docs/records/` goes: the map of the commits main's rewrite replaced, two notes on the triage of the
  pop-ups, and notes on work long done.
- **Rejected**: the map deleted, as the sorting of 2026-12-22 had it: since 526 T70 the sync and the landing read it to refuse a tree on
  the old history.
- **Taken**: `one_tree_nested_by_kind` loses the kind `records/`, and `record_placed_by_who_cites_it` places a cited record with what it was
  made for. The map is in `.tooling/logs/`, the two notes with `MODAL_ENTRY_DRIFT_CHECKED`; the rest is in git history.
- **Reopens**: a record something cites that was made for no decision, feature or task.

## No folder of guidance (2026-12-26, S1901; F503 FR-020, 503 request.md, 10:47)

- **Weighed**: a further attempt after 484 FR-006, 484's one process folder, 503 T69, 229 and S1900, not enough because a folder of guidance
  apart from the decisions and from the work let one rule be written in several places, and each left it standing. Where the last guidance, the research record's, goes: left in `guidance/`, all of it into `process/`, or to where it is used.
- **Rejected**: left there: it said 34 decisions over up to four times, and twelve passages were at odds with a later ruling or stale.
- **Rejected**: all of it into `process/`: the inventory of citation rules and the source tags are read by whoever edits the record, and by programs that
  work on it, so they stand in `research/`.
- **Taken**: `one_tree_nested_by_kind` loses the kind `guidance/`. The rules are process decisions (S1900); the rest is in `research/`. The folder holds an index
  of where things went until 503 T74 takes it away.
- **Reopens**: guidance that serves several subjects and is no process decision.

## The folder of guidance is gone (2026-12-27, 503 T74; F503 FR-020, 503 request.md, 10:47)

- **Weighed**: a further attempt after 503 T65, 503 T66, 503 T80 and S1901, not enough because each moved its own files and left the index for this
  task; and 503 T65 left the hand-in looking in the old folder for the building documents' unsearched decisions, a plain bug.
- **Taken**: the index deleted, once each line of the sortings was found in its place (F503, `sorting/guidance-compared.md`); no rule's words change.
  The hand-in looks in `map-data/buildings/`, as `RESEARCH_WAITS_ON_SWITCH.follow_up_filed` asks, and a flow test holds it there.
- **Rejected**: the index kept for whoever has the old path: `docs/CLAUDE.md` names the new places, and a missing file misleads nobody.
- **Reopens**: guidance that serves several subjects and is no process decision.

## A check's list beside its check (2026-12-27, S2187; 503 FR-024, 503 request.md, 10:54)

- **Weighed**: a further attempt after 484 T10, 484 T12, 503 T67, 503 T69 and 503 T71, not enough because the first four sorted records and logs alone, and
  their words, "a list a tool reads", sent a check's input to the logs; T71 moved four lists and put five off, develop's build not yet reading them
  at their homes (r746).
- **Taken**: `record_placed_by_who_cites_it` places such a list, or data a tool computes from, beside its tool. Nine now stand so.
- **Rejected**: `.tooling/logs/` for them: they are no log, and whoever changes the check edits its list with it.
- **Rejected**: the settings folder: none of them is a setting, so a reader looking for one passes over them all.
- **Reopens**: a list that two tools of different crates read.

## The settings are no kind of document (2026-12-27, S2195; 503 FR-024 and FR-027, 503 request.md, 10:54)

- **Weighed**: a further attempt after 484 FR-006, 484 T10, 484 T12, 503 T67, 503 T69, 503 T71 and S2187, not enough because the first made the
  settings a kind of document, the next four never asked about their folder, and the last two left the trials' log in it, which develop's build would have gone on writing at the old place.
- **Taken**: `one_tree_nested_by_kind` loses the kind `settings/`, and the link `docs/settings` is gone: the folder is `.settings/`. The trials'
  log is in `.tooling/logs/`, as `record_placed_by_who_cites_it` places a log.
- **Rejected**: the hand-in's refusal of a log at its old path widened to this one: the runner's look alone writes it, in the coordinator's
  tree, and git's merge carries a row written there before the move to the new path.
- **Reopens**: a second writer of the trials' log.

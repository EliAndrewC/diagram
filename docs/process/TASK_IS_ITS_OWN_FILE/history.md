## A file a task, and a word for the task of no feature (2026-12-19, 498 request.md; 498 FR-001 to FR-005)

- **Weighed**: general work in follow-up features, with a spec and a cap, or in one backlog of single files; the task's name in the
  file's name or not; and what to call a task of no feature.
- **Rejected**: the title in the file's name: it would change with the title, and every reference to the old name would be stale; symlinks
  or automatic updates could mend that, at a cost the bare id does not have.
- **Rejected**: "ticket": it could mean a feature or a task.
- **Rejected**: tasks as issues on GitHub, or in a database beside the code: a task kept in git closes, and reopens, with its code.
- **Taken**: `standalone_task`, `header_fields_read` and `malformed_reported`. The GM's words are in 498's request, "one backlog for
  general improvements, a file a task" and "tasks stay in git, fast-changing status does not"; that a malformed file is never dropped was
  the session's proposal, which he took ("The session's proposal he answered").
- **Reopens**: builders on several machines, other people joining, or over 1 in 10 of the last 40 hand-in conflicts needing a hand only
  for a shared task or plan file (a GUESS; at least 7 of 40 when git was kept): the terms on which it was kept.

## A feature's task too (2026-12-19, 498 request.md, about 22:15 and 22:25 EST)

- **Weighed**: files for standalone tasks alone, a feature's tasks staying lines of shared files, or a file for both.
- **Rejected**: lines for a feature's tasks: two filings side by side would go on meeting in one file.
- **Taken**: `one_file_a_task`, a feature's files in its own `tasks/` directory, the GM's words in 498's request.
  Answers RN-220 with `one_file_a_task`.
- **Reopens**: a listing or a lookup made slow by the number of files.

## The header's bound and form (2026-12-22, 498 T06)

- **Weighed**: a second command for a file or a form of `make task-add`; and what else makes a file malformed.
- **Rejected**: a second command: the rules a filing is held to would have to be kept in both (498 T06's plan section).
- **Taken**: one command; the bound of `header_fields_read`, `HEADER_LINES`, a GUESS; a known field given twice added to what
  `malformed_reported` names (the same section).
- **Reopens**: a sound file refused for its header's length.

## A file by default (2026-12-24, 498 T33)

- **Weighed**: the file asked for by `FORM=file`, or made unless a line is asked for.
- **Rejected**: the default changed with the first tools that could work a file: `make task-move` would have left an open task's file
  behind when its feature closed, so the default waited for that.
- **Taken**: the default of `one_file_a_task`, and `line_still_read` for the tasks there are.
- **Reopens**: the one move of the open tasks, after which `FORM=line` goes.

## An ident of its own (2026-12-25, 528 T44)

- **Weighed**: which decision owns this (528 T44's plan section names the first three; the reasons below were first written here):
  `FEATURE_TASK_CAP`, `LOG_ENTRY_IN_ITS_OWN_FILE`, `FEATURE_FILED_WITH_GM_APPROVAL`, `FEATURE_NAMED_BY_NUMBER`, made in the same task, or
  an ident of its own.
- **Rejected**: `FEATURE_TASK_CAP`: how many tasks a feature holds can change without changing what a task is written as.
- **Rejected**: `LOG_ENTRY_IN_ITS_OWN_FILE`: the same reason in part, conflicts, for records that are never edited and stand outside git;
  a task is edited, has a header and closes.
- **Rejected**: `FEATURE_FILED_WITH_GM_APPROVAL`: it says who lets a feature be filed.
- **Rejected**: `FEATURE_NAMED_BY_NUMBER`: how a text refers to a task, and the folder the task stands in, can each change while a task
  stays a file.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-30-00Z/` - 38 task files stand, 2 of them standalone and none malformed. Since the default changed, 37 tasks came
    as a file and 105 as a line, 89 of those in feature 528, whose first list was written by hand.
- **Reopens**: a rule on a task's file found in the code that this card does not hold.

## A type owed from the move on (2026-12-25, 498 T37; 498 FR-002)

- **Weighed**: where an open task's missing type is caught, and what a tool does that files a task with nobody to ask.
- **Rejected**: a type owed in the old layout too: no filing there asked for one, and the move gives it (498 T37's plan section).
- **Rejected**: a set type for every tool's task whose line shows none: a guess would be wrong and look right (the same section).
- **Taken**: `type_owed`, in the filing and in the reader, in the new layout alone.
- **Reopens**: a kind of work that none of the eleven types holds.

## `F=standalone` files one too (2026-12-25, S1505)

- **Weighed**: what the filings of a standalone conversion's close-out ask for, which name the feature they serve as `F=standalone`, as a
  builder's brief does.
- **Rejected**: each of them changed to `FORM=file` with no `F=`: every script and brief that names a task's feature would need the exception.
- **Taken**: `standalone_task` is asked for by `F=standalone` too. A filing that names nothing is refused as before.
- **Reopens**: a task filed as a standalone one by mistake through `F=standalone`.

## The types a filing left out are told (2026-12-25, S1089)

- **Weighed**: what a tool does where a task's words show a type its filer did not give.
- **Rejected**: a refusal: of the 213 types the signs gave over 140 tasks, 37 were wrong (`docs/process/question-lists/types.md`).
- **Taken**: `type_owed` tells of them in one line, and its suggestion reads `FILES=` beside the line.
- **Reopens**: the line shown at most filings and changing no task's type.

## The filing asks what needs a compiler (2026-12-25, S1539)

- **Weighed**: the GM's question whether the filing goes wrong about documentation tasks (`S1539`), and the two rulings on mixed tasks.
  497 T07 made the kind decide who gets a light tree, and 501 T23 added every measurement; both trusted the kind the filer typed.
- **Taken**: `compiler_asked` and `long_docs_apart`, asked at the filing.
- **Rejected**: the kind taken from the files against the filer's answer: a file list is often short of a file, and a task wrongly sent to
  a light tree costs a second builder.
- **Rejected**: every documentation part filed apart: the GM's own case, a file deleted beside the code reading it, is one quick task.
- **Measurements**: before the change.
  - `measurements/results/2026-12-25T18-30-00Z/` - 21 of 343 tasks built in a compiling tree since 2026-12-22T18Z changed documents alone, some
    of them commits that only file a note on a task.
- **Reopens**: a sample of the tasks filed after it, read once, with over 1 in 10 of the wrong kind (a GUESS); or over 5 of the last 50
  light tasks turned back (a GUESS). The count of open documentation tasks does not judge it: 69 were given their kind by hand that day.

## The filing asks whether a task about time or memory is a speed-up (2026-12-25, S1576)

- **Weighed**: the GM's words that such tasks going unfiled as speed-ups "itself is a process problem we need to fix" (`S1576`), against
  S1089's choice to tell of a type and never refuse.
- **Taken**: `speed_up_asked`: this one type is asked about, because its questions change what the work aims at. The others are told as before.
- **Rejected**: the type written by the tool where the words show it: most lines that speak of minutes tell what a fault cost.
- **Measurements**: before the change.
  - `measurements/results/2026-12-25T20-05-00Z/` - 134 of the 922 task files without the type would have been asked, about 1 in 7; 88 carry the
    type.
- **Reopens**: read on 2027-01-08 by that run's `asked-answers.py`: of the tasks asked and then answered, fewer than 1 in 10 filed as a
  speed-up (a GUESS); or more noes that filers gave unasked than tasks asked (a GUESS), a no typed by habit. Then the question only annoys:
  narrow its words, or take it out. A type given unasked and the close-out's own noes are left out, or they would hide the annoyance.

## The labels of new tasks are looked at again, and a type must name its subject (2026-12-25, S1711)

- **Weighed**: the GM's words "We should probably have some periodic calibration where we go back and check how accurate our recent filings
  have been" (`S1711`), and what the first look found.
- **Taken**: `labels_looked_at` and `subject_asked`; words on six types in `types.md`; a close-out's code fault typed
  by its file.
- **Rejected**: the look listed as owed by `make process-owed` alone: REVIEWER_CALIBRATION's trigger of 100 landings stood at 1,478 unmet
  that day (S11).
- **Rejected**: a reader agent of its own: the look's builder is a fresh reader already. It also rules on its own reading, so each ruling
  is kept as a row that another can read.
- **Measurements**: the first look, before the change.
  - `measurements/results/2026-12-25T22-30-00Z/` - of the 181 tasks of 2026-12-25 whose filer gave a type, 125 were right (69.1%), 24
    incomplete and 32 wrong. Of the 107 differences the reader was wrong in 51. Of 97 more that the move of `specs/` typed by their words'
    signs, 34 were right, 3 incomplete and 60 wrong, mostly for a decision or a path the line only names; `S1586` mends the signs.
  - The Speed-up question (`speed_up_asked`) would have asked 28 of the 181 and put 5 right; 2 speed-ups hold none of its words.
- **Reopens**: the share right no higher at the look after next (a GUESS): then `subject_asked` and the words added come out.

## All that a filing lacks in one refusal (2026-12-25, S1562)

- **Weighed**: on 2026-12-25 one filing of the coordinating session was refused for `LANDS_CODE=` and, tried again, for `SORT=`, and five more
  for `SORT=` alone, each a wake and a minute or more (its own count, in `S1562`). Each field had been added with a refusal of its own.
- **Taken**: `refused_in_one`.
- **Rejected**: a list of the owed fields in the usage text: what is owed hangs on the kind, the type and the line's own words.
- **Rejected**: a wrong value taken out of the printed line: the reason above the line says what is wrong with it.
- **Reopens**: a filing by hand refused twice for fields it lacked from the start.

## Token efficiency is a type, and the filing asks for it (2026-12-25, S1816)

- **Weighed**: the GM's words, "Is `token-efficiency` a type of task and/or feature label? It should be, because it is the main motivation for
  splitting that Makefile" (`S1816`): a type, a feature's tag, or both.
- **Taken**: both: the type Token-efficiency with its signs and its list, `tokens_asked`, and the tag `token-efficiency` in
  `.tooling/affects.json`. `subject_asked` takes it with the other types that say what is done and not on what.
- **Rejected**: questions on tokens put into the Speed-up list: they ask whose tokens and how often they are read, which no work on time has an
  answer to, and a split file is no faster.
- **Rejected**: the words "whole file" and "bytes" asked about too: most lines that hold them are on a size bar.
- **Measurements**: read from the titles of the 965 open tasks that day, by the words of `speed_up.rs`: 40 speak of tokens or context, and 8
  of these are there to save them. 22 tasks were given the type, the others by a turn, a review or an agent spent
  for nothing. The titles not found by a search were read by their opening words; `S1823` reads them whole. No open feature is there to save
  tokens, so none has the tag.
- **Reopens**: read on 2027-01-08 with `speed_up_asked`, from the `tokens:` rows of `make guard-log GUARD=task-add`: of the tasks asked and
  then answered, fewer than 1 in 10 filed with the type (a GUESS). Then narrow the words, or take the question out.

## No form files a line (2026-12-25, 498 T36)

- **Weighed**: `FORM=line` kept until nothing reads a line, or taken out once the one move was made.
- **Rejected**: kept: every open task is a file since 498 T13, so no filing needs a line, and one filed so would be lost once the readers of
  lines go (498 T36's plan section).
- **Taken**: `one_file_a_task` with no exception, and `line_still_read`, now of work from before the move alone.
- **Reopens**: nothing foreseen.

## A type owed by every open task (2026-12-26, 498 T14)

- **Weighed**: the tree asked for its layout before a type is owed, or a type owed by every open task's file.
- **Rejected**: the layout asked: no tree a tool works in has the old one (498 plan D4's two commands printed nothing).
- **Taken**: `type_owed` with no condition.
- **Reopens**: nothing foreseen.

## A class mark given as 0 is a no (2026-12-26, S86)

- **Weighed**: `make task-add` read `DETECTION=0`, `PERF=0` and `BUGFIX=0` as yes, since its recipe asked only whether the variable was
  set: 29 standalone tasks of 2026-12-25 were ranked ahead of ordinary work by it (the count is `S86`'s). `BLOCKING=0` alone was a no.
- **Taken**: `mark_yes_or_no`.
- **Rejected**: the 0 taken out in the recipe, as `BLOCKING`'s was: `DETECTION=no` would still be a yes.
- **Reopens**: nothing foreseen.

## An open task's line is read by nothing (2026-12-26, S1950)

- **Weighed**: the reading of an open task's line kept beside its file's, or taken out of every reader. Counted that day, 178 open task
  boxes stood in `tasks.md` files, every one in a closed feature (`git grep -cE '^- \[ \] T[0-9]' -- 'specs/**/tasks.md'`).
- **Taken**: `line_not_read`, in place of `line_still_read`; ticked lines stay read, since closed features keep theirs there.
- **Rejected**: the line dropped with nothing said: one written by hand would be work nobody knows is open, so `make spec-lint` names it, which also
  answers S1486, the first list of a feature written by hand.
- **Reopens**: nothing foreseen.

## An open task's plan section is read from its file alone (2026-12-26, S2014)

- **Weighed**: the reading of an open task's section in `plan.md` or `plan/` kept beside its file's text, or taken out of every reader. That
  day four such sections stood there, all of feature 503 (T71, T74, T76, T77), and were moved into their files; two repairs' of
  ticked tasks stood there too (503 T108, 529 T09) (`git grep -nE '^###? [ST][0-9]+'` over the open features' plans).
- **Taken**: `line_not_read` widened to the section; `make spec-lint` names one left in the plan. `make file-staged` no longer files a
  changed `plan.md` as `make task-add`'s own: no filing has written there since S1950.
- **Rejected**: no section read from `plan.md` at all: a repair of a ticked task writes its own there (`docs/instructions/builder/fix.md`).
- **Rejected**: the section's old versions hidden too: the history of a plan (`plan/history.rs`) still shows what stood there, since it is read
  for what a review saw.
- **Reopens**: nothing foreseen.

## A task's own section is read where its feature has no plan.md (2026-12-26, S2088)

- **Weighed**: a first attempt at this trouble: S2014 brought it out and did not set out to mend it. The Stop hook's walk of performance work
  (`readings::open_where`) read no section unless `plan.md` stood, a gate from 451 T313 that hid nothing while sections stood in that file.
  check-4218 was red by it. The test's fixture alone mended, or the walk too.
- **Taken**: `line_not_read` as it stands, kept by the walk (`readings/marked.rs`): it asks for no `plan.md`. The test writes the heading into the task's file.
- **Rejected**: an empty `plan.md` in the fixture: the test would pass while the walk stayed blind. S2073 landed
  that first, for the red; it is taken out here.
- **Reopens**: another reader found that passes over a task's section for want of a `plan.md`, beside the two that S2094 holds
  (`spec_dir::has_plan`, `task_withdraw.rs`).

## No list of tasks in an open feature (2026-12-26, S1536)

- **Weighed**: the lists kept for the GM's review box and the `## Occasions` section, or taken out of every open feature. On 2026-12-25 the GM
  said: "I just looked at a couple of features, and I see we have both tasks.md and tasksdone.md, which is not how that works". Seven open
  features still had a `tasks.md` on 2026-12-26 and none a `tasks-done.md` (`ls specs/open/features/*/tasks.md`).
- **Taken**: `no_list_in_open`. The occasions of 417, 444 and 452 moved into their `plan.md`, where the review check reads them; the seven
  files went. What asked for a `tasks.md` to know a feature by asks for its tasks: the push's plan review had passed over a feature without one.
- **Rejected**: the lists of closed features deleted too: they hold the tasks ticked while a task was a line.
- **Reopens**: a note about a whole feature that has no place in its plan or spec.

## The tools of an open feature's list go where nothing can bring one (2026-12-26, S2100)

- **Weighed**: a further attempt after 477 T221 to T235, 477 T08 and S1537, not enough because their rules served a list that S1536 took
  away. All of the tools it left out at once, or each where no commit of before
  S1536 can still reach it.
- **Taken**: `no_list_in_open` as it stands. The merge of `staging` and `develop`, the tick and the close know no list any more. A finished
  feature left open is known by having no open task, where `closing_report::unclosed` looked for the GM's box and so named none.
- **Rejected**: the carry's rules out now: main still lacks S1536, and a taking of main stopped on a `tasks.md` as late as 2026-12-18
  (figures: `UNFINISHED_CARRY_LANDS_NOTHING`'s entry of this task). S2110 holds them, S2111 the eject's untick of a line.
- **Reopens**: `origin/main` holds S1536.

## An eject puts no line back (2026-12-27, S2111)

- **Weighed**: a further attempt after S1536 and S2100, not enough because the first took out the lists and not what writes them, and
  the second left the eject's untick of a line (477 T354) to a task of its own. Out now, or
  once `origin/main` holds S1536, as the carry's rules wait.
- **Taken**: `no_list_in_open` as it stands, out now. Every eject acts on `staging` and reverts only what `develop` lacks
  (`eject_revert/develop.rs`), and no commit of `staging` that `develop` lacks touched a list on 2026-12-27
  (`git log develop..staging -- 'specs/**/tasks.md' 'specs/**/tasks-done.md'` printed nothing). How far `main` is behind has no part in it.
  A task ticked as a line stays ticked and is named `ticked`.
- **Taken**: an untick reads `plan.md` and its parts alone for a section its tick archived. It had read the task's own file as one, so an
  older archived section of that task was moved into the open plan.
- **Rejected**: the line put back where the feature is closed: the untick opens that feature again, and its list with it.
- **Reopens**: an `eject` line of the lane's log that names a task as `ticked` and not as `unticked`, its tick in the change or after it.

## A filing refused for its type is told the sorts of any it may take (2026-12-27, S1850)

- **Weighed**: a further attempt after S1562, not enough because of a plain bug: it told the sorts of the types a line shows and not of the
  type its filer then took, did not say that
  a Move or a Speed-up cannot stand alone, and printed no line where a sort was given for one type of two. On 2026-12-26 at 04:37Z a filing of `Move` was
  refused for a second type, for the sort of Move, then for the sort of Lane, and seven more filings that day were refused for a sort
  after a refusal for their type (the sessions' transcripts).
- **Taken**: `refused_in_one`, as it stands now.
- **Rejected**: the sorts of the types the line shows alone: four filings of 2026-12-26 refused for a type then took one the
  line did not show, three of them Check, and were refused for its sort.
- **Reopens**: a filing by hand refused for a sort after it was refused for its type.

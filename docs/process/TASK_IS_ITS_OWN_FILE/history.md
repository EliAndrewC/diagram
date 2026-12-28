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

## A task's own section is read with no plan.md by every reader (2026-12-28, S2094)

- **Weighed**: a further attempt after S2088, not enough because other: it mended one reader of several, the Stop hook's walk, and filed the
  rest here. The cause: a reader took a missing `plan.md` for a missing section. A `plan.md` asked of every feature, or that question taken out of the readers.
- **Taken**: `line_not_read` as it stands, kept by the one question the readers share (`spec_dir::has_plan`), by the withdrawal, which passed
  over the standalone tasks' sections too, and by the plan crate's one read of a plan (`once::read`), which S2094 did not name.
- **Taken**: a withdrawal refuses only text written in since the filing. Of 213 standalone tasks withdrawn since 2026-12-25, 10 held text that
  was no template and 9 of those held what they were filed with, as 86 of 114 open ones do: a finding the runner wrote, not work.
- **Rejected**: the plan stage dropped for a feature with no `plan.md`: that the feature owes one is still said at a tick (`once::plan_bytes`).
- **Reopens**: a task said to have no section, or withdrawn, while its file holds a filled one.

## A filing that takes a step or a wait off a builder is asked about tokens (2026-12-28, S2638, `tokens_asked`)

- **Weighed**: a further attempt after S1816, not enough because the rule was too loose: it asked only of the words token, context and prompt
  cache, and work that ends a turn seldom says one. Of ten open tasks that save tokens, five said nothing of them where a program looks.
- **Weighed**: a program's own filing asked too, or given the type where it is made. It has nobody to ask, and the watchdog's was refused for
  want of the answer four times from 2026-12-26 to 28 (S1997).
- **Taken**: `tokens_asked` as it now reads, and the type on nine open tasks. The watchdog's word answers for itself, and its filing of a step
  to take out, and that of a busy day, carry the type.
- **Rejected**: `wait` or `step` alone: 274 and 230 of the 2,033 titles read by script on 2026-12-28 hold them, mostly of tests, locks and
  tasks that wait on others. The words taken ask 52 beside the 88 asked before; of the 16 of those that are open, 9 save tokens.
- **Reopens**: of the filings asked by the new words and answered, fewer than 1 in 10 given the type (a GUESS); or an open task found that takes a step or a wait
  off builders or agents and neither has the type nor was asked.

## A bug's task says how bad the bug is (2026-12-28, S2665, `severity_said`)

- **Weighed**: a further attempt after 501 T23, S86, 471 T18 and 529 T14, not enough because a question was missing: they asked where a bug ranks, whether it
  is one and what brought it in, and none how bad it was. A bug said `bugfix: yes` and no more. The GM, 2026-12-28: "an edge case that has not actually come up but could
  ... is itself categorically different than something that causes real headaches for us", and "I do not want to just cargo cult those
  things, especially if severity as its own field ends up being more overhead than what we actually need".
- **Taken**: `severity_said`, the word in place of the 1, so that no question is added; `BLOCKING=`, asked of every bug until now, is
  asked of none. What caused it is written as `REGRESSES=` writes it. `make task-time` counts each word apart.
- **Rejected**: `bugfix: major` in place of `bugfix: yes`: every reader of the class, those of old measurements too, asks for `yes`.
- **Rejected**: a severity asked of a `KIND=local/` filing with no `BUGFIX=`: a question added.
- **Reopens**: once 50 bugs are filed with it, of twenty read by another more than 4 would be given another word (a GUESS), or nothing reads the field.

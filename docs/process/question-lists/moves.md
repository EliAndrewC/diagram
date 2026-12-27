# The question list for a move

Written on 2026-12-25 (S1096) at the GM's word that the lists not yet written should not wait. He has not read this one. It is in the
form of the Hook list he signed off ([hooks.md](hooks.md)). `make task-add` writes its questions
into each new task of the type, and `make decide` and the hand-in ask for the answers (S1090).

A move puts the same thing in a new place, splits it, renames it or deletes it ([types.md](types.md)). The behavior stays as it was,
so the danger is whoever still looks in the old place. There are eight questions. The first is asked before the work starts, because
the answer may be not to move it.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer, and neither is a
review nobody asked for. The rules are in [answering.md](answering.md). A bar marked GUESS has not been measured.

| # | The question | When | Moved or renamed | Split | Deleted |
|---|---|---|---|---|---|
| 1 | Is it worth doing, and is this the right home? | before | yes | yes | yes |
| 2 | What still uses the old place, and could the search see all of it? | both | yes | yes | yes |
| 3 | What is already running or under way when it happens? | before | yes | yes | yes |
| 4 | Does everything that watched over it still see it? | after | yes | yes | no |
| 5 | What does someone get who still goes to the old place? | after | yes | yes | yes |
| 6 | Does the split follow what is used together? | before | no | yes | no |
| 7 | Is anything lost that we would want back? | before | no | no | yes |
| 8 | What ordinary work has gone through since? | after | yes | yes | yes |

**When the way we work changes too**, and not only where a thing stands, the feature is a changeover. It answers
[changeover.md](changeover.md) once, for the whole feature, and each of its tasks answers this list for the part it moves.

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note -->

# The questions

## 1. Is it worth doing, and is this the right home?

- **SETTLED BY**: one sentence on who reads or uses it, and one on what the old place costs them today. A size limit that refused the
  file, or a rule that says where such things go, is a cost; name it.
- **DEEPER WHEN**: nobody can name a cost; it has been moved before; or the reason is a size that no rule sets. Then look up why it
  stands where it does and what the last move was for. If there is still no cost, stop and do not move it.
- **What happened**: about a third of the project's files were records of past runs, one small file for each event, and every search of
  the files had to pass over them. Another time a split was given "10,000 to 20,000 lines" as its goal, a figure written from memory.
- **It would have caught**: the goal from memory, before the split was planned. The records would have been asked who reads them.
- **From**: RN-010, RN-029, RN-049, RN-126, RN-179, RN-181, RN-207. Answers RN-050.

## 2. What still uses the old place, and could the search see all of it?

- **SETTLED BY**: the search as it was typed, how many uses it found, and what became of them: changed, or left for a named reason. It
  covers code, tests, comments, guides and settings, and leaves out no folder without saying so. It is run again when the work is done.
  The `CLAUDE.md` of the folder left, and of the one gone to, is opened as well and put right: a folder's own guide names its files with no
  path, so a search for the old path does not find them.
- **DEEPER WHEN**: the name can be written another way: put together from parts, written as a search pattern (`switches\.json`), given
  as a link from a file nearby, or not written at all because the code follows a rule such as "every file in this folder". Or something
  outside the repository uses it. Then search once for each of those ways, and look at the outside things by hand.
- **What happened**: when develop became the shared branch, filing a task still went to main. Two batches failed over it, at an hour
  and a new review each. Another search left out the tests and the comments, and found about two thirds of the work.
  On 2026-12-27 five lists left `.settings/` after a search for `docs/settings`, and the folder's own guide went on listing them (S2187).
- **It would have caught**: the tests and the comments, for certain. The filing, only if someone asked which code follows the rule and
  not only which code names the branch.
- **From**: RN-053, RN-094; conversion 7, conversion 19; sites 1, sites 2. Answers RN-054. Answers RN-094.

## 3. What is already running or under way when it happens?

A search sees only the files as they stand now. A program built yesterday still knows the old place, and so does a change that another
builder has not handed in.

- **SETTLED BY**: one line on each of two things: which programs run from an older build or an older copy and touch what is moved, and
  which open tasks change the same files, by a search of `specs/open/` for their names. For each, what it will do when the old
  place is gone.
- **DEEPER WHEN**: a long-running program or a hook reads it, or another builder is at work on the same files. Then either the new
  place is made first and the old one removed later, or the move waits, or the search of question 2 is run again on the shared branch
  just before the landing.
- **What happened**: three fixes to hooks waited over two hours, because sessions ran main's copy of the hooks and not the one just
  mended. Another time eight tasks ran at once in one part of the code, and 5 of that night's 8 new faults came from there.
- **It would have caught**: neither, as neither was a move. They show that the copy in use is not the copy in the files. The two moves
  in the trial below that went wrong this way are the better evidence.
- **From**: RN-067, RN-101, RN-116, RN-183; the third question of [changeover.md](changeover.md). Answers RN-138.

## 4. Does everything that watched over it still see it?

A test, a check or a review that looks in the old place finds nothing there, and finding nothing usually counts as passing.

- **SETTLED BY**: the checks, tests and reviews that covered it, by name, and for each one sign that it looked at the new place: the
  file in its output, or its count of files the same before and after.
- **DEEPER WHEN**: a check chooses what it looks at by folder, by file name or by a list. Then put one fault into the thing in its new
  place, see the check fail, and take the fault out again.
- **What happened**: two references were written in a way no check reads, and went unnoticed. The check that asks for a review of a
  changed drawing knew only the folder of the old drawing code, so a drawing changed in the new one and no review was asked for.
- **It would have caught**: the drawing check, if it was asked when the drawing code moved.
- **From**: conversion 19; sites 1, sites 2; the second question of [changeover.md](changeover.md).

## 5. What does someone get who still goes to the old place?

- **SETTLED BY**: the old place tried once, by the command or the path people used, and what came back: the new place, an error that
  names it, or nothing. If nothing, one sentence on why nobody will be misled.
- **DEEPER WHEN**: code reads the old place and takes "not there" for an answer, such as "never set" or "none owed"; or it works only
  if the session remembers the new way. Then make the missing thing an error that says what moved, with a test.
- **What happened**: after filing had moved off main, the session was asked not to push to main while a batch was landing, and did it
  again. Nothing in the old way of doing it said no.
- **It would have caught**: the second time.
- **From**: RN-028, RN-053, RN-058, RN-130. Answers RN-054. Answers RN-130.

<!-- PROCESS: CRATE_SPLIT_BY_ITS_USERS.saving_outweighs_cut -->

## 6. Does the split follow what is used together?

- **SETTLED BY**: for each part, one sentence on what it is about, and who needs it without the others. For code, also which parts must
  be built again when one changes, how often it changes, and what the split costs once, which a replay of the saving leaves out: tests
  moved away from the code they cover, more manifests, and dead builds in every tree's cache. The hourly sweep takes only the builds that a
  `Cargo.lock` or `Cargo.toml` proves dead, so say whether this split leaves any other. Say too whether it puts generic code where two
  crates meet, which can make every build of its users slower. For a page, which reader now opens fewer words.
- **DEEPER WHEN**: most users need every part, or the line was drawn by size alone. Then list who uses what, from the imports or the
  links, and draw the line there. If no line separates them, do not split it for speed or for reading; where a size limit forces it,
  say so.
- **What happened**: any change to the hooks' code rebuilt 27 other parts. The first two splits planned for it were each "in two by
  lines", and nobody had looked at which part uses which. And crate splits left builds that nothing could use again and the
  sweep of the day did not know as dead: 105.8 GB by 2026-12-19, and 95.7 GB by 2026-12-22.
- **It would have caught**: those two plans, which the GM's questions stopped, and the dead builds, both times.
- **From**: RN-123, RN-202, RN-207. Answers RN-202. Answers RN-207. Answers RN-233.

## 7. Is anything lost that we would want back?

- **SETTLED BY**: what it still does, in one sentence, or the date it last did anything; and whether all of it is saved elsewhere, with
  the command that shows it. Work in git is saved. If something is not, whether doing it again would cost less than looking it up.
- **DEEPER WHEN**: it also checks or refuses something; it saves time by being kept, as built files do; or it is saved nowhere else.
  Then name what takes over each thing it did, or keep that part and delete the rest.
- **What happened**: the old copies of the project held changes saved nowhere else. The GM chose to delete them all the same, as
  doing that work again would cost less. Elsewhere, a cleaning threw away files that had been saving time, and the old hourly reviewer
  stayed in the code long after it was switched off.
- **It would have caught**: the files that saved time, and the old reviewer. The old copies were decided well: this is how it should go.
- **From**: RN-002, RN-003, RN-133, RN-141, RN-171; declined: build-levers, shallow-clones. Answers RN-133. Answers RN-171.

## 8. What ordinary work has gone through since?

- **SETTLED BY**: the everyday commands that touch the moved thing, by name, each run once on the new place, on a copy if it cannot be
  undone. For a page, one reader or tool that opened it there. For code whose tests all ran, the tests are enough.
- **DEEPER WHEN**: one of them fails. Then mend it, and run every command of the same family, not only that one. If a command cannot
  be tried before the landing, say which, and who looks after it and when.
- **What happened**: on 2026-11-26, 254 of the 267 things in force had no record of whether they worked. The first real use after a move
  is the cheapest such record there is.
- **It would have caught**: little there, as few of the 267 were moves. The last case of the trial is the better evidence.
- **From**: RN-001, RN-020, RN-029, RN-136.

# Tried on five past cases

This was done on paper, from the records, on 2026-12-25. All five are moves that went wrong, and none of the collected questions was
written from them. The first two come from one of the examples [types.md](types.md) gives of a move, the third from another. They were
read before the list was finished, so the trial shows that the list can catch them, not that it would catch the next one.

| Case | What went wrong | Caught by |
|---|---|---|
| **The switches moved with the guides** (484 T13; 477 T174, T176) | Two settings files moved to a new folder. The hook and the lane ran from older builds, looked in the old folder, and took the missing file for "never set". Every builder was refused, and the lane left its usual way of working without a word. | **3** and **5** |
| **The permit that could not be had** (477 T307) | The same move left the old path in two search patterns in a hook. For a day the hook refused an edit and named a permit, and the tool that gives the permit refused it as well. | **2**, only by its deeper look |
| **The name that moved while another builder used it** (494 T39; 489 T72) | A shared name moved, and everything using it in the tree was changed. A task not yet landed used it too. Each was right alone; together they did not compile, and a repair was needed. The same happened the next day with a test (494 T58). | **3** |
| **The record deleted as unused** (484 T29) | A page was deleted because a script found nothing that named it. The script left out the folder in which another page linked to it. A check caught it before it landed. | **2** |
| **The tasks given a file each** (498 T13; S1502) | On 2026-12-25 each open task became a file of its own. The whole move had been tried on a copy first. Within 35 minutes the command that closes a task refused, as it still read the old list. | **8** |

What the trial shows:

- **Question 3 is there because of the trial.** The seven others came from the collected questions. The name that moved passed all
  seven, and the switches were caught only by the deeper look of question 5. So question 3 was added, and joined to the notes and the
  changeover question that ask nearly the same.
- **Four of the five are caught by the cheap look.** The permit is not. A plain search for the old path passes over it, because in a
  pattern the dot is written `\.`. Only the first of the reasons to go deeper finds it, and that line was written with this case in mind.
- **Questions 1, 4, 6 and 7 caught nothing here.** That may be the choice of cases, as all five were noticed within a day. A
  check that has gone blind says nothing. If the first real tasks show the same, these four are the first to be dropped.
- **The trial does not show** how long the answers take, or whether someone in a hurry would answer honestly. That needs real use.

# What was left out, and where it went

- The two collections hold 6 questions under Move and 2 under other types that name Move as well. All 8 are in the list, joined where
  two ask nearly the same thing.
- Of the 16 asked of every type, six are partly here: whether it costs us anything, whether we keep changing it, whether a guess has
  become a goal, whether it depends on the session remembering, whether what we delete still saves time, and what shows later that it
  worked. The others are not repeated.
- "If this machine were lost, could we start again from what is saved?" is asked only of what is deleted. As a question about
  the whole project it belongs to no one move.

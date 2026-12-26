# 529-process-changes-learn - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-26 -->
### T09 repair r721 (snapshot check-4025 red in rust/guard/shared/lane_facts test: one setting had no place)

- **Approach**: T09 is handed in again as it stood, on a base where the row `docs-apart-min` of `docs/settings/knobs.json` says `general`.
  **The cause**: S1539 added that setting to the list and T09 the test that every row has a place, each green in its own tree; the snapshot
  was the first tree to hold both. The test was right: it named the one row with no place, and how to mend it.
  **The fix**: the row's place, `general`, put on staging by 84c0e94ccc after the snapshot was cut, and kept here. It is `general` and not
  `never moved` because its value is a GUESS nobody has tried, so it may well move. The count in the history entry of
  `SETTING_CHANGED_WITHOUT_TASK` follows: 52 rows, 14 of them `general` (observed 2026-12-25, method: `jq` over the list).
  **Every other site**: no other row lacks a place, and no builder's tree holds a setting this list does not (observed 2026-12-25, method:
  `jq` over the list here and over the list of each tree in `.worktrees`). A setting added after this lands meets the test in its own tree.
  **Its test**: `every_setting_has_its_place_and_every_sheet_its_setting`, the red one, unchanged.

Questions taken out: Check - the repair changes no check; T09's answers stand in `tasks/closed/F529.T09.md`, handed in with it.
Questions taken out: Rule text - the repair changes no rule; T09's answers stand in `tasks/closed/F529.T09.md`, handed in with it.

<!-- plan-archive: archived 2026-12-26 -->
### D11 A sheet for each setting that is tuned (T09 to T11; FR-019 to FR-025)

- **The place of each** (T09): a field on the setting's row of `docs/settings/knobs.json`: `sheet`, `general`, or `never moved: <why>`. The
  three switches outside the list (`claims`, `port`, `research`) get rows of the same kind. `make tiers` prints it, and a check refuses a new
  row without one. Of the 48, six were moved since 2026-12-01 (observed 2026-12-25, method: `spec/02-settings.md`, Why), so most lines will
  say never. The two other settings records, `step-back.json` and `builder-policy.txt`, have no row there: the line of each stands in its
  entry in `docs/settings/CLAUDE.md`. The first is an on/off switch, unmoved since 2026-10-21. The second is never moved to see how it goes:
  its line says that the GM's words alone set it, as they did in December.
- **One that is moved after all** (T11). A setting whose line says it is never moved has no sheet, so its set goes through the general one
  (FR-024): it is set at once, the answer says it has no sheet, and its figures are taken. The line is no longer true, so the same commit
  changes its place to `general`. That was its first move; the second files the task for a sheet. This holds for the switches' and the
  step-back's own commands too. `builder-policy.txt` has no such command: whoever writes the GM's words into it takes the general sheet's
  figures by hand.
- **The form of a sheet** (T09): a page a setting, `docs/settings/sheets/<setting>.md`, whose table a tool reads: a figure, whether the
  setting is judged by it or it explains, its command with the span left open, and how large a difference counts. Under it, the span, the
  other settings that do affect a trial of it, each with the reason (FR-021), and the past trials. `general.md` is the fallback.
- **The first four** (T10): `builders`, `compiler-places`, `builders-light` and `research-trees`, from the reasons and figures on record. A
  trial with no figures is entered as such, never filled in afterwards. `research-trees` has only one value on record, 9 since 2026-12-24, so
  its sheet begins with that and no trial.
- **What spoils a trial** (T10; FR-021). Each of the four sheets names the settings that do affect a trial of it, with the past trial that
  shows it: this is the list the form keeps under the span. A setting that no past trial shows to matter is left off, and the sheet says what
  was looked at. The list is a starting answer, changed as trials show more.
- **What a value is judged by** (T10; FR-022). One new command prints, for a window, the tasks landed an hour in all and for each kind, and
  the time compiled tasks take from their take to their hand-in, by the pool's log. The kind is read from the task's tag, as the light
  builders' reader does: research is `docs/map`, documentation is the other work whose tree compiles nothing, and compiled is the rest.
- **The line for a squeeze** (T10). T10 takes the scatter before it sets a line: how far each figure moves from one hour to the next over
  hours in which no setting was moved. The line begins at twice that (a GUESS) and stands on the sheet, where it is changed like any figure of
  it. T10 rewords `count_recorded` with its history entry, which gives his words of 1:25 PM ET.
- **The commands of the compile sheet** (T10), for each thing the GM named. Memory, the processor and stalls: `make sampler-report`. Waits on
  the disk: `make sampler-report` too, its "io full avg60" and "io full avg300". How long builders are blocked on the compiler:
  `make sampler-report`'s slot-wait minutes a tree-hour, and `make measure-compare`'s blocking by category. How long tasks take:
  `make task-time`. How long promotions take: `make tier-counts`, hand-in to `develop` and `develop` to `main`. One gap is left: T10 finds out
  whether the waits count a build that has started and then waits for a compiler place; if no command prints that, T10 adds it.
- **What limits the documentation places** (T10). His view is memory; the reason on record for the last set, 25 to 15, is that at 20 "the
  writers took a third of the processor, load 114". The sampler's samples of the hours at 9, 17, 25 and 15 places are compared first: memory
  in use, memory stall, processor stall, tasks landed. If they do not settle it, one trial is run with nothing else moved. The builder asks
  the session for that set, since only its tree can make it.
- **What the light and the research places take from compiled work** (T10): the processor and the memory their sessions use at each count, on
  both sheets. `make sampler-report` gives them for the whole container; where no command gives them for those trees apart, T10 adds it.
- **The tool** (T11): `make tiers SET=` and `make builders-set` write the value first, then start the sheet's commands over the span before as
  a process of their own. The watchdog starts those of after when the span has passed. Both are kept beside the sheet and in one line of its
  trials. `FIRST=` on either command names the kinds put first for now; left out, none is, and the answer says so. The look judges by it
  (FR-022), prints the split each time, and tells the session once of a judging figure that got worse by what counts, or of a squeeze nobody
  asked for. The trial's line keeps `FIRST=`, the values the other settings with sheets stood at, and each set made within the span. With the
  general sheet the answer says "this setting has no sheet", and the second such set files a task for one.
- **A set while a trial runs** (T11; FR-023). The value is written first, as always. Then the command prints each trial then running on
  another setting, with its sheet's starting answer, and how to answer:
  `make trials SET=<setting> CHANGE=<setting> IS=<spoils or goes-on> WHY="<reason>"`, which with no arguments lists the trials. `goes-on`
  without a reason is refused, the answer alone and never the set. The answer can be given until the look. Where none is, the starting answer
  stands and the trial's line says that nobody answered. A spoiled trial still gets its look and keeps its figures, marked not judged, and
  tells nobody. The look prints every change inside its span with its answer. A setting set again during its own trial ends that trial.
- CHOICE: a set is never refused, and the tool never sets a value back. CHOICE: with no answer the sheet's own stands. CHOICE: sheets before
  the tool, since the session can use a sheet by hand on the day it lands. The modes he describes are not built: each trial's line keeps what
  a set of values for one would be made from.
- Its figures as a process change: it works - trials with both sets of figures, of the sets made (line: 9 in 10, a GUESS; before: none, as
  nothing took them); it broke nothing else - the time a set takes (line: 5 seconds, a GUESS); it was used - sets through a sheet (line: ten
  by the third look). The first could look good while values still go back on a kill alone, so SC-012 is read beside it, or while a squeeze is
  entered as a gain, so SC-014 is too.

<!-- plan-archive: archived 2026-12-26 -->
### D2 The rule in the task's file (T01; FR-004, FR-005)

- `RULE=` takes `serves <IDENT>.<rule>`, `changes <IDENT>.<rule>`, `adds <IDENT>.<rule>: <the rule in a sentence>`, or `none: <why>`;
  several with `;`, the one its figures judge first. `adds` names a standing decision or a new one. Those three words are the marker
  extended to all three ways: `capture.rs` reads them in the field as it reads `changes` in a line today.
- A rule on no card is refused from the first day, since a wrong name helps nobody. A filing that names none is told so and passes until T05.
- A filing by a tool writes `rule: unsettled`. A task filed before this, with no field, is read the same way at its start, so no open task
  is edited.
- The brief prints the rule as its card has it. It compares the card and the history (for `adds`, those of the decision it joins) with what
  stood when the task was filed, and lists rules added since that are near. Only where it finds something does it ask for a line that
  confirms the rule or names another; the builder writes that in the task's file.

### D3 Two checklists and no default (T02; FR-001, FR-002)

- This builds on S1103's change and takes back one thing in it: the one page with marks. S1103's history entry rejects a second page, since
  `one_checklist` keeps one. T02 adds the entry that reopens that, with his words of 11:55 AM ET, and changes `one_checklist`.
- `docs/process/tooling-checklist.md` is new: what "tooling" means, the questions S1103 marked, the block and the worked example. The
  approach page keeps its name, is retitled the map checklist, and loses the marks. CHOICE: a page each over one page in two parts. The page
  is 13,886 bytes and the bar for a page is 20,000 (observed 2026-12-25, method: `wc -c` on `staging`), which the block and the example would
  pass. CHOICE: the old name is kept, so only the places that speak of tooling change, and not all 63 files that name the page
  (observed 2026-12-25, method: `git grep -l` over the documents, code, scripts, agents, tests and standalone tasks).
- The reader in `plan/approach.rs` picks the page by the task's domain. With none, `make decide` refuses and names both. The 69 are given
  theirs once, in the same work: `map` for a task of the type Map, else by the files it names, the doubtful ones read by the builder.
- **The size, honestly**: large. The code is small, as S1103 left it one reader. The writing is most of it: the new page, the block, the
  example shown twice, the hand-edit question, S1509's history and the 69 tasks.
- A tool's finding takes the domain of the task it names, else of the files it names; where neither settles it, the tier review's finding
  carries the word its reviewer gives. `change_kind::carried` stops ending in "tooling".

### D5 The block, and what answers it (T02, T03, T05; FR-003, FR-007, FR-008, FR-010, FR-011)

- The block asks: the rule; is this a further attempt; why the earlier one was not enough; what mends that; the three figures;
  whether the first could look good while what was complained of goes on; and which of them, missed, would be ongoing damage.
  "No rule" with its why ends it. It is in the form S1089 reads, so it is written into a tooling task's file as a type's list is.
- Until T05 the page says that the block is on trial and that nothing refuses work without it.
- The history entry says it in fixed words, so that a tool can count them: its `Weighed` bullet opens "a further attempt after <tasks>, not
  enough because <reason>", the reason one of FR-007's.
- **The worked example** (FR-015) has two columns. S1509 at first: a lone `.` for a turn with nothing to say, and a count that leaves such
  turns out. What it should have answered: the cause is the needless wake, which was left standing; and the count cannot see its own failure,
  so the turns that end with nothing to tell are counted as well. S1532 is named as what followed.
- At the hand-in T05 refuses a process change whose rule is cited in none of the files it changed, or whose rule's history names no such
  task. A rule taken away owes the entry alone. It also refuses there a process change that wrote no `looks` trigger (D8).
- The hand-edit checklist gains the same block as its question 10. The refusal for a hand fix is in the coordinating session's own scripts,
  outside the repository. So T03 adds `make hand-fix COMMIT= ANSWERS=<file>`, which checks the lines and keeps them in the git common
  directory, and the session's scripts call it. Those scripts are the session's to change, so T03's report tells it, on a line of its own,
  that `make hand-fix` is live, from which commit and in what form; until then a hand fix answers the checklist as it does today. The reader
  of the hand fixes (D8) also lists any commit on `develop` that no hand-in, filing or such record accounts for, so a fix that went round the
  command is found.

### D7 The trial before anything is refused (T04; FR-016)

- Each case is a scratch copy of the tree as it stood before the work: S153 (before 328a151204), 464 T123 (before caf63fab8d), S1509 (before
  d8d6c490d8), RN-070, one entry drawn by a seed that is written down first, and two first attempts. 464 T123 and RN-070 get today's
  histories, cut as FR-016 says. An agent gets the block, the copy and the case in a sentence. S1509's is caught only where the answer brings
  out both faults: the wake left standing, and the figure that could not see its own failure.
- Then `spec-fidelity` gets the five repeats answered "first attempt", and one of them answered "no rule". Each runs its search in the case's
  own scratch copy, whose histories end where the case does, with today's `make rule-history` pointed at that copy.
- That is 13 agents at the least (7 and 6), and a fresh one for each case replayed again, the two first attempts among them. A builder is
  refused agents that are no defined check (`SPLIT_OK`), so this plan asks for these by name.
- Passing is SC-003 and SC-004 as written. A miss changes the page or the criterion and that case runs again. Where the page changed, the two
  first attempts run again as well: a block made stricter to catch a miss could begin to call first attempts repeats. After three rounds
  (GUESS) with a miss still standing the task is set down with what failed, and T05 does not start.

### D8 The looks and the daily run (T06, T07; FR-012 to FR-014)

- **The trigger**: kind `looks`, with the task, the rule, and three figures of the `figure` trigger's fields and the value before; a
  figure no command gives says who reads it and how. The use count also says by which look it is to be judged, the third if it does not.
  The change's own commit writes it in the `ident.json` of the first rule it names. So a change taken out again takes its looks with it,
  with no code for that.
- **When**: the start is the `promoted` line of the lane's log whose `develop` first holds the change, not the commit's own date, which can
  be hours before. Tasks are counted by `landed.rs`.
- **Who takes them**: the coordinator's watchdog, or its stand-in when no session runs. CHOICE over the lane's runner, which is not up on a
  quiet day, when FR-012's latest time matters most. Every ten minutes (GUESS) it asks what is due and starts the looks as a process of
  their own, so that a slow command never holds up the watch.
- **What is written**: a line a look in the decision's `measurements/looks.jsonl`. `measurements.jsonl`, whose last line starts a
  landings count again, is left alone. All looks due together are one commit, filed onto `staging` as the tier review's own findings are.
  The third look's commit takes the trigger out.
- **A miss** files one task by the same door, with `rule: changes ...`, and undoes nothing. The tool settles the harm by two things alone: the
  figure's mark, made before the work began, and how far past its line it stands. Ongoing damage is put first by `make prioritize`'s list and
  wakes the session with one line; any other miss is filed in an ordinary place, said to nobody.
- **The hand fixes** have the same trigger and the same looks. `make hand-fix` (D5) writes it. When a first look comes due with a block
  unjudged, the watchdog starts one headless `spec-fidelity` on every such block due by then, by D6's criterion. The start of a run is what
  batches them.
- **The daily run**: once a UTC day at most, where a look has come due since the last run, the watchdog starts one headless `spec-fidelity` on
  a bundle of every change with such a look. CHOICE: no new agent, since its verdicts and tools fit. It writes at most one missing question a
  change, with a command; the tool runs that command and files only what shows a fault.
- T06 was built before T05 (D9). It wrote the triggers of S1572, S1836, S1839, S1844, S1867 and S1906, of the builder count, and of T02.
  Other changes that landed before it have none. A change that lands before T05 writes its own, as question 4 of the tooling checklist says,
  and nothing refuses one without it until T05 (D5).

<!-- plan-archive: archived 2026-12-26 -->
### D4 The history command (T01; FR-006)

`make rule-history RULE= [FILES=]` prints the heading and `Reopens` line of each entry, newest first, in two parts:

1. **To read first**: each entry that names the rule, and each of any decision that shares a reviewer note or a task with one of those.
2. **Near**: the decision's other entries, and those that name a rule cited in the files named.

A shared note counts the tasks its own text names. Without that the search misses an attempt the spec lists: for
`COORDINATOR_KEPT_AWAKE.woken_only_to_act` the entries that share a note or task are 13 in all with it and 11 without, 524 T13's among the
missed (observed 2026-12-25, method: the script named below). One step is taken and no more: two steps give 23 entries, and starting from
the whole decision gives 102 (observed 2026-12-25, method: a script over every entry of `docs/process/*/history*`). A rule named in no
entry says so.

<!-- plan-archive: T02 to T05 moved to plan-done.md, 2026-12-26 (feature 375 FR-044) -->

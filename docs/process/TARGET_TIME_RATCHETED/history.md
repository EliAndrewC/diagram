## 2026-12-28: only the runner's look is kept, and it reads develop's settings (S2408)

- **Weighed**: a first attempt. `make pace` kept a row, a page and a reader for whoever typed it, by the limits and the steps' list of that caller's tree.
  Of the 8 looks kept from 2026-12-27T22:19Z to 2026-12-28T12:24Z, 4 have no `pace-looked` line of the runner's (measured 2026-12-28,
  `l7r-lane/pace.jsonl` beside `lane.jsonl`). The last was a builder's in a light tree whose list lacked most of develop's `should`s.
- **Taken**: `finished_tasks_looked_at` keeps a look only for `make pace KEEP=1`, the runner's own command, and that one reads both files as `develop` holds
  them. Any other call prints the page of the same hours and keeps nothing, by its own tree's files, so that a limit may be tried before it lands.
- **Rejected**: a refusal of the bare command. A builder may want the figures, and printing them harms nothing.
- **Rejected**: the runner known by its process or by its `pace-looked` line. That line is written after the look has started, and the word is plain to read.
- **Rejected**: the four rows taken out of the log. Their figures are true of their hours, and the looks after them begin where they end.
- **Reopens**: a kept look with no `pace-looked` line near it.

## 2026-12-28: a measurement's scripts are no code (S2418)

- **Weighed**: a further attempt after S2209 and S2329, not enough because of a plain bug: S2209 took the list of code kinds from the first scripts, Python
  in it, against its own words, and looked at no file's place; S2329 mended the size for test lines alone. S2261 measured and changed no code, and was
  held as 57 lines to 16 minutes, at 24.1.
- **Taken**: `finished_tasks_looked_at` leaves out of a task's size the files under a `measurements/` directory, by where a moved file stands now, and
  Python with them, of which none is tracked elsewhere. Over the 612 tasks of the looks so far 69 change size, 39 of them their class, 24 to no size
  (measured 2026-12-28, `git show --numstat` of each one's newest commit).
- **Rejected**: Python named in the words instead. No Python is written here but in such scripts.
- **Rejected**: the kept rows written again. Each says what its look judged by.
- **Reopens**: a look whose reader finds a task sized by files that are no change of code, saved scripts in a directory of another name among them.

## 2026-12-28: a run is counted and timed by its own lines (S2416)

- **Weighed**: a further attempt after S2296, S2341 and S2366, not enough because of a plain bug: S2296 told runs apart by a field that two steps' lines
  lack, and gave a call's whole time to the one command the log names first. S2341 and S2366 mended which lines are steps, not how they are summed. Of
  3,788 s given to `make decide` since 10Z, 2,143 lay between its runs' own first and last lines (measured 2026-12-28, the event logs' last 40 MB each).
- **Taken**: `steps_walked` tells a run whose lines name none by when it began. A command that wrote when it ran is given that time alone, and what is
  left of a call goes to the first command in it that wrote nothing, or is time no step names.
- **Rejected**: the run's number written by `last-run.sh`. The lines already say which run they are of, and a new field would mend no line written so far.
- **Rejected**: what is left of a call told as the builder's own reading. Nothing in the log says so, and a wait hidden there would not be asked of.
- **Reopens**: a walk whose reader finds a step's runs or a call's time summed wrong again.

## 2026-12-28: a build is judged by the dependencies its tree had (S2448)

- **Weighed**: a further attempt after S2120, not enough because of a plain bug: it read the texts below a crate through the branch's manifests at the
  look. S2363 took `l7r_held_git` out from under `l7r_os` while S2370, which changed it, was at work, and S2370 was charged 1,105 s that were due.
- **Taken**: `finished_tasks_looked_at` adds to the manifests each dependency that cargo named as its reason in a task's own build lines. At the look of
  13:52Z `moved-s` goes from 157.3 s a task to 72.3; over 07:51Z to 12:24Z, 87 tasks, from 21.8 to 5.2, three more tasks that had changed that
  crate among them; at 14:23Z from 445.9 to 3.3 (measured 2026-12-28, `make pace` by both builds). It is a recount and no speed-up.
- **Rejected**: the manifests of the commit the tree stood on. No build line names it, and a tree's own uncommitted manifests are in none.
- **Rejected**: a crate made again at another setting still charged where it stands on one the task changed. `moved-s` never did; S2449 holds that cause.
- **Rejected**: the kept rows written again. Each says what its look judged by.
- **Reopens**: a look whose reader finds a crate named under `moved-s` that stood, as it was built, on one the task had changed.

## 2026-12-28: how long promotion stood, and what its snapshots were red in (S2465)

- **Weighed**: a further attempt after 501 T34, S1251 and S2497 (`COORDINATOR_KEPT_AWAKE`), not enough because other: each mends the alarm that speaks
  while `develop` stands, and nothing kept that it had stood, how long, and what the snapshots were red in. S1957's mean wait says nothing while nothing
  arrives. On 2026-12-28 `develop` took no code from 08:46Z to 12:05Z nor from 13:38Z to 16:07Z with changes waiting; the alarm spoke, and the GM asked.
- **Taken**: `finished_tasks_looked_at` also tells, over the day before the look, the stretches over 60 minutes in which a change waited and none
  arrived, the whole snapshots red by what was wrong, and the rules' findings filed in place of a red. `make pace-report SINCE=`
  asks the same from a time to now, by which S2460's looks count no stop from before it landed.
- **Taken**: a move of a part of a red snapshot counts that part alone, where it counted the whole snapshot, and again at the next move. Over 07:51Z to
  10:19Z of 2026-12-28 the changes carried were 24 and not 26 (measured 2026-12-28, `make pace` by both builds).
- **Rejected**: the look's own hours. A stop that lasts from one look into the next would be cut in two, each part under the hour.
- **Rejected**: a limit in `.settings/pace.json`. A day's window would put one stop before the readers of six looks. S2460's three looks judge it.
- **Rejected**: the kinds told by the check's name. `rust-changed` is red for a test, a build and a rule alike.
- **Reopens**: a stop of over an hour that a look left out, or a red it gave the wrong kind.

## 2026-12-28: the look a speed-up landed in is held to neither side (S2475)

- **Weighed**: a further attempt after S1939, not enough because of a plain bug: the first look to see the task closed was counted among those before, though it landed within that
  look's hours. S2220's 51.4 turns "up to its landing" held 85 tasks at 35.9 from a look that ran 3 hours and 20 minutes past it.
- **Taken**: `finished_tasks_looked_at` leaves that look out. Of 21 verdicts taken again by the kept rows, two change, S2002's and S2230's, both to
  fallen; S2220 stays not fallen, 54.3 against 49.9.
- **Rejected**: turns held to tasks of one size. By code lines they fell to 0.87 of before, by files changed to 0.99: the measure of size chosen would
  have settled the verdict.
- **Rejected**: that look counted among those after. S2220 would pass, at 44.3 over seven looks, by tasks partly worked before it landed.
- **Reopens**: a speed-up whose reader finds the figure held against hours in which the change stood.
- **Measurements**: `docs/process/TARGET_TIME_RATCHETED/measurements/2026-12-28/s2475-turns/results.md`.

## 2026-12-28: a task for S2120's miss at look 2, withdrawn unbuilt (standalone S2666)

- **Weighed**: a further attempt at `finished_tasks_looked_at`: S2120's figure was read past its line, for libraries named under `moved-s` that
  stood on a new text below them. S2448 (c3017e0fc8), landed after that page, had mended the cause.
- **Taken**: nothing built. The task is withdrawn, and the rule stands as S2448 left it.
- **Rejected**: a second mend of the same cause. The pages of 15:01Z and 18:23Z show no such case under `moved-s`, as far as their lists tell.
- **Reopens**: a look whose reader finds a library under `moved-s` though a text below it was new to every tree.

## 2026-12-28: time in which a task was held off is no time lost between two builders (S2717)

- **Weighed**: a further attempt after S2209, not enough because of a plain bug: it counted every minute between two builders, those of a task rightly
  put aside with them. The look of 22:23Z told 52.3 a task, 4,449.7 of its 4,653 minutes S1092's, which waited three days for twenty finished tasks.
- **Taken**: `finished_tasks_looked_at` leaves out the minutes in which a hold stood, by the lane's `run-early` moves and the waits that hand-ins
  write, and tells them as `held-off-min`. A hold ends where the queue ends it, with the next brief, a change of the task's text or its reason gone: S1092's 146.3 minutes after the time it
  named still count. That look is 3.6 now, and 48.6 held off; S2465's 99.6 stand (measured 2026-12-28, `make pace SINCE= UNTIL=` by both builds).
- **Taken**: the runner dates a hold when it writes it. It gave its pass's start, so 4 of 89 holds stood before their own builder's brief, which
  this look, and since S1805 the ranking, read as the end of the hold.
- **Rejected**: the split made in the usage log as a task is handed in. The hold's end is known from the lane's and git's logs, which the look reads.
- **Rejected**: a day in which no builder was started told apart too. S2116 and seven others lay some 1,500 minutes so to 2026-12-28; no hold says why.
- **Reopens**: a task named past `between-builders-min` for minutes in which a hold of it stood, or one held off by a hold that had ended.

## 2026-12-29: a wait on a run of one's own, and a script of one's own, are not reading (S2787)

- **Weighed**: a further attempt after S2209 and S2326, not enough because of a plain bug: a wait was known by `sleep` alone, so a `tail --pid` and a
  script run by hand were told as shell reads and file edits. Of 01:00Z to 06:24Z such calls held 199 and 158 min, some side by side (measured
  2026-12-29, the builders' transcripts).
- **Taken**: `finished_tasks_looked_at` tells a `tail --pid` as a wait, given to the step it waited on where the log has one, and a script of a scratch
  place run by a shell or `timeout` under its own name; `waits-min` and `own-scripts-min` stand beside `files-min`.
- **Rejected**: a wait booked by the pid to what it waited on. No line of a log names the pid of an own script.
- **Rejected**: a command that runs a script and waits for it told as the script. A wait stays a wait, as with a `sleep` loop.
- **Reopens**: a look whose reader finds under `files-min` a call that waited on, or ran, a run of its builder's own.

## A trial says how sure it is, and unsure keeps the higher count (2026-12-26, S1861)

- **Weighed**: who says that a trial showed something: whoever reads its two figures, or a command that knows how much such figures vary.
- **Rejected**: the two figures alone. 12 builders were called no better than 8 on two hours, 18.8 hand-ins an hour against 18.5, while
  seven earlier stretches as long ran from 11.8 to 28.9.
- **Rejected**: the range from the blocks of the two sides alone: neighboring hours are alike, so a short side hides how much one
  evening differs from the next. The range is the wider of that and the known scatter.
- **Rejected**: the lower count on CANNOT TELL. The GM, 2026-12-26: "if we do not know for sure and cannot tell then erring on the side of
  more slots is safer".
- **Taken**: `unsure_keeps_higher`, and `make how-sure`. Its figures: `measurements/2026-12-26/s1861-how-sure/results.md`.
- **Reopens**: a trial the command called BETTER or WORSE whose repeat gave the other word, or a month in which every trial reads CANNOT
  TELL: then the known scatter is too wide a yardstick, or the trials too short to be worth running. Looked at on 2027-01-26.

## A value is judged by the kinds of task, and the first four sheets (2026-12-26, 529 T10)

- **Weighed**: what a task's kind is read from. On the GM's words of 2026-12-25, about 1:25 PM ET: "it's not enough to look at tasks per hour"; where documentation starves the
  compilers, "we at least want to know that" (`F529/request.md`).
- **Rejected**: its tag, as 529's plan had it: that says what was planned. Its commit alone, as `make how-sure` read it: a light builder's
  comment in a Rust file counted as compiled, 135 of 204 tasks one night where 48 were.
- **Rejected**: a squeeze called at twice what a figure moves from hour to hour (529 plan D11's GUESS): that is 5.1 compiled tasks an hour of
  10.9. A sheet names the difference that would matter, and `make how-sure` gives the word.
- **Rejected**: a squeeze told only where that word is WORSE. No trial yet run was long enough for it by the minutes (8 to 12 builders, 19 to 43
  minutes: CANNOT TELL), so one worse by what matters is told as a possible squeeze, and the higher value stands.
- **Rejected**: the minutes' scatter read from every stretch: one held task alone in its hours made it 378 minutes for two hours, and stretches of
  8 tasks or more make it 60.
- **Rejected**: a trial of the documentation places to learn what limits them: the kept samples show it is the processor.
- **Taken**: `judged_by_kind`, `make tasks-landed`, and the sheets of `builders`, `compiler-places`, `builders-light` and
  `research-trees`. A light tree's task is documentation; another's is told by its commit's files. Answers RN-241 with `judged_by_kind`.
  Answers RN-252 with `judged_by_kind`. Answers RN-264 with `judged_by_kind`.
- **Measurements**: `measurements/2026-12-26/529-t10-first-sheets/results.md`.
- **Reopens**: a squeeze found by hand that the word passed over, or a trial of the documentation places in which memory stall rises and
  processor stall does not.

## A limit is read from each case's own value, not off ranges (2026-12-26, S1979)

- **Weighed**: how a measurement sets a limit, after the line under which a change owes no plan review was set at 50 from ranges of lines and
  moved to 100 the same day. The GM, 2026-12-26: "if it turns out that the actual threshold is 66 or 75 or something, then this can be a thing
  where it just ends up being an artifact of how we do our bucketing [...] we need to be rigorous in our statistical modeling".
- **Rejected**: finer ranges: the limit still falls on an edge somebody chose, and each range holds fewer cases.
- **Rejected**: the share under the limit alone: many small changes would hide a bad stretch just below it.
- **Rejected**: a what-if beside the count as a reason by itself: 50 to 99 lines had serious faults in 6 of 216 reviews, 3%, and was kept out by
  a 7% that assumed blocked changes had doubled in size, which nobody had measured (S1836's results, under `PLAN_REVIEWED_BEFORE_TICK`).
- **Rejected**: a question of its own in the Measurement list: question 8 already asks whether chance explains a figure, beside S1861's words.
- **Taken**: `limit_read_at_each_value`, in question 8 of the Measurement list. S1978 reads the plan-review limit again by it.
- **Reopens**: a limit set from ranges after this date, found by whoever next moves it: then the words are not enough, and `make how-sure`
  is given a list of cases with their values to read it from.

## A set takes its own figures, before and after (2026-12-26, 529 T11)

- **Weighed**: how a set's figures of before and after come to be taken. Of 58 sets from 2026-12-01 to 2026-12-25 none had both from a tool,
  and one trial was reckoned by hand from four commands.
- **Rejected**: a set held until the trials running on other settings are over. The GM: "sometimes two settings will not affect each other
  enough to invalidate the measurements" (`F529/request.md`); so whoever sets it is shown them and answers.
- **Rejected**: the look started by the session's watchdog, as 529 plan D11 had it: the lane's runner lives without a session.
- **Rejected**: the trial's line on the sheet's page: the page would pass its size limit within months, and a setting with no sheet has none.
  It is weighed again if whoever judges a value is found to have read the sheet and missed `trials.jsonl`.
- **Rejected**: a series of two values by turns judged by the tool. It judges one set; a series is given to `make how-sure` by its periods.
- **Rejected**: `make measure-compare` run at the set: it reads both sides at once, so it runs once, at the look.
- **Taken**: `trial_looked_at`, and `judged_by_kind` applied by the look where it was kept by hand. The 4 hours of a look are a GUESS that
  a day of moves leaves room for: most looks will say CANNOT TELL. Answers RN-197 with `trial_looked_at`. Answers RN-205 with
  `trial_looked_at`.
- **Reopens**: looks that go untaken because the runner stood still for a day; a series by turns reckoned by hand a second time; or, on
  2027-01-26, fewer than 9 in 10 trials with both sets of figures.

## What a documentation tree takes, in processors (2026-12-26, 529 T13)

- **Weighed**: whether the sheet of the documentation places can say what a place takes from compiled work, once samples hold each tree's processor time.
- **Rejected**: a loss of compiled work read off the hours with none, one or two such trees at work: other compiled tasks ran in each.
- **Rejected**: the research half read from processes seen in the pages trees: no session ran in them, and 529 T16 waits for one.
- **Taken**: 0.60 of a processor for each tree at work, on the sheet. No setting moves and no rule changes.
- **Measurements**: `measurements/2026-12-26/529-t13-documentation-takes/results.md`.
- **Reopens**: a trial with eight or more documentation trees at work whose use for each is far from it.

## The action limited, not the workers (2026-12-27, 530 T13)

- **Weighed**: a further attempt after 451 T284, 497 T07, 470 T119, not enough because the rule was too loose: each freed the builder count
  from one load, compiles, documentation work or the host's io. `COMPILER_PLACES_SHARED.one_pool`, which limits one action apart from the
  builders, left as the one case, or the same said of every limit.
- **Taken**: `action_throttled_not_workers`. Answers RN-237 with `action_throttled_not_workers`. The GM's words are in `F502/request.md`,
  "2026-12-22: as much at a time as possible, and only the part that is the problem throttled (RN-237)".
- **Rejected**: the sampler's steps taken out with it: what would be limited in their place is not measured.
- **Reopens**: a shortage that no one action explains.

## The one variable that was refused (2026-12-27, S1776)

- **Weighed**: a further attempt after 461 T130, not enough because it was built for a setting that was still to change: the refusal of
  `HAND_IN_BASE=` kept, or gone with its setting.
- **Taken**: `read_from_the_record` with no variable refused: `hand-in-base` has one value left and no reader in the Rust code, so the
  variable can move nothing.
- **Rejected**: the refusal kept: it would send its reader to `make tiers SET=hand-in-base=`, which takes one value alone.
- **Reopens**: a session that sets a variable for a setting and takes it for done.

## The builders' own rule on raising a count is folded in (2026-12-27, 530 T21)

- **Weighed**: a further attempt after 530 T10, not enough because a question was missing: it wrote the rule for every limit and left the builders' copy,
  `raised_quickly` of `MEASURED_MAX_BUILDERS`, standing beside it.
- **Taken**: `limit_raised_quickly` alone. Its words stand as they were, and `why.md` takes in the copy's reason.
- **Rejected**: the copy kept as the general rule's example: two texts of one rule drift apart.
- **Reopens**: a builder count raised one at a time by someone who read the builders' card alone.

## The list for task handling asks for the step before the workers (2026-12-27, 530 T26)

- **Weighed**: a further attempt after 530 T13, 530 T20, not enough because a question was missing: the rule stood on the card and the general sheet,
  read by whoever sets a value, and question 7 of `task-handling.md`, asked of a limit in planned work, did not say it.
- **Taken**: question 7 points to `action_throttled_not_workers`, and has memory read against the container's limit and not the host's. No rule changes.
- **Rejected**: the rule told again in full there: one text, and a pointer to it.
- **Reopens**: a planned limit on workers whose answer to question 7 names no step that uses up what runs out.

## 2026-12-27: the record is TOML and holds only what differs from a default (503 T70)

- **Weighed**: a further attempt after 503 T103, 503 T104, S1772, S1774, S1776, S2147 and S2158, not enough because each took out finished
  switches and none changed how a set is written: a set to the default written as an entry like any other, or taken out of the file.
- **Taken**: taken out, in `set_without_a_task`: the file then shows what was changed and why, and the commit of the set keeps its reason. The
  comments and the other entries stand as they were. The GM asked for it (`F503/spec.md`, FR-023).
- **Taken**: a tree that holds only the old file is read, and written, in the old form, so no value set there is taken for a default.
- **Taken**: the three old files stay as copies until develop's tools are built from this (S2175): a build that knows only their names, the hand-in's and
  the runner's among them, would otherwise take some settings for unset. On 2026-12-27 it refused this task's own hand-in so.
- **Rejected**: the entry kept for its reason: a page of defaults hides the few that were chosen.
- **Reopens**: a default changed in the code under a setting that had been put back to the old one on purpose.

## The compiler cache's servers hold fewer threads (2026-12-28, S2265)

- **Weighed**: a further attempt after S2151, which measured that these servers fill the process slots and changed nothing: the step down kept as
  before; the server's threads limited; or the servers nobody can reach ended.
- **Taken**: the last two, in `action_throttled_not_workers`. A server starts on four cores, so with 22 threads and not 46, then gets all; a run that starts one ends each
  whose run was stopped by a signal: 7 of 10 were such.
- **Rejected**: `TOKIO_WORKER_THREADS`: the server does not read it.
- **Rejected**: a shorter idle time: a launcher's build may ask its server nothing for minutes.
- **Measurements**: `measurements/2026-12-28/s2265-cache-servers/results.md`.
- **Reopens**: these servers over 200 threads at one sample in ten of a day.

## An answer is kept with what it held under (2026-12-28, S2518)

- **Weighed**: a further attempt after 479 T05, 529 T10, 529 T11 and 530 T13, not enough because nothing enforced the rule: 479 T05 gave each decision a
  trigger, but not each answer; the sheets and the look keep what a trial showed, and nothing says when it stops being true; 530 T13 named an event that no
  tool sees. 470 T118 found on 2026-12-04, at 5 builders or fewer, that the disk's wait slows nobody; it was relied on at 12 until the GM asked on 2026-12-28.
  The choices: a date by which each answer lapses; an answer that lapses as what it rests on moves; or a person who reads the old trials.
- **Taken**: the second, in `result_stands_while_near`: `.settings/results.json` and the looks' own lines, read by `make settled`. The GM: "looking at
  the history and seeing that things have changed", and "I don't want to be constantly doing experiments".
- **Taken**: the figures are read only while something compiles: over a whole day the idle hours hide the load.
- **Taken**: how far a figure may move, from a replay of neighboring days, 2026-12-20 to 28. At 40% of the compile minutes and 5 points of disk wait an answer
  lapsed within a day in 6 of 8; at twice or half and 8 points in 3 of 8, each a day when compiles or the disk truly moved (14.5 to 46.8 minutes a task).
- **Rejected**: a date: it asks for a trial where nothing changed, and none where all did a day later.
- **Rejected**: a refusal of a set that no trial supports: `trial_looked_at` never holds a set, and a guess is often cheaper to try.
- **Reopens**: an answer relied on that `make settled` calls SETTLED and that proves false, or more than one line a day to the session of answers moved.

## What must not get worse stands beside the tasks landed (2026-12-28, S2626)

- **Weighed**: a further attempt after 529 T10, not enough because the rule was too loose: it asked for tasks and minutes, so a value that landed more
  at a higher price each, or with more put out for a red, read BETTER. S2622 found it, reading the open trials by `NO_SINGLE_MEASURE_IS_THE_AIM`.
- **Taken**: the price of a finished task and the reds of a hundred handed in, on each sheet as `must not get worse`, reckoned by `make how-sure` and the
  look. They choose no value; one that rose is written after the word, as a squeeze is.
- **Taken**: a research session's price from its own transcripts: `research-trees` moves the number of just those tasks, and without it more of them at a
  higher price would read plain BETTER still.
- **Taken**: the mean price, which the week pays and which moves less from one stretch to the next than the middle one.
- **Rejected**: every possible rise told. By chance alone the price gives one in 7 of 35 pairs of 4 hours; told beside BETTER alone, none of six past trials
  would have been told of wrongly.
- **Rejected**: the reds an hour: more tasks landed bring more of them. The price against the usual one of each kind: no steadier.
- **Rejected**: a value set back by itself on either: what a trade is worth is a judgment.
- **Measurements**: `measurements/2026-12-28/s2626-price-and-reds/results.md`.
- **Reopens**: a value kept on BETTER that is found to have cost more a task or put more out, with nothing said of it; or three possible rises told that a
  longer run does not bear out.

## A choice in words is a setting too: the agents' models (2026-12-28, S2635, the GM)

- **Weighed**: a further attempt after 499 T83 and 519 T27, not enough because the rule was too loose: it spoke of a number or a switch, so the sweep of
  the code took counts, and the table of the agents' models stayed a constant. The GM found it: "it is not just a setting that we can tweak".
- **Taken**: `set_without_a_task` says a choice, a model's name too.
- **Taken**: the agents stand outside the card's other rules. Claude Code reads an agent's model from its file in the tree a session stands in, so no
  record of the coordinator's tree can hold it, and an agent's move is judged by reading its runs, not by tasks an hour.
- **Taken**: a second command, which 499 T83 rejected as two ways to set one record. This is another record: `make tiers` sets none of its rows, and
  `make agent-model` refuses the builder, whose model and effort `make tiers` sets.
- **Reopens**: another choice found in the code by whoever wanted it moved.

## Settings judged alike share a sheet, and a sheet may be judged by the price (2026-12-28, S2647)

- **Weighed**: after 529 T09 (`placed_when_added`), a page a setting, which would hold the same questions twice for `builder-model` and `builder-effort`
  and leave the agents' rows with none; against a row that names its page.
- **Taken**: `sheet: <page>`. A page that no setting names is refused, which nothing did before.
- **Taken**: a sheet with no tasks landed on it is judged by the price (`judged_by_kind`): the count of builders moves the tasks landed, not a model.
- **Reopens**: a shared sheet on which the settings need different figures to judge.

## Three more models and efforts made settings (2026-12-28, S2655)

- **Weighed**: a further attempt after 499 T83 and S2635, not enough because nothing enforced the rule: the sweeps were read by hand, 499 T83's
  for counts, S2635's for the agents' table, and the constants beside the readers stayed until a `git grep` found them. The check that would refuse one is S2662.
- **Taken**: rows `sonnet-builder-effort`, `lapse-small-model`, `lapse-large-model` and `bug-reader-model`, each defaulting to the constant it
  replaces.
- **Taken**: two literals stay, each with a comment saying why no one would move it: the lapse readings' `--effort medium`, part of what was
  measured with their prompts, and the model of the session in `model_trial/runs.rs` that only dispatches the check on trial.
- **Reopens**: another choice found in the code by whoever wanted it moved.

## A model or an effort written as a constant is refused (2026-12-28, S2662)

- **Weighed**: a further attempt after 499 T83, S2635 and S2655, not enough because nothing enforced the rule: each sweep was read by
  hand and left more. The cause: a constant is the easiest way to write a choice, and nothing said no.
- **Taken**: the scan `constant_tiers.rs`, a step of `make static`, over a `const` or `static` holding such a word, in a table too, and such a word after
  `--model`, `--effort` or `--fallback-model`, with `// no setting: <why>` to let one stand.
- **Rejected**: every such literal in any position: a setting's own values and fallbacks are written so, and each would owe a comment.
- **Reopens**: a choice found written in another form, or by 2027-02-28 no red of it but on lines that name no choice.

## A trial with no hours before it is closed unjudged (2026-12-28, S2673)

- **Weighed**: a first attempt at a look that never ended: a setting set twice in 8 minutes left its second trial 0 hours to compare with, and the known
  scatter was stepped through by 0, until the memory guard killed the look at 4.2 GB.
- **Taken**: a trial with a side under a block of half an hour is closed NOT JUDGED, saying so. Under three blocks a side no word but CANNOT TELL is given.
- **Rejected**: the hours before the earlier set in its place: they ran at another value than the one the trial moves from.
- **Rejected**: CANNOT TELL as its word: `make settled` would keep it as an answer, and nothing was compared.
- **Reopens**: a look over 500 MB, or one still running after an hour.

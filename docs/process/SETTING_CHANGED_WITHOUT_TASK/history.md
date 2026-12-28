## The branches' knobs read from one record (2026-11-28, 461 T130)

- **Weighed**: the hand-in's base given as a variable on a command, or kept in one record that every tree reads.
- **Rejected**: the variable: the hand-in would move to another base while the Stop rule and the handout kept the old one (461 T130's plan section,
  which gives it as plan D19's reason).
- **Taken**: `read_from_the_record`, for the three branches' knobs alone; `HAND_IN_BASE=` on a command is refused, naming the set.
  Answers RN-151 with `read_from_the_record`. Answers RN-164 with `read_from_the_record`. Answers RN-172 with `read_from_the_record`.
  Answers RN-173 with `read_from_the_record`.
- **Reopens**: a reader that must hold a value of its own, which the record cannot give it.

## Every count and toggle, not the branches' alone (2026-12-21, RN-222, 499 T83)

- **Weighed**: a task for each change of a number, as 499 T80 was filed to raise the light builders from 2 to 4, or a setting that the
  coordinating session changes itself.
- **Rejected**: a task for each: a number moved often cost a filed, built and landed task every time (the GM's ruling, RN-222, in
  `specs/499-lane-builder-followups-7/request.md`).
- **Taken**: `set_without_a_task`, as a general rule for the settings of every process decision. The rows still wanted are 499 T83's.
  Answers RN-151 with `set_without_a_task`. Answers RN-161 with `set_without_a_task`. Answers RN-221 with `set_without_a_task`.
  Answers RN-222 with `set_without_a_task`. Answers RN-228 with `set_without_a_task`.
- **Reopens**: the GM's word, or a setting moved by mistake that a review would have stopped.

## The list of settings is a file (2026-12-23, 519 T27, on 519 T23's measurement)

- **Weighed**: the list kept as a constant of the lane's shared crate, moved to a crate fewer others are built on, or read from a file.
- **Rejected**: the constant: a new setting, or a better word about an old one, recompiled 63 crates, and 10 of that file's 12 commits in three
  days did only that (measured 2026-12-23).
- **Rejected**: the move, which saved 3.07M recompiled lines where the file saved 4.38M
  (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-23/519-t23-shared-crate-cuts/results.md`).
- **Taken**: `row_not_a_constant`, with the built-in rows for a tree that has no list or an older one.
  Answers RN-222 with `row_not_a_constant`.
- **Reopens**: a build found to read a setting wrongly because the list and the built-in rows disagree.

## The compiler places set for every build at once (2026-12-23, commit 0c081e57d2, 499 T83)

- **Weighed**: `L7R_BUILD_TOKENS` handed by the lane's runner to each builder it starts, or a recorded setting.
- **Rejected**: the variable as the way to set the count: a new count meant a restart of the runner
  (`docs/process/audits/build-slot/part-8.md`).
- **Taken**: the setting `compiler-places`, and with it the one exception of `read_from_the_record`.
- **Reopens**: builds that share the pool are found counting it differently.

## An ident of its own (2026-12-25, 528 T17)

- **Weighed**: which decision owns the rule, until now stated for the builder count alone: `MEASURED_MAX_BUILDERS`,
  `COORDINATOR_ONLY_ORCHESTRATES`, or an ident of its own.
- **Rejected**: `MEASURED_MAX_BUILDERS`: its `count_recorded` applies this rule to one count, but the decision weighs how many builders
  the machine carries, and moving that count changes nothing here.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says what the coordinating session may not write, and a set is a command it may run;
  neither would be weighed again for a change of the other.
- **Taken**: this ident, the survey's two findings being one rule; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-24-00Z/` - 84 sets committed since 2026-11-28, 54 of them the builder count and 13 the compiler
    places; of the 4 rows added since the list became a file, all 4 have a built-in row too, so each compiled the shared crate.
- **Reopens**: a task filed only to change a number that already has its row.

## A setting's commit filed by the command that made it (2026-12-25, 527 T31)

- **Weighed**: the commit left on the coordinator's tree for its next filing to take, or filed by the set itself.
- **Rejected**: waiting: on 2026-12-24 `research-trees=1`, set to stop a loop, stood on no branch, and a checkout of `staging` three
  minutes later put 9 back without a word, while the session told the GM that starts were paused.
- **Taken**: `set_without_a_task` files the commit onto `staging` at once, and `make tiers` names a setting
  that differs from `staging`'s. The set that leaves `staged` is not filed, since the filing refuses at the base it leaves for; it says so.
- **Reopens**: a setting lost again.

## The counts still in the code made settings (2026-12-25, 499 T83)

- **Weighed**: a second command and file for the counts of what runs at once (`make knob-set`, the build half of 2026-12-21), or more rows of
  the list that `make tiers` already sets.
- **Taken**: rows, thirteen of them: a brief's jobs, the context cap, the wide slots, the two shares of the compiler places, the sampler's
  seven lines and waits, and its margin. `read_from_the_record` names the builds' files and `L7R_MEM_MARGIN_GIB` as its exceptions.
  Answers RN-222 with `read_from_the_record`.
- **Rejected**: the second command: two ways to set one record.
- **Reopens**: a build found reading a count that differs from the record.

## Every setting given a place (2026-12-25, 529 T09)

- **Weighed**: one checklist for every setting's new value, or a sheet of figures for each setting that is tuned; and where the place of each
  is written: its row of the list, or a page listing them all.
- **Rejected**: the one checklist, except as the fallback `docs/settings/sheets/general.md`: it cannot say which commands give the figures of
  one setting (the GM, 2026-12-25, 529's `request.md`).
- **Rejected**: a page of its own for the places: a new setting would be added in one file and forgotten in the other.
- **Rejected**: `MEASURED_MAX_BUILDERS` as the owner: it says what one count is judged on, and this says where every setting's answer stands.
- **Taken**: `placed_when_added`. Of the 52 rows, 14 are `general` and 38 `never moved`. A setting is `general` where it was moved since
  2026-12-01, or where the reason beside its default says it is to be moved. `builders`, `compiler-places`, `builders-light` and
  `research-trees` turn to `sheet` as 529 T10 writes their pages, which the test then asks of them.
- **Taken**: the sheet names the other settings that do affect a trial of it, each with the reason, and not settings that must stand still:
  another setting may move meanwhile, and the trial is judged on whether that matters (the GM, 2026-12-25).
- **Reopens**: a setting marked `never moved` that is moved, or a setting whose sheet nobody reads when it is set.

## Every limit raised quickly, not the builders' count alone (2026-12-25, 530 T10)

- **Weighed**: the rule `raised_quickly` of `MEASURED_MAX_BUILDERS`, which covers one count, left alone, or the same said of every limit on how much runs at
  once.
- **Rejected**: raising by one at a time, or slowly with a measurement at each step, as the GM had said on 2026-12-16 (RN-197) and 2026-12-23
  (RN-241): his words of 2026-12-24 are later. What is given up is a clear reading of each count on the way.
- **Rejected**: the rule copied into the decision of each limit: compiler places, documentation places and research trees would each hold
  the same words.
- **Rejected**: a size for the step: the GM gave none, and what the machine has carried before differs with each limit.
- **Taken**: `limit_raised_quickly`, with a line in the general sheet. Answers RN-254 with `limit_raised_quickly`. The GM's words are in
  `F524/request.md`, "2026-12-24: limits are raised quickly and backed off, a limit never hit being a fault too (RN-254)".
- **Reopens**: a limit raised quickly that cost more finished work than the slow way would have.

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

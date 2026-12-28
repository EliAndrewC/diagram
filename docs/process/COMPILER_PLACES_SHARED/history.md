## No slot waited for, and idle places lent (2026-12-20, 489 T74, 494 T22, 499 T54)

- **Weighed**: the slots kept, retired alone, or retired with the idle places lent. The GM's words are in 494's request.md, "2026-12-19: why
  build slots at all, and the compiler limit alone (494 T22)".
- **Rejected**: the slots retired alone: in a replay of nine hours that gained nothing.
- **Taken**: `slots_hold_nothing_back` with the lending: the long builds' time from asked to done fell 58 to 76% in the replay
  (`docs/process/audits/build-slot/part-5.md`), and the builders' waits stood at 134.8 minutes an hour live, against 185.9 before the short
  builds' lane (499 T54).
- **Reopens**: a kill by the memory guard with the slots past the count in use.

## Every real cargo, and a place taken back (2026-12-19 and 2026-12-20, 497 T12, 497 T54, 499 T52)

- **Weighed**: launchers that hold a place with nothing under them left until they end, or ended; and a launcher's or a measurement's own
  cargo left outside the count, or brought in.
- **Rejected**: leaving the holders: three of them held 3 of the 4 places in use for about an hour (497 T12).
- **Rejected**: a cargo outside: 249 of 20,000 samples held more than eight compilers, 23 at the most (497 T54,
  `docs/process/audits/build-slot/part-5.md`), and a measurement's own ran 1 to 3 beside the pool's 6 to 8 (499 T52).
- **Taken**: `abandoned_place_taken_back` and `every_cargo_joins`.
- **Reopens**: a sample over nine compilers whose cargo no one can name.

## A builder's gate build first, on trial (2026-12-21, 499 T57)

- **Weighed**: that build in line as any other, or before the tests', lints' and other builds of a builder.
- **Rejected**: in line: 200 of 208 such builds ran beside others, each a wait of its builder.
- **Taken**: `gate_build_first`, on trial.
- **Reopens**: over a day, the gate builds' cargo seconds not under the 213 a build of 2026-12-20 (44,208 s over 208 builds), or the tests',
  lints' and pre-warms' builds losing more than the gate's gain; a GUESS, which 499 T72 measures.

## The gate build's trial read, and kept (2026-12-25, 499 T72)

- **Weighed**: `gate_build_first` kept, or backed out by the word `off`.
- **Rejected**: backed out: neither half of the trial's falsifier fired. The gate builds ran 171 s of cargo each, under the 213, and waited
  a mean 14 s for a place against 131 in the same hours the day before. The builds they passed waited at most 178 s more in all, and
  those beside them ran 0.98 times as long as beside another tool's build (0.81 to 1.20)
  (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/499-t72-gate-first-day/results.md`).
- **Taken**: `gate_build_first`, no longer on trial. It covers the whole `l7r-gate` alone: the area programs built from 2026-12-21 to
  2026-12-24 went in line, and a builder's tree has built one since.
- **Reopens**: over a day, the waits left to the builds passed adding up to more than the gate builds' own waits fall short of the other
  long builds'. From 2026-12-24T02:43Z on they were near even, 4,796 s against about 5,200.

## The CPU (2026-12-21 to 2026-12-24, 501 T37, 501 T40)

- **Weighed**: builders' runs level with promotion's, or lowered to a niceness of 10; and, once measured, 10 kept or backed out. It landed
  at 10: the 5 in 501 T40's line is a slip, as its results file says.
- **Rejected**: backed out: at like load promotion's builds ran 35% faster and the builders' 4% slower, both ranges wide (501 T40,
  `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-24/501-t40-builder-nice/results.md`).
- **Taken**: `builders_yield_cpu`.
- **Reopens**: promotion's builds no faster against the builders' at like load over a day, or the builders' build seconds rising by more
  than promotion's fall.

## The CPU, at 15 (2026-12-26, S1329)

- **Weighed**: 10 kept, or 15 on trial, for `builders_yield_cpu`; and the niceness of a session's autogroup kept beside the process's, or
  taken out.
- **Rejected**: 10: it gives promotion 3 times a builder's share of a core, where 9 was intended.
- **Rejected**: the autogroup's niceness: in the container it changes nothing, two processes on one core sharing it evenly with it and
  without.
- **Taken**: `builders_yield_cpu` at 15, by the process's niceness alone, which gives 9.3 times
  (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-26/standalone-s1329-niceness-share/results.md`).
- **Reopens**: the builders' build seconds rising by more than promotion's fall, at like load over a day: then back to 10. S1954 measures it.

## The critical two kept back, then one lent as a first place (2026-12-23 and 2026-12-24, 511 T14, 511 T60)

- **Weighed**: the two lent as the short builds' are, one kept back, at most two borrowed by a build, or both kept back. Then, by hand on
  2026-12-24 with the GM's agreement (`docs/process/audits/build-slot/part-8.md`, no task), one lent once idle.
- **Rejected**: at most two borrowed by a build: two builds then borrow all four.
- **Rejected**: place 0 alone kept back: a critical build could still stand on it alone, as check-3636 did for 20 minutes.
- **Taken**: `critical_first` with both kept, which neither half of its falsifier spoke against after a day (511 T60); then
  `idle_critical_place_lent`, a build having waited with a place free in 289 of 476 looks. Answers RN-061 with `critical_first`.
- **Reopens**: a critical build that waits for its first place while an ordinary one stands on place 1.

## Arrival order, one wait a run, no place held idle (2026-12-23 and 2026-12-24, 511 T81, 519 T13)

- **Weighed**: a freed place to whoever looks first, or to the longest waiter; a place taken for each build of a run, or kept between
  them (by hand, `docs/process/audits/build-slot/part-7.md`, no task); a place held through the wait for a target directory, or given back.
- **Rejected**: whoever looks first: 24 waits passed 30 minutes in two days, a median of 13 later-come builds served before each (511 T81).
- **Rejected**: a place for each build: 46 of the 62.5 minutes of one request were waiting.
- **Rejected**: a place held through that wait: one was, for 1301 s with no CPU used, while a check waited over 1685 s (519 T13).
- **Taken**: `longest_waiter_first`, `one_wait_a_run` and `no_place_held_idle`. Answers RN-062 with `one_wait_a_run`.
  Answers RN-208 with `longest_waiter_first`.
- **Reopens**: a wait over 30 minutes that a later-come build of the same kind passed.

## The count a setting (2026-12-23, 501 T18)

- **Weighed**: the count in the code alone, read from the settings' record by every build, or written beside the places' locks. By hand on
  the GM's expedited route (`docs/process/audits/build-slot/part-8.md`, no task).
- **Rejected**: the record read by every build: a kept tool knows no repository, and a suite would read the live count.
- **Taken**: the file beside the locks, which `make tiers` writes: `one_pool`.
- **Reopens**: the triggers of the pool's own entry, above.

## Twelve places tried, then ten, and eight kept (2026-12-21 to 2026-12-24, 501 T18)

- **Weighed**: eight, or more. The GM agreed to twelve on 2026-12-21 (499's `request.md`, "2026-12-21: raise the build slots, then the
  builders"), and on 2026-12-23 to going up a little at a time from eight.
- **Rejected**: twelve: with eight builders compiles took about twice as long, at a load of 44 on 22 cores
  (`docs/process/audits/build-slot/part-8.md`). 501 T18 also found less memory room in the hours with more places
  (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-23/501-t18-third-slot/results.md`). No record says when the count went back.
- **Rejected**: ten: set that evening, and put back within four hours, when the memory guard killed promotion's runner (commit 65de7902f4).
- **Taken**: eight, `one_pool`. It was lowered for some hours at a time, after further kills or while the disk stalled, to six, five and four,
  and once to two, where the build of a hand-in's own fix waited for a place, critical or not (commits f88e1d975e, 1691311f02). It was
  raised again on the GM's word (`docs/settings/switches.json`, 2026-12-24). Answers RN-061 with `one_pool`. Answers RN-206 with `one_pool`.
  Answers RN-237 with `one_pool`.
- **Reopens**: a memory limit over 10 GiB that stays.

## A run's builds joined (2026-12-20 and 2026-12-23, 497 T67, 497 T76, 497 T98)

- **Weighed**: a cargo call for each crate, or one a family, for the crates built on a changed one (497 T67, 497 T76), for a fix-up's lint
  fix (497 T98), then for whatever a run owes (by hand on the GM's expedited route, `docs/process/audits/build-slot/part-7.md`, no task).
- **Rejected**: a call for each crate, kept a day earlier by 494 T92, whose line asked for the joined call and whose replay of 12 hours
  found that it saved nothing (its plan section, and `docs/process/audits/build-slot/part-4.md`). That was before the slots were retired.
  Over a day 40,843 of the 66,456 s that compiling the dependents took was waiting, and six crates' lint fix took 935 s in turn against 552
  joined.
- **Rejected**: every build joined, the short ones too: four short crates took 170 s joined, 134 of them waiting, and 11 in turn.
- **Rejected**: the two families in one call: the guard's tests turn on features of crates the two share, and cargo would compile those a
  second way.
- **Taken**: `builds_joined_by_family`. The dependents' tests took 19.7 s a crate over the day after, against 72.5 the day before.
- **Reopens**: in more than 10 of the last 50 landed tasks (20%, a GUESS), the builds told alone waiting over 69 s on the mean, half up on
  the 46 s measured, each wait put to the task that held its tree; or the next five fix-ups of five or more crates taking as long a crate in
  the lint fix as the one 497 T98 measured.

## The coordinator's build ahead (2026-12-10, 477 T358)

- **Weighed**: the coordinator's tool build in line as any other, or given the next slot.
- **Rejected**: in line: a slot was waited for 131 s while a message of the GM's stood unread.
- **Taken**: `coordinator_waits_ahead`.
- **Reopens**: the coordinator's calls seen waiting for a place, which this rule does not reach.

## An ident of its own (2026-12-25, 528 T06)

- **Weighed**: which decision owns the pool, a question RN-208 had left open: a standing one, this one, or three (pool, order, CPU).
- **Rejected**: `MEMORY_BOUGHT_WITH_TIME`: it trades a run's time for memory and names no order between builds.
- **Rejected**: `COMPILER_RUNS_SUPERVISED`: it holds for a run once started.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it says how many builders there are, and reads this pool's waits to say so.
- **Rejected**: `BUILDER_SCHEDULING_POLICY`: it says which task is next, and owns the one build that is first for its task's sake.
- **Rejected**: `TOOL_BUILD_SHARED_BY_CONTENT`: it says when a tool is compiled, not what a compile under way takes of the machine; a refresh that
  ends for a waiting runner is `TOOL_BUILD_SHARED_BY_CONTENT.refresh_gives_way`.
- **Rejected**: three idents: the order and the CPU both rest on `awaited_is_critical`, and the count is weighed again whenever a place is
  kept for someone.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-14-12Z/` - over one day promotion's checks waited 95 minutes in all, 558 s at the longest, and
    builders' trees 3,404, eight waits over 30 minutes; 34 of 4,698 samples held more than nine compilers, 28 at the most.
- **Reopens**: a rule on which compile goes first found in the code that this card does not hold.

## The joined builds placed here (2026-12-25, 528 T34)

- **Weighed**: which decision owns `builds_joined_by_family`: this one, `CHECKS_RERUN_ONLY_WHAT_CHANGED`, or
  `ONE_RUN_IN_A_TARGET_DIRECTORY`, in whose group the survey had put it.
- **Rejected**: `CHECKS_RERUN_ONLY_WHAT_CHANGED`: it says which crates are asked again, not how those asked are built.
- **Rejected**: `ONE_RUN_IN_A_TARGET_DIRECTORY`: it keeps two runs apart, and this joins one run's own builds.
- **Taken**: this ident, by the second question of the checklist: what is joined is weighed against the short builds' lane and the wait for
  a place, so a change to either weighs it again. No behavior changed.
- **Reopens**: a joined build found in the code that the rule does not cover.

## 2026-12-25: the shares and the wide slots are settings (499 T83)

- **Weighed**: the critical builds' places, the short builds' and the wide slots as constants beside a count that is a setting, or as settings
  laid the same way.
- **Taken**: `critical-places`, `short-places` and `build-wide`, in `critical_first`, `short_builds_apart` and `limit_lowers_places`, each
  still 2, each in a file beside the tokens as `compiler-places` is. Answers RN-062 with `limit_lowers_places`.
  Answers RN-208 with `short_builds_apart`.
- **Rejected**: each build reading the record itself: a tool kept from another tree knows its tokens' directory and no repository.
- **Reopens**: a share is set that leaves the long builds no place of their own but the last.

## 2026-12-25: a critical build leaves the next one a place (S1716)

- **Weighed**: a batch that stood 258 s behind develop's tool refresh, which had started on place 0 and grown by all the rest. Of a day's 90 waits
  of promotion's checks, 74 fell beside a refresh, 72.6 of 83.0 minutes.
- **Rejected**: a third critical place: it takes one more from the ordinary builds all day, for a third critical build seldom there.
- **Rejected**: the refresh made an ordinary build: promotion and validation wait on it.
- **Rejected**: the lending of place 1 ended: the GM agreed to it, and it was the refresh that held the rest. Both things said to reopen it were
  met, though: a batch waited beside a borrower, for at most 45.2 of the day's minutes, and the day's waits rose from 58.7 minutes to 83.0.
- **Rejected**: the place past the count alone, the refresh growing as before: it is left empty when memory is short.
- **Taken**: `critical_first`, no build growing by the two places; and `idle_critical_place_lent`, a lent place 1 back before other builds'
  wants once a critical build stands on place 0; and `extra_short_place`, a critical build's first too, for the batch that finds both held.
  Answers RN-208 with `extra_short_place`.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/standalone-s1716-critical-places/results.md`. The cost, a refresh on seven places and not
  eight, is reckoned at 7 minutes a day at most.
- **Reopens**: a day in which promotion's checks still wait 40 minutes or more for a place (GUESS, half of this day's), looked at on
  2026-12-27; or refreshes taking a seventh longer.

## 2026-12-25: a critical run's lints keep their place (S1781)

- **Weighed**: validation's lint ended after the coverage beside it in 49 of 74 landing runs of 2026-12-18 to 12-22, and there up to 35% of
  its seconds, 5,547 of 16,016, went to 368 waits for a place that it had just given back.
- **Rejected**: one strict clippy call a crate family, as the lint fix makes, which the task line suggested: with one place held for both it
  took 143 and 164 s where a crate at a time took 115 and 130, and with most crates red 293 against 172 (one run each, on an
  earlier form of the tried build).
- **Rejected**: an ordinary run's lints on one place too: they stand in the short builds' lane, two wide, and would keep others out of it.
- **Taken**: `one_wait_a_run`, over a critical run's lints too. At the most it gives back 18 minutes a day of validation.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/standalone-s1781-joined-strict-lint/results.md`.
- **Reopens**: over validation's first 20 runs once it is back on (a GUESS), the lint still ending after the coverage by a mean 5 minutes or
  more (a GUESS; it was 5.4), or promotion's checks waiting longer for a place while a lint holds one.

## 2026-12-26: a waiter reads the count of places again (S1862)

- **Weighed**: a waiting build kept the count it began with and stood in line only with builds of the same count. On 2026-12-24 one begun at 4
  places waited 2,170 s while the count stood at 8, 5 and 8, and 16 later builds were served first. The count was set 16 times that week.
- **Rejected**: the count left out of the line's name, all else as it was: a tree's kept tools name it still, so old and new tools would stand
  in two lines until the last kept tool is replaced.
- **Rejected**: running builds reading it again too: they wait for no first place, and give back what they hold as they end.
- **Taken**: `longest_waiter_first`, a waiter's settings read at each look, its ticket moved to the new count's line
  with its first start kept.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-26/standalone-s1276-arrival-order-after/results.md`.
- **Reopens**: a waiter passed by a build begun after it under another count, both on tools that hold this.

## 2026-12-26: a started build's wait for a further place is logged (529 T10)

- **Weighed**: the slot-wait minutes as they stand, which are the wait for a first place alone, against the time a running build had no
  further place to take. A sheet that judges the count of places is to say how long builders are held up on the compiler.
- **Rejected**: what a build truly waited: cargo does not say when it wants a place, and only an offer it leaves unread shows that it does not.
- **Taken**: `further_wait_logged`, one line a build in the file of the holds.
- **Reopens**: the figure read as a wait and a count moved on it, or the line's writing seen to slow a build.

## 2026-12-26: a free slot's last signer is no holder (S1680)

- **Weighed**: a call past the ceiling waits while a holder is a live compile, told by the words in the slot's file. A slot let go keeps its
  last signer's words, so one that compiled elsewhere kept a call from running without a slot while a build waited ahead.
- **Rejected**: the words wiped as a slot is let go: a holder that is killed wipes nothing.
- **Taken**: `slots_hold_nothing_back`, as it stands: the words are read of a held slot alone, by the checks and the shell's tool builds both.
- **Reopens**: a call that waits past the ceiling with every slot it looks at free.

## 2026-12-27: the lending of place 1 judged again, and kept (S1721)

- **Weighed**: `idle_critical_place_lent` kept or ended, since both things said to reopen it were met before S1716; and whether a wait of
  promotion's checks should name who holds places 0 and 1 (S130).
- **Rejected**: the lending ended: promotion's checks waited 0 minutes for a place on 12-26 and on 12-27, against 83.0 in the day before
  S1716, with place 1 lent 44 times in the last 14 hours of 12-27.
- **Rejected**: the holders named on the wait's line: there is no wait left to explain.
- **Taken**: `idle_critical_place_lent`, as it stands.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-27/standalone-s1721-critical-places-after/results.md`.
- **Reopens**: a day in which promotion's checks wait 40 minutes or more for a place (GUESS, as S1716's). S130's naming is then wanted first.

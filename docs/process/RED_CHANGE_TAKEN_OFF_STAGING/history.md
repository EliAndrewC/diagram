## A revert, and what it leaves (2026-11-28, 461 D21, 461 T136)

- **Weighed**: a revert commit on `staging`; `develop` put together from picked hand-ins, the red one left out; or `staging` holding only
  what is about to be checked, the rest waiting.
- **Rejected**: picked hand-ins: each is committed twice, a later one meets its conflict at promotion and not at its hand-in, and
  `staging` needs the revert all the same.
- **Rejected**: `staging` holding only the work about to be checked: a conflict between two waiting hand-ins is then met by the tool, late,
  and not by the builder.
- **Weighed**: the whole commit reverted, or its code alone.
- **Rejected**: the whole commit: replayed at the third later change, its revert stopped in 50 of 127, against 22 with the record put back.
- **Taken**: `ejected_by_revert`, `record_stays`, `later_work_carried_back` and `stopped_revert_repaired`.
- **Reopens**: a ruling that a red commit must never be in the history of `develop`; or a way to take one hand-in's lines out of a shared
  record file without a stop.

## Only the change's own files (2026-11-29, 464 T77)

- **Weighed**: a revert that may touch any file, or one held to the files its change touched.
- **Rejected**: any file: one ejection from a stale batch reverted 90 files of unrelated work onto `staging`, put back by hand.
- **Taken**: the second case of `fixed_on_top_instead`, at first as a refusal.
- **Reopens**: an ejection that takes out work its change did not touch.

## A change already out (2026-12-13, 477 T467)

- **Weighed**: an ejection that finds its change's code out of the branch read as an error, or as settled.
- **Rejected**: an error: it stopped the runner three times in a row on batch lane-444, whose change promotion had reverted minutes before.
- **Taken**: settled, with nothing reverted, filed or logged, in `ejected_by_revert`.
- **Reopens**: a change read as out whose code still stands on the branch.

## A fix on top where the revert reaches too far (2026-12-16, 477 T587)

- **Weighed**: the revert refused and promotion left stopped, or the red fixed on top of `staging`.
- **Rejected**: promotion left stopped: after a sweep of every comment's form the revert of one change would have touched 2,917 files, and
  a second change stuck promotion the same way.
- **Taken**: one integrate repair on top, in `fixed_on_top_instead`, and the comment-form merge in `stopped_revert_repaired`.
- **Reopens**: more than 5 of the last 20 ejections fixed on top because the revert reached past the change's files (a GUESS).

## What `develop` holds is never reverted on `staging` (2026-12-16, 477 T644)

- **Weighed**: the revert made and a repair waited for, or no revert and the red fixed on top.
- **Rejected**: the revert made: it froze promotion twice on 2026-12-16. Of 136 ejections reverted on `staging` from 2026-12-01 to
  2026-12-16, the 61 made by validation were all of changes `develop` held (F477.T644's plan section).
- **Taken**: the first case of `fixed_on_top_instead`, an ejection from `develop` itself excepted.
- **Reopens**: a snapshot held red for a lane's revert of what `develop` holds.

## What rests on a held change's paths (2026-12-20, 497 T92's repair r674; 2026-12-21, 499 T59)

- **Weighed**: a commit read as built on the held change only where its pick stops, or also where it touches what that change made.
- **Rejected**: the stop alone: with a crate's split held out, a later commit's one new file was laid in a directory with no
  `Cargo.toml`, and cargo refused every call (commit d261d1567f, batch lane-628).
- **Weighed**: the batch's fix-up picked whole, or taken without its changes on those paths.
- **Rejected**: picked whole: a fix-up whose pick goes through can still lay a file into a directory only the held change made, as a test on
  the old code showed (F499.T59's plan section); lane-628's had touched 13 crates of the split.
- **Taken**: `built_on_leaves_too`.
- **Reopens**: a batch refused by cargo for a directory only a held change made.

## An ident of its own (2026-12-25, 528 T38)

- **Weighed**: which decision owns how a red change is taken out, which cited none: `EJECTED_COMMITS_ONE_REPAIR`, `TASK_TICK_BRANCH`,
  `HISTORY_NEVER_REWRITTEN`, `DEPENDENT_WAITS_FOR_REPAIR`, or an ident of its own.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it says how many repairs and builders ejected changes get, and stands however they were
  taken out.
- **Rejected**: `TASK_TICK_BRANCH`: it owns the tick an ejection takes back, and nothing of the code.
- **Rejected**: `HISTORY_NEVER_REWRITTEN`: it binds what a session does with git; the revert was chosen for the search and the promotion,
  and a tool could keep that rule and still eject another way.
- **Rejected**: `DEPENDENT_WAITS_FOR_REPAIR`: it is about a hand-in waiting on `staging` after an ejection, not about what the ejection
  takes.
- **Taken**: this ident, the held change's followers among its rules, since both say what leaves with a red change; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-10-59Z/` - from 2026-12-17 to 2026-12-24: 46 reverts, 1 with later hand-ins; 9 reds fixed on top
    because `develop` held the change and 7 because the revert reached too far; 3 reverts not made; no snapshot held red for a lane's revert
    of what `develop` holds, against 46 lines of it to 2026-12-16.
- **Reopens**: a rule of how a red change is taken out found in the code that this card does not hold.

## The record put back in one pass (2026-12-26, S1964)

- **Weighed**: two git calls for each record file, or one listing, one write of the index and one writing of the files for them all.
- **Rejected**: two calls a file: each writes the whole index, 0.83 s a file, and the revert of a change of 4,244 files was unfinished after
  12 minutes when it met a lock (check-4180).
- **Rejected**: `git restore` with a list of paths: it refuses a file left unmerged that the tip lacks.
- **Weighed**: a taken `index.lock` ending the ejection, or waited for.
- **Rejected**: ending it: the promotion runner stopped with it, and the lock was another git command's, gone a moment later.
- **Taken**: `record_stays` unchanged, its files put back in one pass; the wait is `docs/process/audits/ref-lock-wait.md`'s.
- **Measurements**: that change's revert replayed in a scratch clone (2026-12-26): the old way 50.1 s for 60 files at a load of
  32; the new 1.0 and 1.3 s for all of them at a load of 50, unoptimized. The reverts themselves took 28.0 s. Not timed in the optimized
  program: the decisions' lists written after it.
- **Reopens**: an ejection that takes more than a minute (a GUESS), or one stopped by a lock.

## A red fixed on top says so on its line (2026-12-26, S1252)

- **Weighed**: a first attempt: the `eject` line's `why` turned to `revert` for every red fixed on top, or a mark of its own beside the `why`.
- **Rejected**: the `why` turned: the tripwire counts a task's pins by it, so a held change would lose its pin and the next ask of the round
  arbiter would come under a trigger already ruled on.
- **Taken**: the mark `on_top`, in `fixed_on_top_instead`; the tier's words and the status line read it. Until then a held change with an
  empty revert read "ejected from staging by the revert ,", and one that `develop` holds read `rechecking` with nothing rechecked, as
  check-3874 did on 2026-12-24.
- **Reopens**: a red left on `staging` that the status line or the tier's words call ejected.

## A held change whose revert cannot be made waits for its ruling (2026-12-26, S1245)

- **Weighed**: a first attempt: the integrate repair filed all the same with the arbiter asked beside it, or the hold kept as for a change
  fixed on top.
- **Rejected**: both at once: the repair's builder starts before the ruling, and the ruling files a second repair of the same change.
- **Weighed**: the hold alone, or later snapshots told of it too.
- **Rejected**: the hold alone: later snapshots wait by the integrate repair, so with none filed they would run past the change and charge
  its red to one behind it.
- **Taken**: `stopped_revert_repaired` with the hold in it. The `eject` line has the mark `on_top` and the red's
  units, and the tier waits on that line until the ruling's repair is in. The status line says `red left on staging` for either hold.
- **Measurements**: the fault shown by a test on the old code (2026-12-26): it filed `r1` for a held change.
- **Reopens**: a held change left on `staging` with a repair filed before its ruling, or another change ejected for its red.

## An ejection that does not verify says the way on (2026-12-28, S1982)

- **Weighed**: a first attempt: a revert that did not verify named what failed and no step. To file a repair for it, as a stop on a conflict does,
  or to say that the next step makes it again and what to do where that fails too.
- **Taken**: `unverified_moves_nothing`, which also puts on the card what the code did already.
- **Rejected**: a repair filed: its builder's tree would be given the same rules, which stop on nothing there, so it would hold no conflict
  to resolve.
- **Reopens**: the same end twice running on one tip. None stands in the lane's log to 2026-12-28.

## Two changes of one decision come apart (2026-12-28, S2327)

- **Weighed**: a further attempt after 477 T587 and 461 T136, not enough because a plain fault stood: a list a tool writes was read as
  work. Such files settled by a rule, or the reds left to be fixed on top.
- **Rejected**: fixed on top: `develop` stood from 07:04Z to 07:32Z on 2026-12-28 behind check-4441's red change, whose revert took S2289
  and S2307 with it, one of them for a `refs.json` alone.
- **Taken**: `come_apart_no_stop`, with the comment-form merge moved into it from `stopped_revert_repaired`. The page of make targets and
  `ident.json` are in it for the same cause: the page alone stopped check-4182 and check-4263, and each process change writes a look.
- **Taken**: the same rules for the lane's four other reverts, a bisection's two, a candidate's and a fix taken off `develop`. Each made
  its own `git revert` and stopped at any conflict.
- **Rejected**: the list of a decision the revert takes away passed over too: the later hand-in's citations would then name nothing.
- **Measurements**: ten kept reverts made again in a scratch clone, each on the tip it was refused on (2026-12-28). Of the seven that a
  `refs.json` had stacked another change for, five are now made with nothing stacked (check-2262, 2824, 3916, 4227, 4441). Check-4107
  and check-4208 stop on a Rust source alone. Of the other three, check-4182 and check-4263 are made, and check-2897, a decision put
  in the new form, still stops. Whether the reverted trees pass the gate was not run.
- **Reopens**: a revert refused with a `refs.json` or the page of make targets named as its stop, or a later hand-in's entry lost by one.

## A revert laid on the tip that moved under it (2026-12-28, S2342)

- **Weighed**: a further attempt after S1964, not enough because a plain bug: it made the revert faster and did not look at the swap after it.
  On 2026-12-27 the revert of S2093's change lost three swaps in 33 seconds to hand-ins, and the promotion runner stopped with it.
- **Weighed**: more tries, the hand-ins held while a revert is made, or the finished revert laid on the new tip.
- **Rejected**: more tries: each makes the whole revert again while `staging` moves as fast, so it only stops later.
- **Rejected**: the hand-ins held: they stood in such a line for a day and waited 3,467 minutes in it (`docs/process/audits/hand-in-tries.md`).
- **Taken**: the third, in `ejected_by_revert`, and for a change carried back too. Where the move touched the commit's own files, a feature it
  changes or the ejected task's tick, it is made again as before.
- **Measurements**: of the 9 moves from 02:20:33Z to 02:22:40Z one touched a file of that revert, two generated lists; the merge of the trees
  took 0.04 s at a load of 97 (2026-12-28). Of the 43 reverts since 2026-12-21, each set against the next commit on `staging`, 35 can be laid as
  they are, and each gave the tree `staging` then had.
- **Reopens**: an ejection stopped by lost swaps, or a revert that takes out a file neither its change nor one reverted with it had touched.

## The ruling's repair of a change left standing starts on top of it (2026-12-28, S2053)

- **Weighed**: a first attempt at a trouble S1245 named and left: the ruling's repair kept a plain fix with a note in its brief that the
  change still stands, or filed as an integrate repair as the other reds fixed on top are.
- **Rejected**: the note alone: the handout would still apply the change onto a `staging` that holds it. That applies nothing, or stops in
  conflict where later work moved its lines.
- **Taken**: `fixed_on_top_instead`, for the ruling's repair too. It keeps its `why`, `arbiter`, so its builder reads the ruling and
  `make repair-moot` asks of it what it asks of any ruling's.
- **Measurements**: the fault shown by tests on the old code (2026-12-28): the entry was a plain fix. It had not happened live: no `eject`
  line of the lane's log had both the mark `on_top` and an arbiter's trigger.
- **Reopens**: a ruling's repair handed out with its change applied onto a `staging` that holds it.

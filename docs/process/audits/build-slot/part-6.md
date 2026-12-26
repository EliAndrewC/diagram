# build-slot - part 6 of 6

Part 6 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The dependents' tests in one run, their builds joined (497 T67)

Adopted 2026-12-20, on `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t67-joined-dependents/results.md`; it replaces 494 T92's decline ([part-4.md](part-4.md))
for `test --dependents` alone. `make builder-checks` ran each crate built on a changed one by a run of its own: 1,325 s over r659's 26,
a quarter of it the tool reading the tree again before each crate and 8% waiting for a token a crate. Now one run takes them all: the
tree is read once, the test binaries still owed build in one cargo call a family, and the tests run side by side, each crate's filters and
its kept pass its own (`rustc/kept/joined.rs`). T92's reason, the queue for a wide place, went with the places (494 T22's entry, [part-5.md](part-5.md)); the
compile itself is about as long joined, 347 s against 372 over four pairs.

Price: a joined build asks the common tokens, not the short lane's, and tests of up to a quarter of the cores' number of crates run at
once. Falsifier: the step's minutes, waits counted, not lower over a day, over the checks with five or more dependents.

Read 2026-12-21 (497 T75): lower, so it stays. Over the day after it reached develop, 54 such steps took 19.7 s a crate against 72.5 over
78 the day before, waits 2.0 s a crate against 30.8; T76's join and T96's ninth token share the fall
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-21/497-t75-dependents-tests-after/results.md`).

## The dependents' compiles joined too (497 T76)

Adopted 2026-12-20, on `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t76-dependents-check/results.md`. `check --dependents`, the step before
the tests, made one `cargo check` a crate, each with its own wait: over a day 228 steps took 66,456 s, 40,843 of them waiting. One call a
family now compiles what is owed, then each crate's own check runs and compiles nothing, so a crate is still judged and named alone. Four
pairs under one hold took 112.5 s joined, those own checks counted, against 134.9.

Price: a joined call asks the common tokens, not the short lane's, and a step of nine crates or so compiles no faster. Falsifier: the
step's minutes, waits counted, not lower over a day, over the checks with five or more dependents (`steps.py` of that record).

Read 2026-12-24 (497 T79): lower, so the falsifier did not fire. Over the day after it reached develop, 136 steps of five or more crates
took 123 s a step against 346 for the 178 the day before, 5.5 s a crate against 21.3; T96's ninth token shares the fall
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-24/497-t79-dependents-check-after/results.md`).

Taken out 2026-12-23 with the step itself (516 T19, [builder-steps-taken-out.md](../builder-steps-taken-out.md)).

## A lane build gives up no token yet (497 T94)

Measured 2026-12-20, nothing built; left for more data. The GM asked whether quick builds still queue behind slow ones
(`F497/request.md`, "2026-12-20, the morning: stop and start of each runner, tool builds, crates, quick builds (the GM)"). They
still do. Of the quick builds in the short lane from 05:25Z to 11:40Z, 62 of 812 waited past 30 s, and the tokens they could have
started on were held most often by what running builds had grown by (the most in 43 waits), then by a long build's first token (19).
The task's own guess, a lane build whose one crate compiles long, was the main holder in none (`holders.py 2026-12-20T05:25:00Z
2026-12-20T11:40:00Z`, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t94-quick-waits/results.md`).

So the mend is 497 T96's ninth token, which no build grows by. Weighed and not built: a lane build that compiles long trades its first token for
the next one freed. Without the ninth it answers a holder that was never the main one. With it, a replay that flatters both leaves 11 late
waits where the ninth is held to the build's end and 2 where it is given up after 30 s, so it is filed to follow (499 T02).

Reopened by: T96's live figures, where quick waits past 30 s stay and a long lane build held the ninth.

## One build of a tool for every tree that needs it (497 T90)

Adopted 2026-12-20 (the GM, the same day and heading as the section above). A
finished tool is kept under the hash of what it was built from, and a launcher in any tree copies it in place of a build, or waits for the
tree that is compiling it (`scripts/hooks/lib/tool-store.sh`, whose header holds the key and what is never kept). It covers all seven
programs and the shared copies; until now only `l7r-gate` and `l7r-rust` were shared, and by commit. Measured: of 147 builds of a night
in trees standing at a commit, 115 made content already built, and 18 of the shared copies' 65
(`docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-20/497-t90-tool-store/results.md`).

Price: about 1.3 GB of disk, a fifth of a second to hash the sources before a build, and a panic's message naming the tree that built.
Falsifier: a `built` line in `~/.cache/l7r-tools/store/asks.log` whose key an earlier line of the day has, or a tool that behaves
otherwise than its own tree's build.

## A fix-up on the critical slot, its lint fix joined (497 T98)

Adopted 2026-12-20, on `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t98-joined-lint/results.md`. Lane-626 held 43 changes while r662's builder
fixed the lint of 14 crates one after another, 46 minutes for reds in 5, its builds waiting 945 s for slots in the hour.

- The critical slot: a batch's fix-up now counts beside the repairs of part 2's "A repair promotion waits for" (`promotion.rs`'s `asks`),
  from its batch's `fixup` line until the batch takes it or ends, with validation switched on.
- The lint: the crates the repair's gate found red go first, then the others, and in each group a family's fixes, format and strict lint
  are one cargo call a pass under one hold of a slot (`rustc/lint/joined.rs`). Each crate's own strict lint still judges it, and where the
  joined one passed it compiles nothing and takes no slot. One pair over six crates took 552 s joined against 935.

Price: the landing gate, still running when a fix-up is asked early, shares the one critical slot with it; and where a joined fix breaks
one crate's build the family is put back and fixed crate by crate, the call's time lost. Falsifier: the lane's own slot wait rising while
a fix-up builds, or the next five fix-ups of five or more crates taking as long a crate in `lint --fix`, waits counted, as r662's.

## An outside crate any build of the family compiled, measured after (497 T51)

Kept, 2026-12-20, on `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t51-wide-after/results.md` (the telling of part 1's 497 T46 entry, over
06:00Z to 21:55Z with it in the pool trees): 98 one-crate builds and checks told wide, 51 minutes waited, 6.2 and 3.2 min an hour against
108.6 and 66.4 before. 38 of them, 37 minutes, were told wide on a path dependency's moved sources that cargo found built (499 T45). 1 of
3,166 builds told short compiled more than one crate: 0.03%, against the 5% that reopens it. Falsifier: part 1's, read the same way.

## The kept tool build after a day (497 T17)

Kept, 2026-12-21: part 2's 489 T65 and T66, counted again over the day after both reached develop (2026-12-19T22:29Z to
12-20T22:29Z), in `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-20/497-t17-kept-tool-build-day/results.md`.

- Row D (a paperwork command, only a crate it builds on edited): 11 builds, 1,942 s, 625 s waiting. T62's window, read the same way,
  gives 32.8 builds, 3,222 s and 969 s a day.
- Row E (`l7r-rust`): 21 builds, 2,475 s, 1,678 s waiting, against 69.5, 3,513 s and 3,079 s a day.
- The kept builds served 144 make calls in 23 tasks, at least 45 builds and 5,193 s.
- None of the day's 7 promotion reds came from a tree that ran a kept build, so they cost 0 minutes. 451 T41's rule does not stand
  again.
- 26 of the builds left found no kept build of their HEAD's develop commit. An older kept build holding the same own crates is the
  lever, filed.
- Falsifier: T66's, read the same way.

## An older develop build of the same own code (499 T78)

Adopted 2026-12-20 within ruling `ask:t65-t66-kept-tool-build`'s bound (the own crate judged by its own code), on 497 T17's figures
above: where no kept build holds a builder's HEAD over its own and built-on paths, `tools_beside` runs the newest kept build of a
commit HEAD descends from whose own paths equal HEAD's, and the launcher's line says it is an older commit's. The 16 builds whose HEAD
never had a kept build and the 10 that began before it was made (3,684 s building, 1,919 s waiting in the day) are what it serves.
Never a newer develop's build, whose moves HEAD lacks. Price: the built-on crates are that older commit's, so develop's own moves of
them since, like the builder's edits, are first met by the crates' tests or on staging. Falsifier: a promotion red traced to a tree
that ran an older kept build, or rows D and E no fewer in the next like reading.

## The tool store after its first day (499 T01)

Kept, 2026-12-21, on `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-21/499-t01-tool-repeats/results.md`. The whole of `~/.cache/l7r-tools/store/asks.log`
was read, 2026-12-20T12:16Z to 12-21T16:14Z. 24 of its 756 tool builds repeated a key an earlier line had: 3.2%, against T90's 78% for
the standing trees. The night of 22:00Z to 08:00Z had 4 of 330, at 33 builds an hour (42.1 cargo runs an hour, against T90's 54.0).
T90's falsifier read literally fires 23 times, but none of those builds is a launcher missing a kept build:

- 17 builds (2,428 s) repeated a key `tool_store_prune` had removed under its keep of 12. A keep of 48 would have avoided 13 of them;
  501 T19 took the lever: `part-7.md`, "The tool store keeps by last use".
- 7 builds (727 s) repeated a key whose earlier build had failed. Nothing was kept to serve them.

The store stands. Falsifier: a `built` line whose key's earlier `built` line was neither pruned nor failed, read the same way.

## Staging's tools built as its tip moves (501 T73)

Taken out 2026-12-23: [part-8.md](part-8.md), "Staging's tools are built when a tree runs one".

Adopted 2026-12-22, on `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-22/501-t73-staging-tip-tools/results.md`. The move of `staging` itself now starts
the shared build of its guard, `l7r-gate` and `l7r-rust` (`land_base`'s `tools_look.rs`), and a tip that arrives during such a build is
taken when it ends. Until now the next gate call started it: `l7r-gate` was kept a median of 1.9 minutes after the move, 8.5 at the 90th
percentile, and 15 of 193 never. Trees at such a tip built their own 23 times, 103 minutes in 1.7 days. The area programs are not
built ahead: the kept `l7r-gate` answers their commands.

Price: about 21 more minutes of shared builds in 1.7 days, in a common build slot, never the critical one. Falsifier: `reach.py` there, run
over two days after this lands, still finding more than 30 minutes of tree builds whose tip's shared build was never kept or kept later.

## A promotion's test builds joined (502 T51)

Adopted 2026-12-22, on `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-22/502-t51-tier-joined/results.md`. The two joins above served
`--dependents` alone, so the correctness tier's `rust-changed` still built its crates one cargo call each and went back in line for a
place at every one. Its 89 runs of the day waited 4,143 s, 3,346 of them at a build past its family's first. A `test` run on the
critical path now joins its test builds a family (`joins` in `rustc/kept/joined.rs`): the tier's, and a repair's or a fix-up's that
promotion waits for. Each crate's own ask after it still names a crate that does not compile and keeps its own pass.

Joining was taken over holding the place between calls: the join holds it for the length of a family's compile, and nothing holds a
place while a crate's sources are only being read. A builder's plain `rust-test` over several crates was left as it was, for the short
lane its crates told alone take, until 2026-12-23 ([part-7.md](part-7.md), "A request's builds in one wait").

Price: a red compile costs the joined call's time before each crate is asked alone. Falsifier: `waits.py` of that record over a day with
this in the tier's tree, still finding more than 600 s of waiting past a family's first build, or a crate's own build after a green
joined one compiling again.

## A promotion behind an older tip's tools (502 T67)

Taken out 2026-12-23: [part-8.md](part-8.md), "Staging's tools are built when a tree runs one".

Adopted 2026-12-23. Staging's shared tool build starts detached and unmarked, and held staging's lock while it stood in line for a common
token; a promotion's wait, which is marked, could only ask for that lock. On 2026-12-22 the build of 4b99e5a2ac stood 1,140 s in line from
22:26:21Z (`l7r-tools/build.log`), and check-3591 more than 10 minutes behind it. Now a waiting tree writes the tip it waits for beside the
lock (`staging/wait`, or `wait-critical` for a marked run), and the build in line reads it at each look: it takes a marked run's mark, and it
leaves the line for the tip a marked run waits for, or for staging's newer tip where nothing waits for its own. Where an older tip is
compiling already, a marked run builds its own tree's at once. A look a waiter runs itself ends at that waiter's tip.

Chosen over a marked waiter always building its own: the build in line is of the same code, so on the mark it serves every tree there. A tip
that an unmarked tree still waits for keeps its place, or that tree would build it alone (495 T36).

Price: a marked run beside an older tip's compile adds one compile to the machine, and a tip left in line is never kept where staging moved on.
Falsifier: `build.log` over two days after this lands, still showing a staging build in line past 60 s while a check's attempt log says it
waits for the shared build of staging's tools.

## The critical path's two places are not lent (511 T14)

Adopted 2026-12-23, on `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-23/511-t14-lent-places/results.md`. It answers part 5's "What it does not do: take
a token back". At 03:54Z that day promotion's check-3636 compiled on one place for 20 minutes, asking for more, beside a build that had
borrowed three. Cargo gives a borrowed place back only when it has no crate ready, so the pool cannot take one back. Now `token-0` and
`token-1` are no ordinary build's to borrow, at any time (`KEPT` in `rustc/slot/policy.rs`, `_build_slot_grown` in `build-slot.sh`), the
remedy part 5 names for the case. The lane's two are lent as before.
Since 2026-12-24 `token-1` may be a waiting build's first where both stand idle (part 8).

Weighed in a replay of two days:

- At most two borrowed a build does nothing steady, since two builds then borrow all four.
- `token-0` alone kept back costs ordinary builds less and brings the first waits as low, but a critical build can still stand on it
  alone while ordinary builds hold every other. The plan review refused it for that.

Price: two compilers fewer for ordinary builds, idle while no critical build runs. The replay has those builds 23 to 55% longer from asked to
done on a busy day, 5 to 22% on another. Back-outs, for every build started after: `echo one > ~/.cache/l7r-build-slots/policy`, or `all`.
Falsifier: over a day with this in the trees' tools, promotion's waits by `waits.py` (502 T51's record) not under 4,143 s, against 10,284
in the day before; or builders' waits for a place, minutes an hour, more than a quarter up on that day's: then the word `one`.

Measured over 2026-12-23T13:00Z to 12-24T13:00Z (511 T60, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-24/511-t60-lent-places-after/results.md`): neither fired,
so both places stay kept back. `waits.py` gives 568 s, but it misses the waits of joined builds; with every wait counted promotion waited
4,320 s, against 11,156 s on the busy day and 4,488 s on the quiet one. Ordinary builds waited 91 minutes an hour, against 143 and 61. The builder
count and the number of compiler places moved in that day too, so the falls are not all this rule's. Count promotion's waits by that record's
`outside.py` from now on.

## The lane takes develop's refresh over (502 T38)

Adopted 2026-12-22. Promotion's runner stood 981.9 s in one wait for the shared tools' lock (its `rebuild` and `rebuilt` lines,
2026-12-22T18:31:38Z and 18:48:00Z). A refresh that a builder's gate call had started at 18:27:13Z held it: that one built db82356bb5 to
its end at 18:41:39Z, though develop had left it at 18:29:27Z, then develop's new tip to 18:47:50Z (`build.log`, develop's reflog). Now a
refresh of develop ends at its next crate, its finished crates kept, in two cases: a runner's query waits and the refresh would hold it up,
or develop has left its commit for other tool sources. A wait of a lane step on any lock file past two minutes is a `lock-wait` line on the
lane's log and in `make lane`, with the holder. The rules and their why: `scripts/hooks/lib/tool-refresh.sh`'s header,
`lane_batch/src/lock_wait.rs`.

That watch's three values stand in `lock_wait.rs`: the two minutes are the task line's (`SAID_S`); a look every 5 s (`LOOK_S`) and a wait unseen
for up to 15 s still counted as the same one (`UNSEEN_S`) are guesses, unmeasured. A look reads each process's `stat`, so a runner's own CPU time
growing by more than 1% of the clock (GUESS) would say 5 s is too often.

Price: the crates under way at a cut are waited for, and a refresh cut by a newer tip leaves its own commit without a kept build, so a tree
standing there with no tool edited builds its own. Measure: the seconds from a `promoted` line to the tier's next `snapshot` line, over a
day before and after. Falsifier: a `rebuilt` line of over 300 s whose `build.log` shows a refresh of another commit than the one wanted holding the lock for most of it.

Measured a day after (502 T52, 2026-12-25; `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-25/502-t52-tool-wait/results.md`): the wait
from promoted to snapshot went from a median of 34.5 s to 44.5 s, so it got no shorter. No wait behind a commit `develop` had left was found. The falsifier
then said "another refresh", and two waits (652 s and 403 s, 2026-12-24) met those words: each stood behind the build of the very commit wanted,
which this rule lets go on. So the rule stands and the words were narrowed. Those waits ended when promotion stopped waiting for builds
([part-8.md](part-8.md)).

The watch counted the runner's builders too (S110, 2026-12-26). They are started by promotion's runner and stand under it, so of the 108
`lock-wait` lines of 2026-12-23T23:29Z to 12-26T06:36Z, 103 named a pool tree's `guard.lock`. S110 read the 26 such lines of 2026-12-25T04:02Z
to 11:14Z against the builders' transcripts: each fell inside a call of the builder in that tree, most of them `make guard-messages`, and none
was a step of the runner. A look now stops at each agent it meets, so promotion's own waits alone are said: the other 5 lines. Turned down:
taking the wait off the runner's path, since it was never on it. Would reopen it: a `lock-wait` line naming a pool tree's `guard.lock`.

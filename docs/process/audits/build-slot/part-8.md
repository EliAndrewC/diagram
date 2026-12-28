# build-slot - part 8 of 8

Part 8 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The compiler places are a recorded setting

Adopted 2026-12-23, by hand on the GM's expedited route: they want to go up from eight a little at a time and see how it goes. Until now the count was
`L7R_BUILD_TOKENS`, which the lane's runner hands to every builder it starts, so a new count meant restarting it. One command now sets it for
every build that starts afterwards, with no restart, and the same command with the old number takes it back:

    make tiers SET=compiler-places=10 REASON="<why>"

The set writes the record, `docs/settings/switches.json`, and then the count to `~/.cache/l7r-build-slots/compiler-places`, beside the tokens. Both
readers, `slot/pool.rs` and `build-slot.sh`, read that file as a build joins the pool. `L7R_BUILD_TOKENS` in a run's own environment stands
over it, eight stands where there is none, and a memory limit under 10 GiB lowers it as it lowers the default.

- **Who may start where.** Places 0 and 1 stay the critical path's and 2 and 3 the short builds', so every place added is an ordinary one:

  | places | critical | short | ordinary |
  |---|---|---|---|
  | 8 | 2 | 2 | 4 |
  | 9 | 2 | 2 | 5 |
  | 10 | 2 | 2 | 6 |
  | 12 | 2 | 2 | 8 |

  `token-quick`, a short build's extra first place, stands beside these at any count.
- **While the count changes.** A waiting build reads the count again at each look, half a second apart, and keeps its place in line (S1862); one that has its
  first place grows by the count it started under. All builds lock the same files, so no place is ever held
  twice. After a cut, the builds on the places taken away finish there and no new one starts on them. Until S1862 a waiter kept the count it began
  with, in a line of its own, and later builds went first.
- **Not the record read by every build**, as 499 T83's unlanded branch had it (`e68999535c`, by `jq`). A kept tool knows its tokens' directory and no repository, and a test suite would read the live count.
  Price: the count stands in two places. `make tiers` says so where they differ, as after the cache is cleared, with the line that mends it.

What bounds it is the processor and not memory alone: 12 places with 8 builders on 2026-12-21 ran at load 44 on 22 cores, and compiles took about
twice as long. Memory's own line (`mem_limit.rs`) holds 13 at 10 GiB, so a count past that does nothing there.

The default stays eight and is a GUESS, as is any count tried. Judge one after a day by `make task-time`'s compile and waiting minutes together.
Falsifier: the two together no lower than at the count before, or memguard killing a compiler (GUESS); then set the old count back. A tree
reads the setting once it holds this commit and its tools are built from it; until then its builds count eight.

## A builder's tree runs kept tools

Adopted 2026-12-23, by hand on the GM's expedited route. Their words: `F503/rulings-2026-12-23.md`, "A
builder's tree runs kept tools (2026-12-23)". A builder rebuilds a tool only where it changes the tool's
own code, and never in the fast-running, slow-to-build form; a bug in a shared library is met at
promotion.

Earlier that day `l7r-rust` alone stopped being built there (ten builds, 39 minutes, in three hours). In the 92 minutes after, builders' trees
built the other tools nine times, 48 minutes.

- **What runs.** `l7r-gate`, `l7r-rust` and `l7r-guard` in a builder's tree run the kept build whose commit HEAD holds and that is nearest to it,
  whatever the tree edited, waiting for none being made (`tools_kept_any`, `scripts/hooks/lib/tool-source.sh`). One line says it lacks the edits.
- **What still builds.** A command, subcommand or flag that the tool's own code (`tools_own`) names and the kept build's does not; a hook suite
  over an edit of the code it runs; and what a builder asks for by hand: `bench`, a print-fresh call, and `L7R_GATE_OWN_BUILD=1` or
  `L7R_GUARD_OWN_BUILD=1`, which the line names (158 s for `l7r-gate` after an edit of its own crate, load 36 to 41, 2026-12-24 01:49Z). A word
  added only in a shared crate builds nothing. The whole `make hooks-test` builds too, and a builder's brief forbids it.
- **A suite's fixture.** A copy of the scripts with no `rust/`, handed its real tree's target, runs the newest guard at hand and builds none:
  `test-pair-hooks.sh`'s began a tool-profile build, and the failure it stamped sent the builder's own calls through unguarded.
- **No green owed.** A suite run on a kept build of other code stamps nothing, and `make builder-done` asks for no suite's green: it reads
  `make builder-checks`' alone (`rust/gate/crates/land_hand_in/src/hand_in/confirmed.rs`). Promotion runs the suite.
- **How.** The `dev` profile, copied to `<target>/cheap/` or `l7r-guard.cheap`. No store keeps it and no other tree runs it.
- **No tool at a handout.** The pre-warm builds no `l7r-gate`, and a cold tree no guard: one took 17 minutes in b14.
- **As before.** The coordinator's, check, land and review trees, the runners, and the engines, whose run is the work; a suite alone runs a
  kept engine over an edit of a crate it is only built on.

Price: a red from a kept tool may be a rule the tree has already changed, and a changed rule is first run at promotion; the crates' own tests try it
before. Falsifier: builders' `tool-build` minutes in `make tool-builds` not near nothing after a day, or promotions red on a tool's own edit
more often than they were.

## Staging's tools are built when a tree runs one

Adopted 2026-12-23, by hand on the GM's expedited route: the shared builds of `staging`'s tools, made ahead of any ask, are taken out, since they
cost more compiling than they saved. That ends 495 T36 (one shared build of `staging`'s tip, waited for by the trees there), 501 T73 (started
as the tip moves), 502 T67 (a promotion's wait for it) and the third part of 516 T54 (one cut when its tip is left).

Compile minutes of those builds against the minutes they saved `develop`'s own builds, the lower and the upper reading:

| window (UTC) | compiled | saved |
|---|---|---|
| 2026-12-22 | 136 | 76 to 369 |
| 2026-12-23 | 527 | 137 to 309 |
| 2026-12-23 19:58 to 2026-12-24 03:23 | 219 | 82 to 131 |

The last window overlaps the day above it. Of the 89 tips compiled on 12-23, 29 were never used. Promotions gained little: over 82 check runs from
2026-12-23T18:00Z to 12-24T03:26Z the median gained 0 and the mean at most 32 s, since at most 17 of them leaned on such a build.

- **What runs now.** `develop`'s refresh is the one shared build. A tree at `staging` that is no builder's and matches no kept build compiles the
  one program it runs, and the store (497 T90) hands it to other trees and to `develop`'s refresh. A builder's tree runs the nearest kept build.
- **The coordinator's tree.** A brief or a filing runs the newest kept build its HEAD holds, as before; no build is started for it (497 T30).
- **Not taken**: a shared build of `staging`'s made on demand. The store already hands one tree's build to the next.

Price: `develop`'s refresh after a promotion takes a median of about 3.5 minutes with no build made ahead, and it compiles `l7r-gate` and
`l7r-guard` itself, since the check tree makes `l7r-rust` alone. No promotion waits for it: the check runner's own wait for it is a median of 0.2 s.
What would reopen it: that refresh shown to hold work up.

## A tool is compared by the files it is compiled from (526 T12)

Adopted 2026-12-24. 516 T51 let a move of comments alone pass without a build of develop's tools, but still compared test files and the
test-only crate `held_git`. Now each build keeps cargo's own list of the files its three programs were compiled from, and a change of any
other file is no change of a tool. Manifests, the lockfile and cargo's configuration always count.

Measured by replaying develop's builds in the tools' `build.log`, 2026-12-23T06:30Z to 2026-12-24T18:30Z, against the list of 2026-12-24.
120 builds followed a move of the tool sources. 14 changed comments alone, all before 516 T51 landed. 9 more changed only files no tool is
compiled from, 7 of them in the 25 hours after it; six of the 7 have a build time in the event log, 766 s together. One more changed
only the test module that closes a compiled file, which is left out of the compare too.

Still built, since a kept build could otherwise answer for another program: a move of a `mod` line, of a test-only dependency, or of a test
item with code after it, whose lines could stand inside a string literal of the program.

Not taken: leaving files out by name (`tests.rs`, `testkit.rs`). A name does not say what cargo compiles, and the list does.

Falsifier: a program built from a commit that took over a kept build, differing from it in more than line numbers and paths.

It was shown the same day: promotion's runner stood 21.8 minutes in the 24 hours to 2026-12-24T18:23Z on that refresh, 20.6 of them with a hand-in
waiting; the median stayed near 5 s, three waits making most of it. The builds ahead stay out. On the GM's word
(`F503/rulings-2026-12-24.md`, "Promotion does not wait on the tool builds (2026-12-24)") the runner waits for none: it starts the
refresh in its own place at the compiler, tests the next snapshot on the kept build that stands, asks again before each step, and
takes the new build between two batches. Validation's runner still waits. Price: a snapshot formed while the refresh runs is
promoted by the tools of the `develop` before. What would reopen it: a wrong promotion laid to that.

## One idle place is lent as a first (2026-12-24, by hand)

Adopted 2026-12-24; the GM agreed to it that day at 1:45 PM ET. In 476 looks over 40 minutes from 18:03Z a mean of 6.2 of the 8 places were
in use while 9.3 builds waited, and in 289 looks a build waited while a place stood free. A long build starts on places 4 to 7 alone, and
waited 7 to 10 minutes for one; of the builds started from 17:00Z to 19:30Z none started on `token-1` and 29 on `token-0`.

Now the first long build in line starts on `token-1` once it has seen it idle for 10 s (a GUESS), while `token-0` stands free too. So one is
lent at a time and a critical build that comes finds a place at once. None is lent while a critical build waits or is short of a place, at a
count set by hand or lowered, or with the memory in use past the ninth token's line. The rule stands in `slot/pool.rs` (`borrowed`) and in
`build-slot.sh` (`_build_slot_borrowed`). No build grows by the two, as 511 T14 has it (part 6).

It comes back once the borrower could grow by a common place, else at that build's end. Cargo hands back no place for the one job it always
runs, so a build on the lent place alone cannot be cut short at a crate; giving a returned common place up for it would free one and take
one, no gain to the critical build.

Price: a critical build that comes meanwhile grows by one place fewer until then. Back-out, for every build that waits after it:
`echo off > ~/.cache/l7r-build-slots/lend-idle`; a number there is the seconds. Falsifier: over a day with it in the trees' tools,
promotion's `slot-wait` minutes above the day before's, or a critical build left on one place for many minutes again, as check-3636 was.

Judged again 2026-12-27 (S1721) and kept: both reopeners had been met by 12-25, and since S1716 promotion's checks wait for no place
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-27/standalone-s1721-critical-places-after/results.md`).

## One copy for every tree

Adopted 2026-12-24, by hand on the GM's expedited route. The check tree runs a kept build since the same day ([part-7.md](part-7.md)). Every other tree that is no builder's runs `develop`'s kept tools
and compiles none, whatever code it stands at: the coordinator's (46 builds, 246 minutes, in 36 hours), the lane's, reviews', page sessions' and
the main checkout. That takes the place of "What runs now" and "The coordinator's tree" above. With no kept build a call waits for the
refresh, and with none after it is refused. The refresh runs `develop`'s kept scripts, whichever tree's call starts it.

Price: until `develop` takes a move, its older reader runs over newer records; one line says so where git can tell. Falsifier: a record misread
that way and acted on, or `make tool-builds` still naming builds in those trees.

## A build waits for its target directory before a token

Adopted 2026-12-24 (519 T13). Cargo locks its build directory for the length of a build, so a second cargo of that directory only waits.
On 2026-12-23 at 17:18 ET a tree's second tool build had held a compiler token for 1301 s so, with no CPU used, while another tree's check
had waited over 1685 s for one (read from `/proc` and `ps`). The tool builds never looked at that lock, and the checks' builds looked
once, before their slot, minutes before they got a token.

Now a build keeps a token only with its directory's turn: the file `.l7r-turn` beside cargo's `.cargo-lock`, held until the build ends. Where
either file is held it gives the token back and waits with none, and with no ticket and no waiter's mark. The turn covers the while
between a build's start and cargo's own lock. A tool build comes back to its old place in the line, a check's build stands in it anew.
The rule stands in `build-slot.sh` (`_build_slot_busy`, `_build_slot_turn`) and in `target_lock.rs`; a launcher names its directory in
`BUILD_SLOT_TARGET`.

Price: two or three more lock looks at each poll. Falsifier: a cargo that has compiled nothing for minutes, waiting on a `.cargo-lock`, with a
token held by its launcher; or a build that waits on a turn nobody compiles under.

## The critical slot, measured after a week (494 T06, 2026-12-25)

The slot kept for promotion (477 T676) stays. It ended the waits of the tier's checks for a slot, and the memory in use is only 0.06 GiB higher
with it held at the same compilers and trees. The tier still waits 13.2% of its runs' time (675 of 5,119 minutes, 12-20 to 12-24; 12.9% before the
slot), now for a compiler place. No log says who held the two critical places, so no lever was taken. Since S1716 the
checks wait for none (0 minutes on 12-26 and 12-27, S1721), so S130, which was to name the holders, is not wanted. The figures: `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/494-t06-critical-slot/results.md`.

## The gate's split into a program an area, measured after

Measured 2026-12-25 by 499 T76 (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-25/499-t76-gate-split-after/results.md`), the builders' builds of the two
days after 499 T38 reached develop, replayed as builds of one whole `l7r-gate` at the same day's speed. The split saved 46,800 s of 88,800
(53%) and 88,200 s of 184,300 (48%), where 499 T31 had estimated 46% of the builds it could trace. Builders have built no area program
since their trees run kept tools (f61079d451); the trees worked by hand do, and save 31%. The extra lane steps cost a hand-in about 0.3 s,
and nothing since hand-ins run the shared build. The split stays. Falsifier: the area programs' builds together taking longer than the whole
gate's would, by the record's `whole.py`.

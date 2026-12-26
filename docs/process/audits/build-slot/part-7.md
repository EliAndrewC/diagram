# build-slot - part 7 of 7

Part 7 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## A builder's plan commands look at the kept builds once, at staging too (516 T26)

Adopted 2026-12-23. `make decide` and `make plan-delta` read and lint text, yet a builder's call took a median of about half a minute (the task
line's 632 calls, 620 min in 24 h). Two costs were found, both in the launcher, before the gate reads a line of the plan. Measured 2026-12-23,
11:17 to 11:40, in the pool tree b7, no tool edited there, the host's load 36 to 79:

- **The compare with the kept builds.** The launcher asked each kept build by a `git diff` of its own, and looked through them all up to four
  times a call. A shell trace of one `make decide`: 196 diffs over 49 builds, 20.3 s. Now one git process reads every build's object ids
  (`tools_may` in `scripts/hooks/lib/tool-source.sh`), and `git diff` is asked only of a build those ids do not rule out. One look, old and new
  in turn: 4.6, 4.6 and 2.5 s against 0.6, 0.6 and 0.3 s with a gate file edited; 2.8 and 4.2 s against 0.2 and 2.3 s with none.
- **A build of the tree's own gate, and its wait for a compiler token.** Builders' trees are handed out at staging's tip, and the kept-build rule
  asked for a HEAD that develop holds (part 3, T65 and T66), so there it never served. The first `make decide` in b7 was stopped after 10
  minutes, still waiting for a token. The rule now takes a HEAD that develop or staging holds. That extends the
  wording of ruling `ask:t65-t66-kept-tool-build`, which names the develop commit a tree stands on, and keeps its bound: the own crate is judged
  by its own code.

After both, 14 `make decide` calls in b7 took 1.6 to 6.8 s, median 3.7, and 5 of `make plan-delta` 2.0 to 2.6 s. Three earlier `make decide` calls took 13 to
31 s with under 2 s of CPU; no wait in the tool was found for them, and processes stood waiting for the disk a third of that time
(`/proc/pressure/io`), so the disk is the likely cause, not a shown one.

The 24 h before held 5 finished builds under the two commands (`tool-build` lines of `l7r-events/`), 2,546 s. Three of them, 1,302 s, were in trees that
had edited the plan or checks crate: those still build their own, since a verdict comes from the code it judges (451 T41).

Not taken: a kept build for a tree that edited those crates, for that reason; and any kept build whatever HEAD holds, since a commit neither
branch holds is a builder's own.

Price: a kept build of staging's may be one a promotion later refuses, so a fault in the crates beneath the command can answer a builder's
`make decide` before the promotion finds it. It is the code of the tree the builder stands in either way. The launcher's line still says
"develop's kept build", which `make tool-builds` reads, and names the commit.

Measure: the median wall of the two commands in the builders' transcripts over a later day. Falsifier: a median over 10 s, or a
`kept_why` of `HEAD off develop and staging` on more than a few builds a day (both thresholds GUESSes).

## What a promotion does before its first test (516 T51)

Measured 2026-12-23, `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-23/516-t51-promotion-tools/results.md`; no rule changed yet. Over two days, 188
promotions took 1,661 minutes from start to first test: 172 waiting for tools or building them, 1,297 on the changed crates' test programs,
token waits counted in both. All of it was blocking.

Decided: a promotion runs develop's kept `l7r-rust` unless its snapshot changes that program's own crates (`rustc`, `rustc_base`), and then
builds it at once, waiting for no shared build. That is a builder's rule already (489 T66), and 23 of the 40 promotions that waited or built,
90 minutes, had changed neither crate. Filed as 516 T54, with a staging build nobody waits for giving its tokens up. The larger part, the
test programs, is 516 T55: tests start once the first group of programs is built.

Adopted 2026-12-23 (T54, by hand on the GM's word), the first two parts: `tools_beside` serves the check tree for `l7r-rust` alone, and its own
build there waits for no shared one. Its own crates are read as a builder's are, `core` and `tree` among them, so a snapshot of those builds
too: fewer than the 23 runs may be served. `rustc_base` joined that list only now; since 501 T98 (2026-12-22) a tree that edited it alone could
run a kept build without the edit.

Widened 2026-12-24 on the GM's word ("we should just use Develop's copy"): the check tree builds no tool where a kept build stands, whatever
its snapshot changed. Before: 60 builds, 156 minutes in 36 hours. A changed tool first judges the batch after its own.

The third part, adopted 2026-12-23 too: a staging build ends at its next crate, its tokens freed, once staging has left its tip for other tool
sources, unless a tree waits for that tip, a builder's tree stands there, or the build before it was cut the same way. Measured on the same two days
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-23/516-t54-staging-cuts/results.md`): 12 of 70 staging builds would be cut, freeing at most 43 minutes; 3 more
are spared for the tree standing there. Price: no kept build for a cut tip, so a tree that comes to it later builds its own. Falsifier: over two days
of `build.log`, a tree building its own `l7r-gate` at a tip whose line says `gave way`, more often than one cut in four (GUESS).
Taken out later that day with those builds: [part-8.md](part-8.md), "Staging's tools are built when a tree runs one".

Measured again 2026-12-25 (494 T34, `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-25/494-t34-tier-tool-builds/results.md`): 79 promotions since that change
built no tool, though 67 of their snapshots changed a crate of `l7r-gate`; the 192 before it stood 96 minutes for such builds. Declined with it: a
cheaper profile for promotion's own build, and a build only where the tool's crates changed. Neither has a build left to act on. Reopens: a
`tool-build` phase in the check tree.

Falsifier, once T54 is in the trees' tools: `first_test.py` over two days, still showing a wait for the shared build, or an own build where
`tool_changes.py` finds neither crate changed.

## A third wide slot: none to add, and the tokens stay at eight (501 T18)

Decided 2026-12-23, on `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-23/501-t18-third-slot/results.md`; nothing built. The task asked for a third slot under
`L7R_BUILD_SLOTS=2`. That count has bounded nothing since 494 T22: sixteen places are open, and a build waits for one of eight compiler tokens.

The question became the tokens. In the hours of 2026-12-20 to 12-23 with 10 or more rustc and 7.5 or more trees held, builders waited 5.5 minutes a
tree-hour against 11.3, but 6.9% of the memory samples were within 0.7 GiB of the containers' cap, where memguard kills, against 4.6%. With fewer
trees there was room and little to gain: 5.3 minutes against 6.7. Nine hours a row, so this is a sign and no proof.

Price: the waits stay, 18.1 minutes a tree-hour on 2026-12-23. What reopens it: a containers' cap over 10 GiB that stays, a cap on what one tree may
take (501 T24; the 99th percentile of the trees' peaks is 3.52 GiB), or fewer than 7.5 trees held with waits over 11 minutes a tree-hour (GUESS). The
count is a setting (`L7R_BUILD_TOKENS` where the builders are started), so a trial needs no build. Judge it by `read.py` there.

## No cap on the linkers at once (502 T29)

Declined 2026-12-23, on `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-23/502-t29-linker-cap/results.md`. On 2026-12-22 one build had six or seven linkers
open, waiting on the disk. A cap of 2, 3 or 4 was tried through a stand-in `cc` before any was built, to be kept only if builds were no slower.

- Nineteen links replayed, eight wanted at once, ran no faster at the median under any cap, and with a cold cache at 2 took 16.0 s against 6.7.
- In nine real builds of twelve crates' tests no two links ran together, so the cap never acted. Over 17 minutes of every tree's builds, two or
  more linkers were open in 10 of 970 looks.
- It would save about a third of a GiB of the linkers' own memory at 2, while eight want to link; the rest they hold is file pages.
- A rustc keeps its token while it links, so the tokens bound the linkers already, and a link held back leaves its token idle.

The runs were few and the machine loaded, and no build with overlapping links was timed: this says no gain was seen, not what a cap costs.
Reopen it if a day's looks by that record's `sample.sh` show five or more linkers open in one look of a hundred (GUESS).

`BASE_MIB` was fitted again and left at 3.83 GiB. The samples since the waiting tools gave their memory back (502 T26) give 7.31, mostly
extrapolated, and it moves by 5 GiB between days. At that figure one token would fit where eight stand, and the count is not lowered to meet it.

## The tool store keeps by last use (501 T19)

Adopted 2026-12-23, on `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-23/501-t19-tool-keep/results.md`. `tool_store_prune` kept a program's 12 most
recently used builds, so on a busy day it removed builds that were asked for again the same day: 32 rebuilds in 3.44 days, 4,073 s. It now
keeps every build used in the last 8 hours, up to 64 a program, and a program's newest 6 whatever their age. Replayed on the same log, that
avoids all 32. A count that does the same is 73, at 14.1 GB.

Price: 7.8 GB at the busiest, against 3.5. All three values are guesses, fitted to those 32 rebuilds. One line sets them for every
tree at once, with no commit: `echo '6 8 64' > ~/.cache/l7r-tools/store/keep` (the newest, the hours, the most). A tree prunes by its own copy of the script, so the rule holds in full only once
every tree has this commit. Falsifier, read by that record's `keep.py` over the days after: more than two rebuilds a day of a key kept
before, or the store past 12 GB.

## A prioritized task's build, on the gate-first mark (511 T22)

A long build of a tree held by one of the first 8 names of `make prioritize`'s list takes its first token ahead of every other long build:
it marks its wait on `token-want-gate`, as a builder's gate build does, does not give way to that mark, and stands in a line of tickets of
its own (`slot/first.rs`). So does each tool build of such a tree (`build-slot.sh`, asked of `l7r-rust first`). It takes none kept for
promotion, gives way to critical and short builds, marks no wait for a further token, and the pre-warm never does it.

**No class of its own.** While `let-first.py` paused other builds for prioritized ones, 494 waits of prioritized trees ran 10,750 s, and only
30 of them (3,965 s) found another builder's build in line to hold back; the rest waited on builds already running
(`docs/process/BUILDER_SCHEDULING_POLICY/measurements/2026-12-23/511-t22-priority-scripts/results.md`). One mark more would have moved
nothing else.

**Back-out**: `echo off > ~/.cache/l7r-build-slots/gate-first`, which turns the gate build's off with it.

## A request's builds in one wait (the GM's expedited route, 2026-12-23)

Adopted 2026-12-23; it replaces 494 T92's decline ([part-4.md](part-4.md)) for every `test` run. `make builder-checks CRATE="a b c"` built the
test programs of its changed crates one cargo call each, and each call stood in line for a compiler again. 516 T19's request of 19:09Z made
12 calls in 62.5 minutes, 46 of them waiting. Over the builder tasks of 19:00Z to 22:10Z, waits after a request's first came to at most 146
of 253 minutes. The join of 497 T67 served dependents and promotions alone (`joins` in `rustc/kept/joined.rs`): a builder's own crates were
left out so that those told alone kept the short lane.

T92's reason holds for few of these builds. From 12:00Z to 22:10Z that day, builders' and `rust-test`'s one-crate builds were 241 told wide,
846 minutes waiting, and 192 told alone, 147 minutes: 211 s and 46 s each. A joined one waited 198 s. So:

- What a run owes is joined, one call a family, whoever asks. The crates that run whole, those with a part and those only compiled are one run
  now, where `--reaching` made up to three.
- **The place is kept from one build of the run to the next** (`rustc/slot/stay.rs`, `rustc/once.rs`): the second family's call, the compile
  beside the tests, a crate alone in its family, and each crate's own build after a joined one was red. It is let go before any test runs and
  before the asks that compile nothing.
- **It is given up where a critical build waits** for a slot or a token, as it was at every build before, and the run stands in line again.
- Up to eight crates, all told alone, are not joined (`SHORT` in `once.rs`, a GUESS): they build in turn on one place in the short lane.
  The first build of this had three. Its run over four such crates was joined, waited 134 s in the common line and took 170 s, where
  develop's tool took 11 s.

Measured the same evening on a busy machine, a small edit each time, develop's tool and then this one (compiling cargo calls, waits):

| request | before | after |
|---|---|---|
| four crates over three changed ones, two tested and two only compiled | 3 calls, 3 waits, 348 s of 415 | 2 calls, 1 wait, 68 s of 150 |
| a changed crate and three built on it | 4 calls, 1 wait, 160 s of 185 | 1 call, 1 wait, 37 s |
| four crates told alone, of both families | 4 calls, 4 lane places | 4 calls, 1 lane place, 1 wait of 26 s |

A first run of the last in a new build directory, all told wide, made 4 calls and 4 waits with develop's tool, 456 s of 629. With a type
error in one of the second's crates the run named that crate alone; it waited twice, since a critical build took the kept place.

A red joined build still names no crate; each crate's own build after it does, now with no wait unless a critical build is given the
place. 516 T03's request of 20:50Z made 21 calls that way in 31.3 minutes, 27.2 of them waiting. Critical builds take their own slot and
tokens as before, and a promotion still tests its first family while the second builds, so it waits once a family.

Not taken: joining the two families in one call, since the guard's dev-dependencies turn on features of the shared crates (T67), and
`tests/joined.rs` holds that no call names both; a fresh run (`FRESH=1`), which reads no kept key and still builds crate by crate; and
going on past a red crate, which was not tried for test builds.

Price: a run holds its place for all its builds together, so another tree's wait can be longer at one time, and up to eight short builds
follow each other on a lane place. Falsifier: over a day with this in the trees' tools, a run's second `slot-wait` for a token, not on the
critical path, not after a place told short and with no critical build then waiting, or the waits of builds told alone more than half up on 46 s.

## What still goes ahead of a builder's gate build (standalone S1053)

Measured 2026-12-25 (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/standalone-s1053-gate-first-carveouts/results.md`), as the ruling on 499
T57's plan asked: whether the short builds' first places or the critical builds, which the rule leaves ahead, hold a gate build back.
Neither does. Of the 730 s the 54 gate builds of the trial's day waited, at most 4 were behind a short build and at most 80 behind a
critical one. Critical builds were 27% of the compiling beside them and other trees' long builds 62%. So `gate_build_first` stands as
499 T72 kept it, and no task narrows either exception.

# build-slot - part 3 of 3

Part 3 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## A check's builds joined in one cargo call: declined (494 T92)

(Since 2026-12-20 the dependents' tests and compiles are joined: the last two entries below, 497 T67 and T76.)

Declined 2026-12-19, on `docs/records/measurements/2026-12-19/494-t92-joined-builds/results.md`. `make builder-checks` still builds a crate
at a time. One call for a family's test builds, as the coverage build makes, would wait once; but the waits it was filed for were
one-crate builds told wide, which the express lane above now takes. Joined they compile the same units in the same time, 158.5 s
against 158.2 over six pairs, and stand in the wide queue again: the replay has the runs 85 minutes longer over 12 hours and the
other builds waiting 190 minutes more. Break-even is a joined build about 1.1 times as fast. What would move it: the express lane
withdrawn, or a joined build measured past that speed, both arms under one slot hold.

Measured after (2026-12-20, `docs/records/measurements/2026-12-20/slot-waits-after-express-lane/`): the express lane of 489 T47 has not cut the builders' waits for a build slot, 30.2% of task minutes before and 30.3% after. Left for more data: feature 497's measurement task finds which still wait; the lane stays.

## The coordinator's tree waits for no tool build (497 T30)

Adopted 2026-12-19, beside the builders' tool builds of part 2. No tool is edited in the coordinator's tree, so a command there runs any
kept build that holds its closure, staging's too. A command that files, briefs, reports or coordinates and finds none runs the newest kept
build its HEAD holds, one line naming it, the matching build made detached (`tools_older` and `tools_older_key` in
`scripts/hooks/lib/tool-source.sh` name the cases that build as before). Measured: 392 builds, 29,796 s waited in seven days, briefs and
filings 123 of them (`docs/records/measurements/2026-12-19/497-t30-coordinator-builds/results.md`).

Price: for some minutes after a staging move those commands answer as the older tool did. Falsifier: a record written there in an older
form and refused later, or briefs and filings still standing behind builds in the next like count.

## A token nobody builds on is taken back (497 T12)

Adopted 2026-12-19. The shell's broker (`build-slot.sh`, `_build_slot_broker`) could block for good in a timed `read`: bash looks at
the fifo, then reads it, and a byte cargo takes between the two leaves the read waiting past its timeout (shown on bash 5.3.9 by a
preloaded `pselect` that takes the byte there: the 1 ms read stood until killed at 5 s, and without the preload it returned at once).
Where that cargo is then killed the byte never comes back, and the launcher waits on its broker at the drop, its first token held. Three
such launchers held 3 of the 4 tokens in use from about 18:24Z to 19:22Z on 2026-12-19. The broker now empties the fifo by a read that
cannot wait. Beside it, a call waiting for its first token ends a holder whose working directory is deleted and which has no compiler
under it, at two notices running, a minute apart (`rustc/slot/orphan.rs`; `build-slot.sh`'s `_build_slot_orphans`).
Falsifier: one `a compiler token taken back` line naming a build somebody still waited for, or a token held past two notices by a
process with no compiler and no directory.

## Every real cargo in the one pool (497 T54)

Adopted 2026-12-20. Of 20,000 memory samples since 2026-12-17T20:00Z, 249 held over the pool's eight rustc, 23 at the most. Read in
the code, four kinds of call took no token of the machine's: a launcher given a target directory (`guard-shim.sh`, `land-tooling.sh`,
`test-pair-hooks.sh`), which was read as a test's fake build; any build under a scratch `L7R_BUILD_SLOT_DIR`, which had eight tokens of
its own; `make rust-compiles`; and `make hookbench AGAINST=`. Which of them made which burst is matched by time alone, not proved.

Now the cargo tells a test's build from a real one (`build-slot.sh`'s `build_slot_cargo`): the account's own, or the one PATH finds, takes
a slot and the machine's tokens and writes its line, whatever target or slot directory it was given. `slot.rs` keeps the tokens in the
home's directory alike. `rust-compiles` runs under one slot for all its crates (`scripts/gates/rust-compiles.sh`), booked to the lane's tree.

Price: a suite's own guard build waits its turn, and one that outlasts its call's limit leaves that call on the last good guard.
Falsifier: a sample over eight rustc, read again a day after this lands; a live look then at each rustc's cargo and the fifo it was named.

Read 2026-12-20 (497 T69, `docs/records/measurements/2026-12-20/497-t69-cargo-outside-pool/results.md`): FALSIFIED. Of 4,807 samples in
the 14.4 h after T54, 128 held over the pool's count (8, and 9 since 497 T96's `token-quick`), 13 rustc at the most. Seen live: 497 T26's
crate-split measurement starts a plain `cargo -j 3` on its own pipe jobserver (filed as 499 T52). A run of 110 samples, 21:48 to
22:45Z, ended unnamed: neither the samples nor `holds.jsonl` record a cargo outside the pool (filed as 499 T53).

## No places, and the idle tokens lent (494 T22)

Adopted 2026-12-20 as a live trial (the GM, 2026-12-19: "just using the compiler limits, with the ability to designate priority (short)
compiles, etc."). `rustc/slot/policy.rs` and `build-slot.sh`'s `_build_slot_lent` read one word for the machine. At `tokens`, the default,
the room slots are 14, so no build waits for a place. A running build grows by the lane's and the critical path's idle tokens, each
while no call that may take it waits for its first (`token-want`, `token-want-lane`, `token-want-critical`); a first token is never a lent
one, since it is held to the build's end. A long build's first waits while a short or critical build waits for its own. A pre-warm
starts only with a second common token free. The pool stays at eight.

Measured by a replay of 9 h (`docs/records/measurements/2026-12-20/494-t22-slots-or-tokens/results.md`): places retired alone gain nothing, a
fifth place with a ninth token gains less than lending, and lending takes the long builds' time from asked to done down by 58 to 76%.
The minutes are no forecast; the order of the policies held under every guess tried.

Price: seven or eight rustc for more of the time, and a critical or short build may wait for one rustc to end. Back-out, the places
kept as a setting: `echo places > ~/.cache/l7r-build-slots/policy`. Falsifier: a memguard kill or a sample over 9 GiB with 7 or 8 rustc live and
nothing else over 1 GiB; critical builds' slot wait over the 151 min in 9 h before it; or builders' waits not under the figure before
the express lane over the first 8 h live, both read by the same `extract.py` (every `slot-wait` line, minutes an hour): 185.9 over
2026-12-19T01:35Z to 13:35Z. Restated by 499 T54: the 130 first written here had no recorded method.

After, 8 h live from 07:06:19Z (497 T53, `docs/records/measurements/2026-12-20/497-t53-tokens-live/results.md`): no memguard kill, and
the eight samples over 9 GiB at 7 or 8 rustc each had a 2.05 to 2.93 GiB `l7r-gate measure tool-yield` on top; critical builds waited
125 min in 8 h; builders waited 134.8 minutes an hour (121.6 tied to a build), 27% under the figure before the express lane read the
same way (185.9). Ruled by 499 T54: the like-for-like reading stands, since the bar names that figure and no record gives the 130 (or the
task line's 193) a method; 489 T47's own `before.py` agrees, 137.3 an hour before the lane (1,648 min in 12 h) against 91.7 in 497 T05's
window B (1,100 in 12 h, from 04:00Z, T22 live from 07:06Z). The falsifier holds on all three clauses: the places stay retired.

## A critical build grows first (497 T91)

Adopted 2026-12-20. Develop's tool refresh of cfbf9df60f, which promotion waits for, took 13.2 minutes (11:26:50Z to 11:40:04Z). It never
waited to start: the `all 4 held` lines in the log between were staging's refresh of 807f5fd48f, an ordinary build, waiting for one of the
four common tokens it may start on. The critical one was held back after its start. It grew as every other build did, whoever's broker
looked first taking a freed token; its own, the shell's, looks every 250 ms after a miss, the checks' every 25. All eight were in use (8 rustc in 56 of the spell's 77 samples, 7 in 20).

Now a critical build short of a further token holds `token-want-more`, and no ordinary or short build grows while it does. A build's FIRST
token does not give way: critical builds ran for 830 of the 1,440 minutes to 2026-12-20T11:45Z, at most 13.3 unbroken, and ordinary
builds would have stood still through them. A pre-warm, which nobody waits on, does give way. The wait's line says which tokens it means
and, in a tool build's, whose build waits.

What it does not do: take a token back. T22's entry above prices lending at one rustc's wait, and it can be longer. A real cargo with 12
small crates ready and one token past its own gave it back only when all 12 were built (2026-12-20). So a critical build that starts while
others hold every token still waits for one of them to run out of crates ready to build.

NOT KNOWN: how many tokens that refresh held, which no record says. The race is read in the code and shown by a test (2 of 4 freed tokens
lost to one rival, none after); that it made this refresh slow is inferred. It is the worst of 22 in the two days to 2026-12-20T11:45Z,
median 1.0 minutes, 42 in all, the mark of the hold joined to its Phase line.

Price: an ordinary build stays at the size it has while a critical one wants more. Falsifier: over the two days after it is live, a refresh
of develop on the critical slot past 5.9 minutes, the second worst before it, with others building beside it; then the critical path's two
tokens are better not lent at all.

## A ninth token, for short builds alone (497 T96)

Adopted 2026-12-20 (the GM: "increasing the max simulataneous compilers but only for quick compiles"), to be judged live. Over
2026-12-20T05:25Z to 11:40Z the builders' 1,126 builds and checks that ran under 15 s waited 24 minutes an hour, and 21.8% of them
waited longer than they ran. A replay gave a ninth token 0.8 of those minutes, but it counts too coarsely to rank the choice.

One more token, `token-quick`, is the first token of a build of the short lane, where every other it may start on is held. It is never
lent and no build grows by it; the eight stand as they are. It is left untaken:

- unless the memory sampler's reading of the last minute (`mem-used`, beside the slots) is 2,171 MiB or more under the limit, so past
  7.88 GiB in use at 10. Memguard kills at about 9.3, and a build of one crate alone took 1.42 at the most. Memory in use was 6.49 GiB at the
  median of those hours, 7.28 at the 90th percentile and 8.15 at most;
- where the limit is lowered far enough to take a token away, or the count is set by hand.

Price: a ninth rustc, about 0.24 GiB, 1.42 at the most. Back-out: `echo eight > ~/.cache/l7r-build-slots/policy`; every build started after it
follows. Falsifier: a memguard kill or a sample over 9 GiB with nine rustc live; or, over a working day after it is on develop, the quick
builds' wait not under 24 minutes an hour, or the long builds' wait up. Where the quick waits stay, the two lane tokens stop being lent instead.

## The dependents' tests in one run, their builds joined (497 T67)

Adopted 2026-12-20, on `docs/records/measurements/2026-12-20/497-t67-joined-dependents/results.md`; it replaces 494 T92's decline above
for `test --dependents` alone. `make builder-checks` ran each crate built on a changed one by a run of its own: 1,325 s over r659's 26,
a quarter of it the tool reading the tree again before each crate and 8% waiting for a token a crate. Now one run takes them all: the
tree is read once, the test binaries still owed build in one cargo call a family, and the tests run side by side, each crate's filters and
its kept pass its own (`rustc/kept/joined.rs`). T92's reason, the queue for a wide place, went with the places (the entry above); the
compile itself is about as long joined, 347 s against 372 over four pairs.

Price: a joined build asks the common tokens, not the short lane's, and tests of up to a quarter of the cores' number of crates run at
once. Falsifier: the step's minutes, waits counted, not lower over a day, over the checks with five or more dependents.

## The dependents' compiles joined too (497 T76)

Adopted 2026-12-20, on `docs/records/measurements/2026-12-20/497-t76-dependents-check/results.md`. `check --dependents`, the step before
the tests, made one `cargo check` a crate, each with its own wait: over a day 228 steps took 66,456 s, 40,843 of them waiting. One call a
family now compiles what is owed, then each crate's own check runs and compiles nothing, so a crate is still judged and named alone. Four
pairs under one hold took 112.5 s joined, those own checks counted, against 134.9.

Price: a joined call asks the common tokens, not the short lane's, and a step of nine crates or so compiles no faster. Falsifier: the
step's minutes, waits counted, not lower over a day, over the checks with five or more dependents (`steps.py` of that record).

## A lane build gives up no token yet (497 T94)

Measured 2026-12-20, nothing built; left for more data. The GM: "are we sure that our quick builds are no longer queued behind slow builds?" They
still are. Of the quick builds in the short lane from 05:25Z to 11:40Z, 62 of 812 waited past 30 s, and the tokens they could have started on were held
most often by what running builds had grown by (the most in 43 waits), then by a long build's first token (19). The task's own guess, a lane
build whose one crate compiles long, was the main holder in none (`holders.py 2026-12-20T05:25:00Z 2026-12-20T11:40:00Z`,
`docs/records/measurements/2026-12-20/497-t94-quick-waits/results.md`).

So the mend is 497 T96's ninth token, which no build grows by. Weighed and not built: a lane build that compiles long trades its first token for
the next one freed. Without the ninth it answers a holder that was never the main one. With it, a replay that flatters both leaves 11 late
waits where the ninth is held to the build's end and 2 where it is given up after 30 s, so it is filed to follow (499 T02).

Reopened by: T96's live figures, where quick waits past 30 s stay and a long lane build held the ninth.

## One build of a tool for every tree that needs it (497 T90)

Adopted 2026-12-20 (the GM: "we need to make it so that tool builds can be skipped when a binary matching that code already exists"). A
finished tool is kept under the hash of what it was built from, and a launcher in any tree copies it in place of a build, or waits for the
tree that is compiling it (`scripts/hooks/lib/tool-store.sh`, whose header holds the key and what is never kept). It covers all seven
programs and the shared copies; until now only `l7r-gate` and `l7r-rust` were shared, and by commit. Measured: of 147 builds of a night
in trees standing at a commit, 115 made content already built, and 18 of the shared copies' 65
(`docs/records/measurements/2026-12-20/497-t90-tool-store/results.md`).

Price: about 1.3 GB of disk, a fifth of a second to hash the sources before a build, and a panic's message naming the tree that built.
Falsifier: a `built` line in `~/.cache/l7r-tools/store/asks.log` whose key an earlier line of the day has, or a tool that behaves
otherwise than its own tree's build.

## A fix-up on the critical slot, its lint fix joined (497 T98)

Adopted 2026-12-20, on `docs/records/measurements/2026-12-20/497-t98-joined-lint/results.md`. Lane-626 held 43 changes while r662's builder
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

Kept, 2026-12-20, on `docs/records/measurements/2026-12-20/497-t51-wide-after/results.md` (the telling of part 1's 497 T46 entry, over
06:00Z to 21:55Z with it in the pool trees): 98 one-crate builds and checks told wide, 51 minutes waited, 6.2 and 3.2 min an hour against
108.6 and 66.4 before. 38 of them, 37 minutes, were told wide on a path dependency's moved sources that cargo found built (499 T45). 1 of
3,166 builds told short compiled more than one crate: 0.03%, against the 5% that reopens it. Falsifier: part 1's, read the same way.

## The kept tool build after a day (497 T17)

Kept, 2026-12-21: part 2's 489 T65 and T66, counted again over the day after both reached develop (2026-12-19T22:29Z to
12-20T22:29Z), in `docs/records/measurements/2026-12-20/497-t17-kept-tool-build-day/results.md`.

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

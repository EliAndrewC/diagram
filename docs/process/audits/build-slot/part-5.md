# build-slot - part 5 of 6

Part 5 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The coordinator's tree waits for no tool build (497 T30)

Adopted 2026-12-19, beside the builders' tool builds of part 2. No tool is edited in the coordinator's tree, so a command that
filed, briefed, reported or coordinated ran the newest kept build its HEAD held. Since 2026-12-24 every command there runs `develop`'s
([part-8.md](part-8.md), "One copy for every tree"). Measured: 392 builds, 29,796 s waited in seven days, briefs and
filings 123 of them (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-19/497-t30-coordinator-builds/results.md`).

Until 2026-12-23 the matching build was made detached too; none is started now ([part-8.md](part-8.md)).

Price: until develop takes a staging move those commands answer as the older tool did. Falsifier: a record written there in an older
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

Read 2026-12-20 (497 T69, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t69-cargo-outside-pool/results.md`): FALSIFIED. Of 4,807 samples in
the 14.4 h after T54, 128 held over the pool's count (8, and 9 since 497 T96's `token-quick`), 13 rustc at the most. Seen live: 497 T26's
crate-split measurement starts a plain `cargo -j 3` on its own pipe jobserver (filed as 499 T52). A run of 110 samples, 21:48 to
22:45Z, ended unnamed: neither the samples nor `holds.jsonl` record a cargo outside the pool (filed as 499 T53).

## No places, and the idle tokens lent (494 T22)

Adopted 2026-12-20 as a live trial (the GM, 2026-12-19, `F494/request.md`, "2026-12-19: why build slots at all, and the compiler
limit alone (494 T22)"). `rustc/slot/policy.rs` and `build-slot.sh`'s `_build_slot_lent` read one word for the machine. At `tokens`,
the default, the room slots are 14, so no build waits for a place. A running build grows by the lane's and the critical path's idle
tokens, each while no call that may take it waits for its first (`token-want`, `token-want-lane`, `token-want-critical`); a first
token is never a lent one, since it is held to the build's end. A long build's first waits while a short or critical build waits for
its own. A pre-warm starts only with a second common token free. The pool stays at eight.

Measured by a replay of 9 h (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/494-t22-slots-or-tokens/results.md`): places retired alone gain nothing, a
fifth place with a ninth token gains less than lending, and lending takes the long builds' time from asked to done down by 58 to 76%.
The minutes are no forecast; the order of the policies held under every guess tried.

Price: seven or eight rustc for more of the time, and a critical or short build may wait for one rustc to end. Back-out, the places
kept as a setting: `echo places > ~/.cache/l7r-build-slots/policy`. Falsifier: a memguard kill or a sample over 9 GiB with 7 or 8 rustc live and
nothing else over 1 GiB; critical builds' slot wait over the 151 min in 9 h before it; or builders' waits not under the figure before
the express lane over the first 8 h live, both read by the same `extract.py` (every `slot-wait` line, minutes an hour): 185.9 over
2026-12-19T01:35Z to 13:35Z. Restated by 499 T54: the 130 first written here had no recorded method.

After, 8 h live from 07:06:19Z (497 T53, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t53-tokens-live/results.md`): no memguard kill, and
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

Read again 2026-12-26 (S1040, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-26/standalone-s1040-develop-refreshes/results.md`): the falsifier is met. From
2026-12-22T13:16Z to 2026-12-26T05:00Z 50 of develop's 252 refreshes ran past 5.9 minutes, all beside other builds, 32.6 at the worst. The
remedy stands already for growth: since S1716 no build grows by places 0 and 1. What is still lent, place 1 as an ordinary build's first, is kept
here: a refresh grows by neither, so ending it would speed none up. S1721 kept it: the promotion checks' waits fell to none. REOPENS: a build grows by
the two again, or a record of how long a refresh stands wanting a place shows most of its minutes are that.

## A ninth token, for short builds alone (497 T96)

Adopted 2026-12-20 (the GM, `F497/request.md`, "2026-12-20, the morning: stop and start of each runner, tool builds, crates, quick
builds (the GM)"), to be judged live. Over 2026-12-20T05:25Z to 11:40Z the builders' 1,126 builds and checks that ran under 15 s
waited 24 minutes an hour, and 21.8% of them waited longer than they ran. A replay gave a ninth token 0.8 of those minutes, but it
counts too coarsely to rank the choice.

One more token, `token-quick`, is the first token of a build of the short lane, where every other it may start on is held. It is never
lent and no build grows by it; the eight stand as they are. It is left untaken:

- unless the memory sampler's reading of the last minute (`mem-used`, beside the slots) is 2,171 MiB or more under the limit, so past
  7.88 GiB in use at 10. Memguard kills at about 9.3, and a build of one crate alone took 1.42 at the most. Memory in use was 6.49 GiB at the
  median of those hours, 7.28 at the 90th percentile and 8.15 at most;
- where the limit is lowered far enough to take a token away, or the count is set by hand.

Price: a ninth rustc, about 0.24 GiB, 1.42 at the most. Back-out: `echo eight > ~/.cache/l7r-build-slots/policy`; every build started after it
follows. Falsifier: a memguard kill or a sample over 9 GiB with nine rustc live; or, over a working day after it is on develop, the quick
builds' wait not under 24 minutes an hour, or the long builds' wait up. Where the quick waits stay, the two lane tokens stop being lent instead.

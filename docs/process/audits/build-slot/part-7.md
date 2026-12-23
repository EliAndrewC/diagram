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

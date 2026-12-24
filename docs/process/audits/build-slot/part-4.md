# build-slot - part 4 of 6

Part 4 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The fourth wide place, on trial (489 T74)

Opened 2026-12-18: `slot/room.rs`'s `EXTRA_DEFAULT` goes from 1 to 2, so two counted and two room slots run four wide builds at once,
and `build-slot.sh`'s tool builds, which took the counted ones alone, take the room slots too. Earned by 489 T56's replay: a fourth
place that takes any build cut the wait for a slot 69%, where shortest first cut 18 to 21%. The replay charged nothing for memory or
for builds slowed by sharing, so the trial measures both. Before, measured 2026-12-17T21:00Z to 12-18T15:05Z by
`docs/records/measurements/2026-12-18/489-t74-fourth-place/trial.py` (`results.md` beside it): 1,591 s an hour waiting for a slot and
945 s for a compiler token, anonymous memory 6.0 GiB at its peak, test builds 7.9 s, coverage builds 88.9 s and tool builds 20.3 s at
the median. There is no memory gate: 477 T631 dropped the reading, which bounded nothing, and the token pool holds the rustc at
eight whatever the places. Left for more data: the after half is 489 T81's. Falsifier: an OOM kill, or anonymous memory over 8 GiB with
four wide builds running; the slot and token waits together less than a quarter lower in hours as busy; or a kind's median build up
by more than a quarter for more seconds than the waits saved. Any one sends it back to one room slot (`L7R_BUILD_SLOTS_ROOM=1` at
once). The thresholds are GUESSes. Hold marks name the fourth place `room-2`.

THE VERDICT (489 T81, measured 2026-12-18 18:15Z to 12-19 13:00Z, `results.md` beside the script, "The after half"): KEPT at two room
slots. Each hour paired with hours before of the same mean rustc count, the slot and token waits together fell 43 to 44% a build, the
sign holding at every cut-off from 4.0 to 5.3; no OOM kill; 7.3 GiB anonymous at the most. Test builds' median rose 44%, for about
4,000 s against about 64,000 s of waits saved. The evidence is thin: 7 of the 9 paired hours rest on one hour before, pooled hours
change sign with the cut-off, and an hour, not a build, the waits rose 11 to 22%. No more tokens: nothing here tests a larger pool. The
falsifier from here on: an OOM kill, or anonymous memory over 8 GiB with four wide builds running, at a 10 GiB limit; or two like
windows with the setting alternated showing the waits a build no lower at two than at one.

JUDGED AGAIN (494 T80, measured 2026-12-20, `docs/records/measurements/2026-12-20/494-t80-fourth-place/results.md`): KEPT, for the policy
`places` alone (part 3, 494 T22): 48% less a build over 12 paired hours, 50% over 6 without that hour. Not alternated: that
would end T22's live trial.

## Fewer under a lowered memory limit (489 T76)

Adopted 2026-12-18 on the GM's words (`specs/489-lane-builder-followups-2/request.md`, "the container's memory limit lowered from time
to time"): the wide slots and the compiler tokens are counted against the live limit at each look, 2 and 8 at 10 GiB, 1 and 4 at 8, the
room slots shut with the second. The lane and the critical slot keep their widths, the tokens bounding the rustc of all. A count set by
hand stands. Figures, falsifier and what is not measured: `docs/process/audits/builder-count-auto/part-2.md`, "A lowered memory limit steps it
again".

## A repair promotion waits for, on the critical slot (494 T58)

Adopted 2026-12-19 (the GM 2026-12-17: "Can we reserve a builder slot for the promotion queue?"): a build in the tree of a repair
promotion waits for reads itself as marked `L7R_BUILD_CRITICAL`, so it takes the critical slot and the reserved tokens. The repairs
that count: of develop's own red; of an ejected change while a hand-in built on it holds `develop`; and of a red snapshot no ejection clears
(a red merge of main, the hand-ins' red behind one, a revert that cannot be made, a fix on top), until `develop` moves. An integrate repair
of main's conflict does not for promotion's sake, which goes on without it, but does while validation stands for it (below); an ordinary
builder and a pre-warm never do. The rule is `rust/guard/shared/lane/src/lane_log/promotion.rs`'s
`awaited`, read at each run's start, so it ends with the tree's hold. WHY: r635's `make builder-checks` stood 720, 180 and 900 s in single
waits for a wide slot (observed 2026-12-19, its waits' own lines), and nothing would have served a repair that does hold promotion any
better. Falsifier: the correctness tier's own slot wait rising while such a repair builds, the one critical slot then being shared.

### The repair of main's conflict, while validation stands for it (497 T31)

Adopted 2026-12-20: while a taking of main is in flight the lane forms no batch, so the repair of its conflict counts where the lane's
newest `declines` line names the main commit the repair takes, with no batch formed since and validation switched on (`promotion.rs`'s
`declined_for`). The status line reads the same rule and says the conflict under the stage it holds: `validation: 10 queued (stuck - main
conflict: r653 running)`. WHY: r653 stood open from 2026-12-20T01:30Z with 10 changes waiting for validation, and its builder's test run
waited 600 s and more behind four tool builds (the task line's reading). Falsifier: as above, the tier's own slot wait rising while such a
repair builds.

## Develop's tool refresh, on the critical slot (497 T11)

Adopted 2026-12-19 (the GM 2026-12-17: "Can we reserve a builder slot for the promotion queue?"): the refresh of develop's tools takes
`critical-<i>` first, then a wide slot, beside the reserved tokens it had since 477 T689. Promotion and validation both stand until it ends,
so a wait of its is a wait of theirs. It says so itself, by `build_slot_take`'s `critical` argument (`tool-source.sh`'s `tools_refresh`),
and not by `L7R_BUILD_CRITICAL`, which a detached process would hand on. Staging's kept build passes no such word of its
own; while a run that carries the mark waits for it, it builds on that run's mark (502 T67, [part-6.md](part-6.md)).
WHY: over the 480 refreshes that took a slot from 2026-12-17T18:18Z to 2026-12-19T19:28Z, 322 waited for it, 463.9 minutes in all against
177.0 compiling (observed 2026-12-19, method: `holds.jsonl`'s `l7r-tools` marks joined to feature 464's `slot-wait` and `tool-build` Phase
lines within 3 s); the two longest were 1,210 s and 834 s on 2026-12-19, lengthened by three leaked compiler tokens.
Two further waits were judged by their minutes in the same window and left. A refresh that holds its lock through a newer develop: 83 times,
54.0 minutes of slot wait, which this ends, and 26.7 compiling. Validation standing while the tier compares builds: it is the same wait seen
from the lane's tree, and the lane's own runner would wait for the same build with the tree free.
Falsifier: the correctness tier's own slot wait rising while a refresh holds the one critical slot, or a develop refresh that still waits
more than 60 s; the first sends the refresh back to the wide slots, the second asks for a second critical slot.

## The express lane: short builds told, and a token of their own (489 T47)

Adopted 2026-12-19 (the GM 2026-12-17: "this is like the express lane at the grocery store ... a 0.1-second test does not need to wait
nine minutes on a really slow compile"). Figures: `docs/records/measurements/2026-12-19/489-t47-express-lane/results.md`.

- A test build whose changed dependencies another crate's build already compiled is told alone, by a key kept for each library and
  family of crates. 708 of 1,090 builds told wide compiled one crate, and waited 332 minutes in 12 hours.
- A dependent's `cargo check` is told the same way. Until then each took a wide slot: 283 minutes.
- A build with nothing to compile takes no slot and no token, at -j 1. A DELIBERATE, BOUNDED EXCEPTION to "never a compile outside the
  count" (477 T700): a wrong telling starts one rustc past the pool's eight, about 0.24 GiB, and no more.
- The shell's tool builds and develop's refresh are told by cargo's own list of each binary's sources.
- Two tokens of the eight are the small lane's, each a build's first alone. Two, not one, by a replay of the 12 hours at its worst case,
  a long build holding every common token to its end: lane builds wait 509 minutes for a token at one, 64 at two, 2 at three. The lane
  has two places. The long builds go from six tokens to four, and at 8 GiB, where four are left in all, from two to one.
- A third lane place is not earned: a replay gives 256 minutes of waits for 261.

Measured after (497 T05): KEPT with its two tokens. Long builds lost nothing (told wide, 3+ crates: median 58.7 and 73.2 s in
two 12 h windows after, 71.8 before); short test builds went to 14.5/70.3 s at p50/p90 from 24.9/105.0, once 497 T46 mended the
telling and 494 T22 lent idle ones. Falsifier: long builds' median up by more than the waits saved, or over 5% of builds told alone
compiling 2+ crates. `L7R_BUILD_TOKENS_EXPRESS=0` undoes it. Thresholds: GUESSes.

## A check's builds joined in one cargo call: declined (494 T92)

(Replaced. Since 2026-12-20 the dependents' tests are joined: the first entry of [part-6.md](part-6.md), 497 T67. Since 2026-12-23 every
`test` run's builds are: [part-7.md](part-7.md), "A request's builds in one wait".)

Declined 2026-12-19, on `docs/records/measurements/2026-12-19/494-t92-joined-builds/results.md`. `make builder-checks` still builds a crate
at a time. One call for a family's test builds, as the coverage build makes, would wait once; but the waits it was filed for were
one-crate builds told wide, which the express lane above now takes. Joined they compile the same units in the same time, 158.5 s
against 158.2 over six pairs, and stand in the wide queue again: the replay has the runs 85 minutes longer over 12 hours and the
other builds waiting 190 minutes more. Break-even is a joined build about 1.1 times as fast. What would move it: the express lane
withdrawn, or a joined build measured past that speed, both arms under one slot hold.

Measured after (2026-12-20, `docs/records/measurements/2026-12-20/slot-waits-after-express-lane/`): the express lane of 489 T47 has not cut the builders' waits for a build slot, 30.2% of task minutes before and 30.3% after. Left for more data: feature 497's measurement task finds which still wait; the lane stays.

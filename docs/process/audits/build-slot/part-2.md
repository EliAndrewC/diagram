# build-slot - part 2 of 3

Part 2 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The hold's start mark (470 T49)

Each slot taken writes one line to `holds.jsonl` beside the slot files at its take (`rust/gate/crates/rustc/src/rustc/slot/mark.rs`,
`scripts/hooks/lib/build-slot.sh`), so a holder the memguard kills, which writes no `Phase` line, is still there to join: at the
2026-12-02 01:40:20Z kill, 12 to 19 rustc and 7.33-8.00 GiB had only a one-crate lint recorded
(`docs/records/measurements/2026-12-02/470-t45-holder-peaks/results.md`). `ROTATE_BYTES` (GUESS, 4 MiB): about 20,000 marks of about 200 bytes,
five days at 2026-12-01's 4,000 holds, moved aside once to `holds.1.jsonl`; it costs disk, not time - one append a hold. What would
move it: a census wanting a longer window than the two files hold.

`make holder-peaks` (470 T50, `rust/gate/crates/measure_lane/src/measure/holders/report.rs`) is T45's `holders.py` made a measure
subcommand, the census that reads each holder kind's memory against this entry's slots. Its `SHORTEST_S` (20 s: a holder shorter is
left out, two samples at the most at the sampler's 10 s) and `BASE_S` (30 s: a holder's base is the lowest sample in that many seconds
before it starts) are the script's own cut-offs, GUESS knobs of a measurement, not of the slots: they cost nothing at run time. What
would move them: a sampler interval other than 10 s.


## The token pool (477 T700)

Adopted 2026-12-17, superseding the slot's -j above (the GM, 2026-12-17: "Why do we have a limit on the number of compilers per
builder when the thing that we're trying to throttle is the total number of simultaneously running compilers?"): every cargo a
slot's take starts joins ONE machine-wide pool of `L7R_BUILD_TOKENS` compiler tokens (8, UNRESEARCHED), files `token-<i>` beside
the slot files, each an `flock(2)` freed by its holder's death (`rustc/slot/pool.rs`). The cargo joins through a GNU make jobserver
fifo of its own (`CARGO_MAKEFLAGS`, `--jobserver-auth=fifo:<path>`; cargo 1.87 verified on a scratch build of `l7r_gate_core`:
0 tokens ran one rustc at once, 5 m 07 s; 2 tokens 2 m 10 s), fed a token at a time by a broker thread while cargo reads and
emptied of every byte returned or left unread. A lone build so takes all 8, where the fixed -j gave it 3; the rustc at once are
the pool's count however many slots are held. Tokens 0-1 (`L7R_BUILD_TOKENS_RESERVED`, 2) only a run marked
`L7R_BUILD_CRITICAL` takes - the correctness tier's makes and, since this, the lane gate's. A call waiting for its first token
holds `token-want`, and no broker takes a further token meanwhile. The slots stay, bounding the compiling cargo calls; the
shell's tool builds (`build-slot.sh`) join the same pool since 477 T707, through a jobserver the shell keeps (a fifo a build and
a bash broker, `_build_slot_broker`: they build the l7r-rust that holds the Rust broker), the develop refresh on the reserve.
Falsifier: a memguard kill or a shared sample past 9.0 GiB with no more than 8 rustc live, or the tier's compile minutes a
code-changing snapshot no lower than 477 T694's before (check-2951..2985, 192.1 compile minutes over 19 snapshots); either sends
`L7R_BUILD_TOKENS` down or the pool back (`L7R_BUILD_TOKENS=0`, cargo's own -j).


## The tier's tool builds on the critical slot, and the pre-warm's yield (477 T706)

Adopted 2026-12-17 (the GM, 2026-12-17 ~06:0xZ: "more than half an hour to promote one single commit"): under
`L7R_BUILD_CRITICAL` - the correctness tier's makes and the lane gate's - `build-slot.sh`'s tool builds take `critical-<i>` first,
then a counted wide slot, at `L7R_BUILD_JOBS_CRITICAL`; a critical build that finds every slot it may take held holds
`critical-wait` until its take (the shell's and `slot.rs`'s `take_or` alike, `rustc/slot/critical.rs`); a pre-warm starts
nothing while it is held and kills its build in flight, asking it again after (the one exception to 451 T336's never-cut rule,
`rustc/prewarm.rs`); a waiter's `held by:` names only held slots, each with its class. The measurement: the check tree's
`slot-wait` Phase lines, measured 2026-12-17 (`python3 -I docs/records/measurements/2026-12-17/477-t706-slot-wait/slotwait.py
2026-12-16T12:00 2026-12-17T03:38 2026-12-17T06:45`, `docs/records/measurements/2026-12-17/477-t706-slot-wait/results.md`):
after T676's slot every minute of the tier's slot wait was its tool builds' - 20 waits, 32.9 min over 15 snapshots, 0 cargo
waits. The alternative weighed: a second reserved slot for the tool builds (refused by T685's ruling: no added compiles at
once). Falsifier: 477 T713's after half - the tier's tool-build slot-wait minutes per snapshot not lower than the before above,
or a `link-heal` Phase line after a yielded pre-warm build costing a builder more than the wait it freed; either sends the yield
back to never-cut, the critical take staying.

## The builders' tool builds (489 T62, measured 2026-12-18)

`docs/records/measurements/2026-12-18/489-t62-tool-builds/results.md`: 251 tool builds in builders' trees over 18.3 h took
15,117 s and waited 9,904 s for a slot first. 222 followed the builder's own tool edit, so the launcher, which compares all of
`rust/gate` and `rust/guard`, could not use develop's shared build. 70 had nothing to compile and waited 3,181 s. Nothing is
changed here; the five levers, 68% of those seconds at the most, are filed as 489 T63 to T67. T65 and T66 each need 451 T41's rule
(a verdict comes from the code it judges) decided first.

T67 adopted 2026-12-19: a tree standing at `develop`'s tip, its tools unedited, waits for that tip's shared build in place of its own
(cause C of the record: 11 builds, 1,526 s of compile, little of it wall time). Falsifier: such waits running longer than the builds
they replace, read from the `tool-build` lines of the next like window, sends the tree back to building its own.

T63 adopted 2026-12-19: a tool is rebuilt only where a file it was built from moved, by cargo's own list of its sources (cause A of the
record: 70 builds with nothing to compile, 3,181 s of slot wait in 18.3 h). 489 T47 had taken their slot wait away the same day, so what
this saves besides is the compare with the kept builds, the wait for one, and the empty cargo run; that is not measured. Falsifier: a
command found running a tool that lacks an edit of the tool's own sources.

T64 adopted 2026-12-19: in a builder's tree a command runs any kept build that holds the command's own crates and all they build on,
whatever other crate the tree edited (cause B of the record: 23 builds, 1,857 s, and 1,024 s of slot wait in 18.3 h). The code is the
same, so 451 T41's rule stands and nothing is said. Price: the crates a command runs are named by hand (`tools_command_paths` in
`scripts/hooks/lib/tool-source.sh`), so a dispatch that gains a crate no list names would run without the builder's edit of it.
Falsifier: such a command found, or cause B's builds no fewer in the next like reading.

T66 adopted 2026-12-19 on ruling `ask:t65-t66-kept-tool-build` (451 T41's rule relaxed within a bound): in a builder's tree - on its
`task/` branch, its HEAD a commit of `develop` - that edited a crate `l7r-rust` only builds on, the launcher runs that commit's kept
`l7r-rust` (cause E of the record: 56 builds, 2,871 s, and 2,496 s of slot wait in 18.3 h). An edit of the rustc, core or tree crate or
of the workspace's files builds the tree's own; so does `L7R_GATE_OWN_BUILD=1`, which the launcher's line and every refusal name. The
price: a fault the edit puts into `l7r-rust` itself is first met on staging, unless a test of the crates reaches it. Falsifier: rows D
and E counted again after a day; where the promotion reds the kept build caused cost more than it saved, 451 T41's rule stands again.

T65 adopted 2026-12-19 on the same ruling, for `l7r-gate`: in such a tree the paperwork commands - `make decide`, `plan-delta`,
`plan-verdict`, `process-refs`, `task-time`, `task-withdraw`, `claims-triage` (`tools_paperwork` in
`scripts/hooks/lib/tool-source.sh`) - run that commit's kept build unless the crate the command lives in, the dispatch or a
workspace file is edited (cause D of the record: 33 builds, 2,879 s, and 678 s of slot wait in 18.3 h). `tiers` and `help` ran unbuilt
already (470 T83). The line, the setting and the falsifier are T66's; the count after a day is 497 T17's. Price: these commands
answer without the builder's edit beneath them, so a fault it puts into them is first met on staging.

## The lane two wide (489 T57)

Adopted 2026-12-18 on the GM's go-ahead (489#2; his words, `specs/489-lane-builder-followups-2/request.md`, "2026-12-18: the queuing
talk"): `SMALL_DEFAULT` and `build-slot.sh`'s default go from 1 to 2. `L7R_BUILD_SLOTS_SMALL` stays the setting the process reviewer
tunes (RN-208). Measured 2026-12-17T21:00Z to 12-18T15:05Z
(`docs/records/measurements/2026-12-18/489-t57-lane-width/results.md`): 162 of 905 lane takers (18%) arrived with the lane held; a
replay of the arrivals saves about 1.4k s of the 1.57k s observed at two places, about 170 s more at three. Memory: 5.91 GiB
anonymous at the most with two lane-class builds in service, in whatever slots, 6.03 in the whole window, against the kill at about
9.3. That overrules the sum of ceilings which had refused the second place (11.3 GiB, 451 T425 on 470 T45's base) and 472 T15's
condition on the wide holders' p90s: the holders' peaks do not coincide, and the token pool bounds the rustc whatever the places.
Not measured: a lane two wide itself - the replay takes the arrivals as they came. Falsifier: an OOM kill, or a sample over 7 GiB
anonymous, with two `slot-small` builds running sends it back to 1 (`L7R_BUILD_SLOTS_SMALL=1` at once); the same replay over a later
window finding under half the saving, the same. To three: 18% or more of a day's takers finding both places held. Both thresholds are GUESSes.

## Idle trees, and shortest first by a predicted length (489 T56, measured 2026-12-18)

`docs/records/measurements/2026-12-18/slot-queuing/results.md`, over 2026-12-17 21:00Z to 2026-12-18 15:05Z. Trees free under the
cap came to 3,727 tree-minutes: 72% with no listed task left to start, 18% with the listed tasks overlapping a held tree, 7% with
the list's one task held for the GM. Builders waited 270 minutes for a build slot. The best two signals of a build's length (the
median of earlier builds of the same step and crates, and the time since it last ran in the tree) rank builds at 0.62; shortest
first by them cuts the replayed wait 19%, by the kind alone 18%, by the true seconds 34%. An express lane admitted by predicted
length cuts no more than one more ordinary place does (69% each, with memory and slowdown not charged). Left for more data:
nothing is changed here. 489 T73 (say the run list is running dry) and T74 (a fourth place on trial) are filed, and T58's
shortest-first is not earned by these figures.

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

## Fewer under a lowered memory limit (489 T76)

Adopted 2026-12-18 on the GM's words (`specs/489-lane-builder-followups-2/request.md`, "the container's memory limit lowered from time
to time"): the wide slots and the compiler tokens are counted against the live limit at each look, 2 and 8 at 10 GiB, 1 and 4 at 8, the
room slots shut with the second. The lane and the critical slot keep their widths, the tokens bounding the rustc of all. A count set by
hand stands. Figures, falsifier and what is not measured: `docs/process/audits/builder-count-auto.md`, "A lowered memory limit steps it
again".

## A repair promotion waits for, on the critical slot (494 T58)

Adopted 2026-12-19 (the GM 2026-12-17: "Can we reserve a builder slot for the promotion queue?"): a build in the tree of a repair
promotion waits for reads itself as marked `L7R_BUILD_CRITICAL`, so it takes the critical slot and the reserved tokens. The repairs
that count: of develop's own red; of an ejected change while a hand-in built on it holds `develop`; and of a red snapshot no ejection clears
(a red merge of main, the hand-ins' red behind one, a revert that cannot be made, a fix on top), until `develop` moves. An integrate repair
of main's conflict does not, promotion going on without it, nor an ordinary builder nor a pre-warm. The rule is `rust/guard/shared/lane/src/lane_log/promotion.rs`'s
`awaited`, read at each run's start, so it ends with the tree's hold. WHY: r635's `make builder-checks` stood 720, 180 and 900 s in single
waits for a wide slot (observed 2026-12-19, its waits' own lines), and nothing would have served a repair that does hold promotion any
better. Falsifier: the correctness tier's own slot wait rising while such a repair builds, the one critical slot then being shared.

## Develop's tool refresh, on the critical slot (497 T11)

Adopted 2026-12-19 (the GM 2026-12-17: "Can we reserve a builder slot for the promotion queue?"): the refresh of develop's tools takes
`critical-<i>` first, then a wide slot, beside the reserved tokens it had since 477 T689. Promotion and validation both stand until it ends,
so a wait of its is a wait of theirs. It says so itself, by `build_slot_take`'s `critical` argument (`tool-source.sh`'s `tools_refresh`),
and not by `L7R_BUILD_CRITICAL`, which a detached process would hand on. Staging's kept build passes no such word: nothing waits on it but a
tree standing there. Where a run that carries the mark waits for it in the foreground, that run's own mark serves it, as before.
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

Not measured: the waits after, and what two tokens fewer cost the long builds. Falsifier: in a 12-hour window as busy, the pool trees' slot waits not a quarter lower a build; over 5%
of the builds told alone compiling more than one crate (2 of 267 before); any build told nothing compiling something more than once in
100; or long builds' median up by more than the waits saved. `L7R_BUILD_TOKENS_EXPRESS=0` gives the token back at once. The thresholds
are GUESSes.

## A check's builds joined in one cargo call: declined (494 T92)

Declined 2026-12-19, on `docs/records/measurements/2026-12-19/494-t92-joined-builds/results.md`. `make builder-checks` still builds a crate
at a time. One call for a family's test builds, as the coverage build makes, would wait once; but the waits it was filed for were
one-crate builds told wide, which the express lane above now takes. Joined they compile the same units in the same time, 158.5 s
against 158.2 over six pairs, and stand in the wide queue again: the replay has the runs 85 minutes longer over 12 hours and the
other builds waiting 190 minutes more. Break-even is a joined build about 1.1 times as fast. What would move it: the express lane
withdrawn, or a joined build measured past that speed, both arms under one slot hold.

Measured after (2026-12-20, `docs/records/measurements/2026-12-20/slot-waits-after-express-lane/`): the express lane of 489 T47 has not cut the builders' waits for a build slot, 30.2% of task minutes before and 30.3% after. Left for more data: feature 497's measurement task finds which builds still wait; the lane is kept meanwhile.

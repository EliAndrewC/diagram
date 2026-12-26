# build-slot - part 3 of 6

Part 3 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The hold's start mark (470 T49)

Each slot taken writes one line to `holds.jsonl` beside the slot files at its take (`rust/gate/crates/rustc/src/rustc/slot/mark.rs`,
`scripts/hooks/lib/build-slot.sh`), so a holder the memguard kills, which writes no `Phase` line, is still there to join: at the
2026-12-02 01:40:20Z kill, 12 to 19 rustc and 7.33-8.00 GiB had only a one-crate lint recorded
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-02/470-t45-holder-peaks/results.md`). `ROTATE_BYTES` (GUESS, 4 MiB): about 20,000 marks of about 200 bytes,
five days at 2026-12-01's 4,000 holds, moved aside once to `holds.1.jsonl`; it costs disk, not time - one append a hold. What would
move it: a census wanting a longer window than the two files hold.

`make holder-peaks` (470 T50, `rust/gate/crates/measure_lane/src/measure/holders/report.rs`) is T45's `holders.py` made a measure
subcommand, the census that reads each holder kind's memory against this entry's slots. Its `SHORTEST_S` (20 s: a holder shorter is
left out, two samples at the most at the sampler's 10 s) and `BASE_S` (30 s: a holder's base is the lowest sample in that many seconds
before it starts) are the script's own cut-offs, GUESS knobs of a measurement, not of the slots: they cost nothing at run time. What
would move them: a sampler interval other than 10 s.


## The token pool (477 T700)

Adopted 2026-12-17, superseding the slot's -j ([part-2.md](part-2.md)) (the GM, 2026-12-17, `F477/request.md`, "2026-12-17: one
machine-wide limit on compilers, not a -j a builder (477 T700)"): every cargo a slot's take starts joins ONE machine-wide pool of
`L7R_BUILD_TOKENS` compiler tokens (8, UNRESEARCHED), files `token-<i>` beside the slot files, each an `flock(2)` freed by its
holder's death (`rustc/slot/pool.rs`). The cargo joins through a GNU make jobserver fifo of its own (`CARGO_MAKEFLAGS`,
`--jobserver-auth=fifo:<path>`; cargo 1.87 verified on a scratch build of `l7r_gate_core`: 0 tokens ran one rustc at once, 5 m 07 s;
2 tokens 2 m 10 s), fed a token at a time by a broker thread while cargo reads and emptied of every byte returned or left unread. A
lone build so takes all 8, where the fixed -j gave it 3; the rustc at once are the pool's count however many slots are held. Tokens
0-1 (`L7R_BUILD_TOKENS_RESERVED`, 2) only a run marked `L7R_BUILD_CRITICAL` takes - the correctness tier's makes and, since this,
the lane gate's. A call waiting for its first token holds `token-want`, and no broker takes a further token meanwhile. The slots
stay, bounding the compiling cargo calls; the shell's tool builds (`build-slot.sh`) join the same pool since 477 T707, through a
jobserver the shell keeps (a fifo a build and a bash broker, `_build_slot_broker`: they build the l7r-rust that holds the Rust
broker), the develop refresh on the reserve. Falsifier: a memguard kill or a shared sample past 9.0 GiB with no more than 8 rustc
live, or the tier's compile minutes a code-changing snapshot no lower than 477 T694's before (check-2951..2985, 192.1 compile
minutes over 19 snapshots); either sends `L7R_BUILD_TOKENS` down or the pool back (`L7R_BUILD_TOKENS=0`, cargo's own -j).

Read 2026-12-25 (494 T21, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/494-t21-token-pool/results.md`): both numbers KEPT, eight places and two for the
critical builds. In the pool's first 60 hours no compiler was killed for memory, against five in the 24 hours before; samples over eight `rustc`
fell from 8.4% to 1.4%; the correctness tier compiled 7.8 minutes a code-changing snapshot against the 10.2 of 477 T694's 19 (7.5 over all 41
before it, at two thirds of the crates). Builders waited 19.1 minutes a held tree-hour against 6.0, with more trees held and twice the test builds
an hour, so not by the pool alone. The falsifier's memory clause was met later, by kills with eight `rustc` or fewer live where other programs held
the memory. It is restated: a `rustc` killed with eight or fewer live and no other process over 1 GiB. That was met twice on 2026-12-23, each with
nine trees held; the places stay, since two fewer free about 0.4 GiB.


## The tier's tool builds on the critical slot, and the pre-warm's yield (477 T706)

Adopted 2026-12-17 (the GM, 2026-12-17 ~06:0xZ: "more than half an hour to promote one single commit"): under
`L7R_BUILD_CRITICAL` - the correctness tier's makes and the lane gate's - `build-slot.sh`'s tool builds take `critical-<i>` first,
then a counted wide slot, at `L7R_BUILD_JOBS_CRITICAL`; a critical build that finds every slot it may take held holds
`critical-wait` until its take (the shell's and `slot.rs`'s `take_or` alike, `rustc/slot/critical.rs`); a pre-warm starts
nothing while it is held and kills its build in flight, asking it again after (the one exception to 451 T336's never-cut rule,
`rustc/prewarm.rs`); a waiter's `held by:` names only held slots, each with its class. The measurement: the check tree's
`slot-wait` Phase lines, measured 2026-12-17 (`python3 -I docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-17/477-t706-slot-wait/slotwait.py
2026-12-16T12:00 2026-12-17T03:38 2026-12-17T06:45`, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-17/477-t706-slot-wait/results.md`):
after T676's slot every minute of the tier's slot wait was its tool builds' - 20 waits, 32.9 min over 15 snapshots, 0 cargo
waits. The alternative weighed: a second reserved slot for the tool builds (refused by T685's ruling: no added compiles at
once). Falsifier: 477 T713's after half - the tier's tool-build slot-wait minutes per snapshot not lower than the before above,
or a `link-heal` Phase line after a yielded pre-warm build costing a builder more than the wait it freed; either sends the yield
back to never-cut, the critical take staying.

The after half, measured 2026-12-25 (494 T23, `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-25/494-t23-tier-tool-waits/results.md`): 0.49 min a
snapshot over 356 snapshots, against 2.19, and 21 s a tool build against 90. The tier's cargo calls waited 0.49 min a snapshot, none
before. 78 pre-warm builds were killed, 47.8 min of compiling beside the work, and no link repair traces to one. The falsifier is not met:
the critical take stays. The yield went with the pre-warm itself (519 T77, 2026-12-24).

## The builders' tool builds (489 T62, measured 2026-12-18)

`docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-18/489-t62-tool-builds/results.md`: 251 tool builds in builders' trees over 18.3 h took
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
`scripts/hooks/lib/tool-command.sh`), so a dispatch that gains a crate no list names would run without the builder's edit of it.
Falsifier: such a command found, or cause B's builds no fewer in the next like reading.

T66 adopted 2026-12-19 on ruling `ask:t65-t66-kept-tool-build` (451 T41's rule relaxed within a bound): in a builder's tree - on its
`task/` branch, its HEAD a commit of `develop` (or of `staging` since 516 T26, [part-7.md](part-7.md)) - that edited a crate `l7r-rust` only builds on, the launcher runs that commit's kept
`l7r-rust` (cause E of the record: 56 builds, 2,871 s, and 2,496 s of slot wait in 18.3 h). An edit of the rustc, core or tree crate or
of the workspace's files builds the tree's own; so does `L7R_GATE_OWN_BUILD=1`, which the launcher's line and every refusal name. The
price: a fault the edit puts into `l7r-rust` itself is first met on staging, unless a test of the crates reaches it. Falsifier: rows D
and E counted again after a day; where the promotion reds the kept build caused cost more than it saved, 451 T41's rule stands again.

T65 adopted 2026-12-19 on the same ruling, for `l7r-gate`: in such a tree the paperwork commands - `make decide`, `plan-delta`,
`plan-verdict`, `process-refs`, `task-time`, `task-withdraw`, `claims-triage` (`tools_paperwork` in
`scripts/hooks/lib/tool-command.sh`) - run that commit's kept build unless the crate the command lives in, the dispatch or a
workspace file is edited (cause D of the record: 33 builds, 2,879 s, and 678 s of slot wait in 18.3 h). `tiers` and `help` ran unbuilt
already (470 T83). The line, the setting and the falsifier are T66's; the count after a day is 497 T17's. Price: these commands
answer without the builder's edit beneath them, so a fault it puts into them is first met on staging.

## The lane two wide (489 T57)

Adopted 2026-12-18 on the GM's go-ahead (489#2; his words, `F489/request.md`, "2026-12-18: the queuing
talk"): `SMALL_DEFAULT` and `build-slot.sh`'s default go from 1 to 2. `L7R_BUILD_SLOTS_SMALL` stays the setting the process reviewer
tunes (RN-208). Measured 2026-12-17T21:00Z to 12-18T15:05Z
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-18/489-t57-lane-width/results.md`): 162 of 905 lane takers (18%) arrived with the
lane held; a replay of the arrivals saves about 1.4k s of the 1.57k s observed at two places, about 170 s more at three. Memory: 5.91 GiB
anonymous at the most with two lane-class builds in service, in whatever slots, 6.03 in the whole window, against the kill at about
9.3. That overrules the sum of ceilings which had refused the second place (11.3 GiB, 451 T425 on 470 T45's base) and 472 T15's
condition on the wide holders' p90s: the holders' peaks do not coincide, and the token pool bounds the rustc whatever the places.
Not measured: a lane two wide itself - the replay takes the arrivals as they came. Falsifier: an OOM kill, or a sample over 7 GiB
anonymous, with two `slot-small` builds running sends it back to 1 (`L7R_BUILD_SLOTS_SMALL=1` at once); the same replay over a later
window finding under half the saving, the same. To three: 18% or more of a day's takers finding both places held. Both thresholds are GUESSes.

## Idle trees, and shortest first by a predicted length (489 T56, measured 2026-12-18)

`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-18/slot-queuing/results.md`, over 2026-12-17 21:00Z to 2026-12-18 15:05Z. Trees free under the
cap came to 3,727 tree-minutes: 72% with no listed task left to start, 18% with the listed tasks overlapping a held tree, 7% with
the list's one task held for the GM. Builders waited 270 minutes for a build slot. The best two signals of a build's length (the
median of earlier builds of the same step and crates, and the time since it last ran in the tree) rank builds at 0.62; shortest
first by them cuts the replayed wait 19%, by the kind alone 18%, by the true seconds 34%. An express lane admitted by predicted
length cuts no more than one more ordinary place does (69% each, with memory and slowdown not charged). Left for more data:
nothing is changed here. 489 T73 (say the run list is running dry) and T74 (a fourth place on trial) are filed, and T58's
shortest-first is not earned by these figures.

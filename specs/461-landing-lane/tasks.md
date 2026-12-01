# Tasks - feature 461, the landing lane

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `plan.md` (CLEAR at round 3: D1-D15 and its phases 0 to 5), `spec.md` (US1-US5, FR-001 to FR-010), `data-model.md`,
`contracts/lane-cli.md`, `quickstart.md`, `research.md` (R1-R3).

Every task is tooling, so every task is `research: rendering`. Each task is one plan phase item, sized for one builder (at most three
jobs, `scripts/container/builder-brief.md`), and leaves the session a working route when it lands (plan, "The phases - each usable
on its own"). Each line names its files, its D-numbers, its Verify (the plan's) and its order. A task whose files include a HELD
file (`rust/guard/src/**` but its tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit
FILE=<file> WHY="<reason>"` for each before the first edit. Each new refusal's test is written first and seen red, then the check
deleted and the test seen red again (constitution XVIII). New code owes 100% line coverage from its own tests (plan, X). American
spellings, hyphens only.

**Ready now** (nothing blocks them): T01, T03, T04, T05. T02 is ready once T01 lands. Every other phase-1 task waits on T05, the
baseline taken before the first code edit (plan, XIII).

**The 451 parts this feature takes over** (spec, "Taken over from feature 451"), each carried by the task named: T302 part 1 (T03
confirms it), T302 part 4 (T30), T307 part 2 (T06), T307 part 3 (T14), T307 part 1 and the T307 box (T27), T308 (T16), T405 (T28),
T415 (T26). Not taken over but answered: 451 T525, its removal replaced by D1, carried by T30. Their 451 boxes were closed at the move
of 2026-11-27 (feature 462, FR-003), each pointing to the task here that carries it; T302's parts 2 and 3 moved to feature 462 as
`451 T302`.

## Occasions

- none: tooling only - the gate's land, task, tree and new lane crates, the guard's shared queue and its gate-write, pool-idle,
  stall-watchdog and clone-sync guards, the Makefile and `scripts/`; no map feature, sheet, glyph, placement rule or research page
  changes.

## Dependencies

Phase 0 (T01-T04) changes nothing for the session. Phase 1 (T05-T10) is the hand-in: T05 first, then T06 and T07 side by side, T08
after both, T09 after T07, T10 after T08. Phase 2 (T11-T23) is the lane: T11, then T12 and T13, T14 after both, then T15-T22 as each
line says, T23 the phase's real batch last. Phase 3 (T24-T26) after T23. Phase 4 (T27-T30) after phase 3 is in use. Phase 5 (T31)
over the first like window after phase 3 is the route.

## Implementation strategy

Land phase by phase: each phase is a working route on its own (constitution XV), so a blocked phase stops none before it. Phase 1
alone already moves the night's refusals before a gate onto the builder with the context; phase 2 takes integration out of the
coordinator (US1, US3); phase 3 the whole red path (US4, US5); phase 4 makes the lane the one route; phase 5 measures it.

## Tasks

### Phase 0 - the record (no engine code; plan, "The phases")

### Phase 1 - the hand-in (US2, FR-002; D3, D4, D14)

### Phase 2 - the lane (US3, FR-003, FR-005; D1, D2, D5, D6 steps 1, 2 and 4, D7, D8, D9, D13, D14)

### Phase 3 - the whole red path (US4, US5, FR-004; D5, D6 steps 3 and 5, D7, D14)

### Phase 4 - the one route (FR-001, FR-008; D10, D11)

### Phase 5 - the after-measurement (FR-006, FR-007, FR-010; D12, D13)

- [ ] T236 make task-tag F= T= TAG=blocking|bugfix tags an existing box (461 T224's builder: T229's refusal says to edit the box by hand, and T228's ranking reads the tag)
      research: rendering
- [ ] T242 D12's likeness test passes no window under the three tiers: the LOAD band, not the trees band, is what fails - every 8 h window from 2026-11-29T08:46Z to 2026-11-30T10:24Z (106, 10-min steps) misses; the 42 inside the trees band (starts 19:26Z-02:16Z, 2.69-3.25 trees) read median load 21.2-26.0 against the band 10.6-17.6, because the correctness tier and the lane's gates run beside the builders uncounted (median load at 3 trees 26.6 against the night's 13.7, at 4 30.6 against 17.1); the GM restates the load band (LIKE_LOAD_BAND 0.75,1.25, a GUESS knob) or D12 reads load per tree held, before T198 and T202 can rerun; dev/measurements/2026-11-30/461-t198-like-scan/results.md, after-figures.py scan
      research: rendering
- [ ] T243 D12's load band cannot be restated into a likeness condition by netting the tiers out: under the three tiers the machine sits at its build-slot ceiling (slot waits 672 min in 14.8 h after the switch against 16.5 min in the night's 10 h), so gate-free load at the night's 3 trees is 28.2 against 10.2 and the net test's passes are pad artifacts (first LIKE start 19:26Z at LIKE_NET_PAD 0, 20:56Z at 120, none at 600); restate D12 as trees band and span only, load reported beside (the first such window 2026-11-29T19:26Z-2026-11-30T03:26Z), or test slot-wait minutes per tree-hour, then rerun T198 and T202; dev/measurements/2026-11-30/461-t242-net-load/results.md, after-figures.py scan --net, nettable
      research: rendering
- [ ] T247 [bugfix] the lane's auto-tick (461 T235) ticked 461 T198 and T202 (336b688000) when their measurement hand-in 22a0b96ac6 landed, though that hand-in completed neither (its report: both wait on a restated likeness test, now 461 T243); a tick follows the hand-in's Completes: line (464 T69 (3)), never the done ref's task list alone - and T198 and T202 reopen until T243's rerun completes them
      research: rendering
- [ ] T248 [bugfix] the scheduling policy ranks a [perf] task of 0.5 min/day (462 T614) above a [bugfix] that blocks every landing (464 T143, 2026-11-30 ~12:25Z: refused as a departure, escaped with SCHED_OK), and make task-tag (461 T236, handed in 1a0adc863f) is not yet on the clone's tools: a [bugfix] outranks [perf] below some benefit, or a bugfix whose line names a stopped lane or runner ranks as [blocking]
      research: rendering
- [ ] T249 [perf] [benefit: 60 min/day, GUESS: half of tonight's 283 slot-wait minutes over 7 h] retune the machine-wide build slots (rust/gate/crates/rustc/src/rustc/slot.rs: L7R_BUILD_SLOTS 2 wide at cargo -j22, L7R_BUILD_SLOTS_SMALL 1; set 2026-11-26 from a three-builder run's 6.4 GiB peak and load 42 on 22 cores, before the tiers): its own falsifier (dev/audits/build-slot.md, waiting minutes past the compile minutes it saves) now fires - make task-time 04:43Z-11:43Z booked 282.9 min waiting on a slot against 275.8 compiling, and the correctness tier's and the lane's gates now take the same two slots as the builders. Measure, reusing dev/measurements/2026-11-26/builder-count/slot-coincide.py: memory per compile now, cores busy during a warm incremental build (is a slot holder mostly one serial rustc or link?), and a window at L7R_BUILD_SLOTS=3 and 4 (or a lower -j with more slots) against 2 - slot-wait plus compile minutes, peak memory against the 15 GiB host and the GM's other container; set the count from it (the GM 2026-11-30: 'you're telling me that only 2 builders can compile at a time? Even on a warm cache? ... what is the resource limit we hit that limits us to only 2? Are you sure we're capping it at the right number?')
      research: rendering
- [ ] T255 the coordinating session does only orchestration: coordinator_hooks.rs refuses its Write/Edit outside specs/*/tasks.md, request.md, the reviewer notes and the ledger (a dev/audits entry, a source or doc file goes to a builder: on 2026-11-30 the session wrote dev/audits/lane-end-carry-tries.md itself), and a Bash script over the event logs, pool log or lane log longer than a one-line read (the task-time and lint figures the session computed by hand the same morning) points at a measurement brief or a sonnet read agent instead - each refusal naming the dispatch to make; the session's hand fixes of tooling gaps (tasks.md and archive merges, sync merges, stale done refs) each name the task that automates them (464 T118/T133/T130, 461 T254) (the GM 2026-11-30: 'I'm continuing to see lots and lots of activity and diffs in this session, even though I thought this was just supposed to be orchestration and talking to me. What's all of that about? Is that intentional design, or an oversight?')
      research: rendering
- [ ] T257 [perf] [benefit: 20 min/day, GUESS: builders held or killed by hand while another container fills the cap] the self-adjusting builder count (461 T231/T244) reads the containers' shared memory cap: the laptop's memwatch/memguard hold every Claude container to one 10.0 GB cap (2026-11-30 07:45Z: 9.8 GB used, character-sheet 8.3, diagram 1.2; memguard killed diagram's l7r-guard PreToolUse), a limit the disk-pressure and slot-wait inputs never see - sum the containers' memory.current through host-diag (461 T230) and step down when a compile's measured peak would not fit under the cap, back up when it would; the session waited on a hand poll of the same figure (the GM 2026-11-30: 'I kicked off another minor character sheet change, which should be done shortly, at which point you can go back to more builders')
      research: rendering
- [x] T251 [benefit: 60 min/day, GUESS: half of the 289 slot-wait min in 7 h, CPU-bound so less than the waits] trial a third wide build slot TAKEN ONLY WHEN THE SHARED MEMORY CAP HAS ROOM (the 10.0 GB cap is shared by every Claude container - character-sheet 8.3 GB at 2026-11-30 12:45Z, memguard killing our l7r-guard at the cap - so no fixed count: slot 3 taken only while the cap less every container's live use leaves a wide build's 2.54 GiB plus a margin, else the count stays 2; first make the reading see every container, 461 T256) in rust/gate/crates/rustc/src/rustc/slot.rs, for one working window and compare make task-time's waiting-on-a-build-slot plus compile minutes against 2026-11-30 04:43Z-11:43Z (289.4 + 284.4 min); measured by 461 T249 (dev/measurements/2026-11-30/build-slots/results.md): CPU, not memory, binds - a warm wide build asks 7.3-7.4 cores mean (bursts of 22 at a binary's codegen and link, a lint 1.2), rustc 9.6 of 11.2 live cores, anon peak 7.11 of 10 GiB; falsifier: wait+compile not lower, an anon sample over 9 GiB, or CPU pressure share median over 0.5 with three held (back to 2); -j stays 22 (461 T256 is built with T257, 0d9cadfa56: the sampler now reads the shared cap's process memory, so this trial's gate is met once that lands.) (461 T259 corrected T249's figures: wide slots held 789.0 min, not 846; the test runs' idle hold 133.0 min, 17%, the 51.2 cover-run minutes an attribution error.) Withdrawn 2026-12-01: moved to 462 T625, a long-running trial, by the GM's words of 2026-11-30
      research: rendering
- [ ] T252 [benefit: 40 min/day, GUESS: the 184 held min a 7 h window that compile nothing, a quarter of it waited on] a cargo test RUN keeps its wide build slot while the test binaries run (rust/gate/crates/rustc/src/rustc/run.rs tested -> cargo_seen takes slot::around for the whole cargo test): 2026-11-30 04:43Z-11:43Z the test step held 133.0 min and cover-run 51.2 min of wide slot time, 22% of the 846 held min, while other trees waited 538.7 min (461 T249, dev/measurements/2026-11-30/build-slots/holders.txt); build under the slot (cargo test --no-run) and run outside it, the binaries' memory 0.05 GiB a run (461 T259 corrected T249's figures: wide slots held 789.0 min, not 846; the test runs' idle hold 133.0 min, 17%, the 51.2 cover-run minutes an attribution error.)
      research: rendering
- [ ] T253 [benefit: unknown, GUESS] a wide build slot is held while cargo blocks on its own target directory's lock: run A of 461 T249 (dev/measurements/2026-11-30/build-slots/results.md section 2) held a slot 24 s of 63 with no thread running, cargo waiting behind the same tree's background pre-warm (rust/gate/crates/rustc/src/rustc/prewarm.rs); count how often from the Phase lines (a slot-wait or build line overlapping a prewarm line of the same tree) and take the slot only once cargo holds the directory, or let the pre-warm's holder cover it
      research: rendering
- [ ] T256 [bugfix] the sampler's other-container memory misses the container that fills the shared 10.0 GB cap: at 2026-11-30 12:45Z the laptop's memwatch read character-sheet 8.3 GB, gm-assistant 0.2, diagram 1.2 (9.8 of 10.0, memguard killed our l7r-guard PreToolUse), while the sample of 12:46:02Z read the others through host-diag (461 T230, rust/gate/crates/measure/src/measure/sampler/others.rs) as 0.28 + 0.73 + 0.01 GiB; find which scope host-diag does not see or mis-sizes, so a memory-aware slot count (461 T251) and make sampler-report read the shared cap's real headroom RESTATED (461 T257's builder, 0d9cadfa56): the premise was wrong - no scope was missed; the sampler read character-sheet at 9.24 GB at 12:45:41Z and the ~1.0 reading was a later sample after it dropped; the fault was memory.current (file cache counted) where the cap counts anon + kernel, fixed in the same commit as 461 T257.
      research: rendering
- [ ] T258 [perf] [benefit: 40 min/day, MEASURED basis: 125.7 wide-slot minutes in 7 h held by lint at 1.2 threads (461 T249)] lint (clippy on the delta's crates) takes the small build lane, not a wide slot: 461 T249 measured lint holding wide slots 125.7 of 846 held minutes (04:43Z-11:43Z, holders.txt) at a mean of 1.2 threads (runs.txt: lint 1.2 / 1 / 3 mean/median/max, 0.30 GiB), while a wide build bursts to 22 cores - so a lint run blocks a 22-core slot to use one; route lint (and any call whose measured mean is under 2 threads) through L7R_BUILD_SLOTS_SMALL's lane
- [ ] T250 [bugfix] a batch landing (make land T= from the lane's names::tokens, rust/gate/crates/lane/src/runner/run/names.rs) still ticks every task of a hand-in's done line, though 461 T247 made the lane's other-route and direct-route ticks follow its Completes: line (l7r_gate_land::land::hand_in_completed): under hand-in-base origin a measurement leaving a task open (464 T69's Leaves open:) is still ticked by its batch - narrow tokens() by the hand-in commit's message too
      research: rendering
- [ ] T254 [bugfix] the landing ejects a whole hand-in whose Completes: names a task whose box is already ticked (lane-43 ejected 73dcd0e28c for 461 T198, T202, ticked early by the auto-tick 336b688000; repair r79 re-handed it as Completes: T243): drop an already-ticked task from the tick with a note in the landing's output, never refuse the hand-in (rust/gate/crates/land, the refusal 'T<n> is already ticked'; land/hand_in/completes.rs)
      research: rendering
- [ ] T259 [perf] [benefit: unknown, GUESS] the 51.2 cover-run wide-slot minutes T249 booked (dev/measurements/2026-11-30/build-slots/holders.txt) look like holders.py's attribution, not a hold: cover.rs build() drops its slot before the runs (drop(slot), rust/gate/crates/rustc/src/rustc/cover.rs) and run_once runs the binaries and llvm-cov report through run_seen/run_in, which take none; recheck which slot-wait lines holders.py ties to cover-run before pricing a lever there (461 T252, INFERRED from the code, not measured)
      research: rendering
- [ ] T260 the coordinator's shell writes take T255's allow-list: coordinator_hooks.rs judges a Bash write (shared::tree::written) by held() alone, so a heredoc or redirect into dev/audits/, docs/ or the Makefile passes where the Edit tool is refused; extend held_edit to the shell, its .git/ and scratch exemptions kept, after replaying the main session's Bash writes (the measured git discards of dev/guard-messages.tsv, tests.rs 'a_git_write_of_a_held_file' free list, would flip)
      research: rendering
- [ ] T261 [measurement] a COLD lint pass's memory in the small lane: since 461 T258 every clippy pass told wide takes the one-wide lane (rust/gate/crates/rustc/src/rustc/lint.rs, Told::lane_with); its one measured figure is 0.30 GiB after a core edit (461 T249 runs.txt) but a cold pass (empty check units, -j 22) is unmeasured against the lane's 1.42 GiB class - measure one with make census, and where it passes 1.42 GiB cap a told-wide pass's jobs or send a cold pass wide (dev/audits/build-slot.md, 'Every lint pass in the lane')
      research: rendering
- [ ] T262 [bugfix] a lane batch whose every hand-in completes nothing (each task on a Leaves open: line) still ticks its done lines' tasks: make land refuses an empty T= (rust/gate/crates/land/src/land.rs main_held's usage check), so 461 T250's names::ticked (rust/gate/crates/lane/src/runner/run/names.rs) falls back to the done lines - give make land a tickless landing (T= empty under L7R_LANE_BATCH, the work landed, nothing ticked) and drop the fallback; its test a_batch_completing_nothing_names_its_done_lines_as_before flips
      research: rendering
- [ ] T263 the source comments still carry 461 T249's uncorrected slot figures: '846' wide-held minutes in rust/gate/crates/rustc/src/rustc/{lint.rs:23,run.rs:194,slot.rs:44,kept/alone.rs:194,tests/slot.rs:400} is 789.0 after 461 T259 (the 51.2 cover-run minutes hold no slot, link-heal's 1.3 counted twice; dev/measurements/2026-11-30/build-slots/results.md), run.rs's '16%' is 17% of 789, and lint.rs's 'a COLD pass ... is UNMEASURED' is measured by 461 T261 (0.38-0.58 GiB, dev/measurements/2026-11-30/lint-cold/results.md); restate the comments (a measurement may not edit source)
      research: rendering
- [ ] T264 make builder-checks CRATE=rustc (a crate's bare name) fails as 'manifest path /diagram/.clones/<tree>/rustc/Cargo.toml does not exist' with no fix printed: resolve a bare crate name to its rust/*/crates/<name> path, or print the path to pass (seen 461 T263; CRATE=rust/gate/crates/rustc works)
      research: rendering

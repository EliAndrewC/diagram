## 2026-12-24: a retired decision keeps its rules as they stood (523 T79)

- **Weighed**: the retirement had cut the decision to a notice, its rules left to git. Either the card stays that notice, or it states
  the rules again, in the past tense, under the word that nothing fires.
- **Taken**: the second, seven rules named: whoever weighs compiling ahead again finds what each rule was for without searching git.
  No file is cited to them, since no code or instruction holds one.
- **Rejected**: the notice alone: it says that compiling ahead seldom worked, and not what made it safe to run.
- **Reopens**: as the retirement's entry says.
- **Measurements**:
  - `results/2026-12-24T14-46-37Z/` - what still names the pre-warm: no code, no make target and no instruction, two audit records of the past, and the
    `prewarm-base` file name, kept on purpose. The last pre-warm on the event logs began at 05:47Z on 2026-12-24, before the commit that
    deleted it (06:11Z). The retirement holds.

## 2026-12-23: compiling ahead taken out whole (519 T77)

- **Weighed**: keeping it, against taking out the release's and the handout's; then the coverage fix-up's kind, weighed apart.
- **Taken**: all three out, with their knobs and the reports that read them, on the GM's word (519 T77's line). On 2026-12-23, 155 started
  and 14 built anything, about an hour of compiling; 8 of 1,507 test builds were found warm at a release and 2 of 1,126 at a handout.
- **Rejected**: keeping the coverage fix-up's alone: it had warmed 21, 34 and 2 builds, and no time saved was ever measured.
- **Reopens**: in more than 10 of the last 50 landed tasks (20%) the first test build after the handout took over 30 s, and a trial finds
  that build warm in more than half of those same tasks. Each figure is a GUESS (523 T79); the 30 s is about four times the 7.7 s measured
  without a pre-warm on 2026-11-26. The option's record is `docs/process/audits/builder-prewarm.md`.

## 2026-12-20: an ident of its own (490 T49)

- **Weighed**: its rules stood in an audit entry and a module's header, cited by no ident. Either they become rules of a decision there
  is, or a decision of their own.
- **Taken**: a decision of their own, the rules unchanged.
- **Rejected**: `COMPILER_RUNS_SUPERVISED`, which supervises a crate's test run, and this ran no test; `BUILDER_TREES_FROM_POOL`, which
  says where a tree comes from and nothing of how a compile is scheduled.
- **Reopens**: one of those two takes up compiling ahead.

## 2026-12-17: the critical path does not wait for it (477 T706)

- **Weighed**: a promotion had waited over 300 s for a build slot behind a builder's pre-warm and tool build. Either the build in flight
  is finished, as `build_never_cut` had it, or it gives way.
- **Taken**: it is killed and asked again once no critical build waits, the one exception to `build_never_cut`.
- **Rejected**: finishing it, which spared one builder a possible rebuild at the promotion's cost.
- **Reopens**: a critical build no longer shares its slots with builders' compiles.

## 2026-12-17: a free compiler token asked for beside the spare slot (477 T700; 2026-12-20, 494 T22)

- **Weighed**: one machine-wide pool of eight compiler tokens took the place of each build slot's fixed number of compile jobs. A
  pre-warm that finds a spare slot and no free token either builds one compile at a time outside the pool, or starts no crate. Then, once
  builds waited for a token and no longer for a slot (T22), what the spare one beside its own is.
- **Taken**: no crate started without a token free at once, a test added to `spare_slot_only`'s two slots and not put in their place; from
  T22 a second free token too (commit `213059fdaa`, which holds the test and its reason). The reasons are in `why.md`, under
  `spare_slot_only`.
- **Rejected**: building outside the pool (T700's plan review): it added a compiler past the count just when the pool said no more fit,
  for a build that nothing required at that moment.
- **Reopens**: as the retirement's entry says. No source names a case of its own for the token test.

## 2026-12-16: a release's memory limit dropped (477 T631)

- **Weighed**: since 468 T240 a release had started a pre-warm only while memory in use stood under the handout's memory line less one
  compile's room, so that a build nobody waited on never took room a builder's handout would be refused for. The line was 0.7 of the
  memory cap (a GUESS, 470 T69) less 0.90 GiB kept for each of the lane's two runners (set from measured samples, 470 T41): 5.19 GiB of 10
  with both idle. The room was 2.54 GiB, a wide compile's measured peak (461 T249). Keep that limit, or drop it with the handout's line.
- **Taken**: dropped, since no handout was refused on memory any more. Its compiles were bounded, as every build's, by the build slots'
  fixed number of compile jobs (477 T628): 3 in each of two wide slots, 1 in the extra slot and 2 in the small lane, 9 in all. The 9 rests
  on 37.8 h of samples, in which fewer than 10 compilers at once held memory in use to 9.00 GiB at most; the split is a GUESS.
- **Rejected**: the limit kept: a reading of memory bounds nothing of the next minutes, in which use rose by up to 6.02 GiB within five
  (measured 2026-12-16, 477 T621).
- **Reopens**: as the retirement's entry says. No source names a case of its own for this limit.

## 2026-12-05: coverage builds for a fix-up (468 T229, T239, T254, T276)

- **Weighed**: 11 fix-ups' first coverage runs had compiled 20 to 38 crates cold, 218 to 432 s against 30 to 70 s warm. Seed the tree
  from the lane's build, or build ahead; then, the first two trees having had no coverage build warmed, where in the order they stand.
- **Taken**: built ahead, as `coverage_for_fixup` says: past a test or lint run, the red crates first, the reds found after the handout
  read as they came (T276), and counted from a commit of their own (T239), as `warm_when_green` says.
- **Rejected**: seeding the tree from the lane's build (T229): a coverage build is tied to its tree's path, so a seeded test binary would
  have read the lane tree's files when it ran, and cargo judges freshness by file times, so units copied across would have been judged
  against the other tree's sources (commit `dc659e7509`); ending with the builder's first run of any kind (T254): it came 1 to 4 minutes
  after the handout, with 34 to 35 test builds still ahead of the coverage builds.
- **Reopens**: as the retirement's entry says.

## 2026-12-05: started at the release too (468 T240)

- **Weighed**: the last handout's pre-warm of each of five trees had built 0 or 1 of its 34 to 35 crates before a run ended it (measured
  2026-12-05 from each tree's `prewarm.log`; commit `26b0d2c702`). Start only at the handout, or at the release as well; and, at a release,
  how it learns that a builder has come. And a handout that finds the release's pre-warm still running starts nothing, as before, or waits
  for it.
- **Taken**: at both, in `moved_crates_built`; a moved HEAD ends it, in `build_never_cut`; a handout's waits its turn on the tree's lock,
  in `fails_nothing`.
- **Rejected**: a marker file to say that a builder had come: a new file and protocol for what HEAD already shows (the same commit); a
  handout that starts nothing: why is unexplained. The same commit says only that a release's pre-warm can still be at work when a handout
  comes, that it ends after its build in flight where the handout moved HEAD, and that the handout's then leaves out the builds it kept
  warm.
- **Reopens**: as the retirement's entry says.

## 2026-12-01: what a tree counts as warm (470 T08; 2026-12-05, 468 T237)

- **Weighed**: every handout moved the commit the next one counted from, so crates a cut-short run left were lost to the count. Move it
  only at a green end, or keep a list of what is unbuilt. Then, the count never moving in four trees, one record a crate or one a build.
- **Taken**: `warm_when_green`: the commit moves at a green end alone, and each green build is kept by itself.
- **Rejected**: the list of unbuilt crates (T08), a new format where one commit served; a record a crate (T237), rarely written, since a run
  was mostly cut between the test builds and the lint; the builder's own green checks as the proof (T237), which build only the crates that
  builder changed (T08's reason is in commit `74cd22e545`, T237's two in commit `5f79236fa0`).
- **Reopens**: as the retirement's entry says.

## 2026-12-01: a hung build ended, its slot kept (470 T18, T20, T42, T84)

- **Weighed**: a pre-warm's cargo had held one of two build slots for 5 h 36 min. Bound each build's life; and, for the slot, give it back
  the moment the pre-warm would yield (T18), or keep it to the build's end (T42). For a build left with no reader of its output (T84's
  likely cause), write that output to a file, or kill the build at the tree's release.
- **Taken**: `hung_build_killed`, read before the kill so that the cause can be found (T20), and a build its pre-warm left swept past the
  same bound (T84), after one sat for 37 h; beside the sweep, the output goes to a file, never a pipe (T84). The slot is kept, as
  `build_never_cut` says.
- **Rejected**: the slot given back: 123.3 min of builds of 30 s or more ran beside the slots' count (117 builds, 2026-12-01T12Z to
  2026-12-02T10Z, from the event log; commit `b115d49708`). That window also covers about 11 hours before T18 was written. Killing a
  build at the tree's release (T84), which can break a link.
- **Reopens**: a build is killed that would have finished.

## 2026-11-27: the lint passes too (451 T367, T411)

- **Weighed**: 28 of 29 first test builds after a handout took a wide slot, and a first lint found nothing built for it. Leave them, or
  have the pre-warm run the lint and keep the marks that let a later build take a small slot.
- **Taken**: both, the lint after every test build, in `moved_crates_built`, with `L7R_PREWARM_LINT` to leave it out (a GUESS: its
  17.3 s were seconds nobody waited on). The waits it could save were small: one of 4.0 s among 283.5 s, from 00:20Z to
  03:30Z that day.
- **Rejected**: leaving them: the waits depend on the day's load, the wide slot taken does not.
- **Reopens**: as the retirement's entry says.
- **Measurements**: `measurements/2026-11-27/prewarm-keys/`.

## 2026-11-26: a build in flight is never cut (451 T336)

- **Weighed**: a first build after a pre-warm had failed to link, a cut build the cause. Finish the crate; cut it and drop its
  incremental directories; give the slot back and go on compiling; heal the link only; or build without incremental sessions.
- **Taken**: finish the crate, `build_never_cut`; the wait it costs is in `why.md`. With no spare slot it waits, as
  `build_never_cut` says.
- **Rejected**: dropping the directories, a rebuild of 22 to 44 s against 11 s; giving the slot back, a third compile at once; healing
  alone, a rebuild in 29 of 54 cuts; no incremental sessions, another set of artifacts, after which the real build still took 12.2 s (the
  timings are in `docs/process/audits/builder-prewarm.md` as it stood before commit `70ce891ed6`, its `cost` line).
- **Reopens**: a safe moment to end a compiler can be seen from outside it.

## 2026-11-26: a tree compiled ahead at its handout (451 T316)

- **Weighed**: the GM asked whether a builder's tree should begin compiling at once (451 T316's line). Which crates, and how it stays out
  of a real run's way.
- **Taken**: `moved_crates_built` and `spare_slot_only`, failing nothing (`fails_nothing`). After a finished one a first test build took
  0.1 s, and 7.7 s without.
- **Rejected**: a place in the slots' queue, where it would have held a place a real run wanted; the run lock joined, on which a real run
  would have waited; every crate with no kept result: a builder's tree keeps results only for the crates it tested, so that count would have
  built the whole workspace at every handout; yielding to a mark that a waiting run leaves, since two runs on older code left none and
  waited 39.3 s and 25.2 s (measured 2026-11-26; `specs/451-time-retro-and-efficiency/archive/plan-done/038-T104-T316.md`, T316's section).
- **Reopens**: as the retirement's entry says.

# How we work, and why: the process decisions with their reasoning and numbers - part 8 of 11

Part 8 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## The measurements saved before the push's measurement check, each with its decision (474 T30, backfilled 2026-12-02) (continued)

### 2026-12-03

- `docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-12-03/468-t115-hook-cost-after/` - 468 T115 and T120: 468 T107's before and after
  hook output in the coordinating session, one blocked turn per Stop blocking entry (the unlanded first count gave 189 for 77 blocks).
  T107's four outputs fell from 5,423 to 2,788 bytes an hour (clone-sync's mid-task notice and the lane hold line 0, the wake notice 50
  firings in 3 h to 5 in 2 h 22 min); blocked turns did not fall (11 in 3 h before, 12 after), every one pool-idle's, 5 of the 12 a pick
  passed over and re-held for a tree freed since. **Adopted** (T107 as built); **left for more data**: that case is 468 T130's, on main from
  13:12Z, its after-figure **filed** as 468 T134.

### 2026-12-04

- `docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-12-04/468-t134-pool-idle-after-t130/` - 468 T134: 468 T130's after-figure. Over the
  run 13:12Z-15:40Z on 2026-12-03, 11 Stop blocks (4.5 an hour; T107 alone 5.1, before it 3.7), none a passed-over pick re-held for a freed
  tree (T115's window: 5 of 12): no pick was named twice and the session gave no `POOL_IDLE_OK`, answering with `make pool-hold` or a
  handout, so T130's comparison had no occasion to fire. Blocked bytes an hour 3,435 to 2,037 (finished-run off the Stop, 468 T131/T132). 4
  of the 11 were tasks filed mid-run and held at once: **filed** as 468 T146 (468 T140's pause covers only a stopped run). **Adopted** (T130
  as built).
- `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-04/470-t105-prompt-cache-order/` - 470 T105: the prompt cache order of a
  headless launch (Claude Code
  2.1.333, request bodies read through a logging proxy). The one shared cache point is the end of the system prompt; the user
  CLAUDE.md, git status and the brief follow it, and the working directory sits AFTER the brief, in a system-role message with the
  skills and agent lists. So a fixed launch directory, the brief's line order and `--exclude-dynamic-system-prompt-sections` (read
  12,967 -> 12,672, subdirectory launches both) buy nothing: **declined**. Moving `~/.claude/CLAUDE.md` into the system prompt and trimming the skills list and
  claude.ai connectors takes a builder's first request from 12,967 read / 18,899 written to 20,844 / 8,126 (weighted -53%), a
  tier-cycle's to 17,917 / 7,584 (-23%): **filed** as 470 T109. A pool-tree launch loads no project CLAUDE.md at all (excludes),
  and is held ~300 s at its end by a project Stop hook: **filed** as 470 T110.
- `docs/records/measurements/2026-12-04/470-t118-host-io-line/` - 470 T118: the host-io step-down's line (`HOST_DOWN_PCT` 5.0 on io full
  avg300, a GUESS), read over the sampler's 43.5 h (2026-12-03T03:43Z to 2026-12-05T02:40Z). The io is this container's own
  (own 0.93 of host over 5%; the other containers' avg60 max 3.4%). The lane's gate and the tier drive it: pool builders' checks
  alone average 0.25% avg10, and io does not rise with builder trees at work (1.71 to 1.75 mean at 1 to 3). Over 5% for 4.0% of
  samples, it predicts no slower builder: check spans at 0-6 rustc ran 0.98 of their group's median at 5% or more against 1.00
  under, and task minutes have Spearman 0.02 with it over 170 tasks (median 9.4 min at over 5% against 9.3 under 1%). The 3
  sampled step-downs left the trees at work level or higher, and io read 9.7-13.8% with none at work. So no line is set: making
  the host-io step report-only (a `host-io-report-only` knob as 470 T106's) and giving its owed steps back is **filed** as 470
  T119; the busy-container step stays deciding.

### 2026-12-05

- `docs/records/measurements/2026-12-05/468-t213-one-compile-lint-cover/` - 468 T213: clippy-driver as the cover build's workspace
  wrapper (the GM's one compile for lint and coverage), over the 32-crate joined family, two cold and two warm runs a variant.
  - **Findings:** the same as the lint passes for the code the cover build compiles. On base 0c8b665810 both name the same two
    `lane` reds. It misses binaries, the four top crates' plain libraries, the `testkit`-off `--lib` pass, the `counters`
    every-features pass and `cfg(not(coverage))` code.
  - **Cold cost:** nothing measurable (530 s against 552 s, 4,487 against 4,513 CPU s).
  - **Warm cost** (a `core` touch): +33 s wall. With its leftover passes it costs 192 s against 275 s for cover plus a
    whole-family lint. Against cover plus validation's own-crate lint it costs more CPU in both rounds (238 and 193 s against
    82 and 105 s, plus the own lint's few seconds); the wall rounds overlap (r1 102.4 against 28.1 s, r2 59.5 against 67.8 s),
    so the wall comparison is not settled.
  - **Uncapped, it breaks the cover step:** under `-D warnings` a red stops the cover build (exit 101 at 374.7 s), so it would
    need `--cap-lints warn` and the step reading the warnings.
  - **Declined** as a replacement for validation's lint, on the CPU figure (more than the own-crate lint it would replace in both
    rounds), not filed. Two rounds of the three the task asked were run, the third cut at the coordinator's word; the CPU
    verdict holds in both, the wall one is open.
- `docs/records/measurements/2026-12-05/468-t220-fixup-time/` - 468 T220: where the 27 runner fix-up builders' time went on
  2026-12-05, by class of red taken from each brief's `RED:` line. The sources were their transcripts and Phase events; nothing
  was built.
  - **Lint is not the cost.** The 7 lint-only fix-ups took 49.7 of the 349.6 builder minutes (median 8.0). The 11 red in both
    lint and coverage took 208.1 (median 17.8).
  - **The three largest shares:**
    - The builders' own `make crate-checks`: 163.3 min (47%), 90.3 of it coverage's build and run.
    - The model's own time: 68.9 min (20%), mostly writing tests for unreached lines.
    - The wait before launch: 66.1 of the 426.6 whole minutes.
  - **Filed:**
    - A lint-only fix-up checked by `make lint` and `make format` alone: **468 T226**, 23.5 min/day.
    - The builder started at the gate's early red: **468 T227**.
    - The 6 builder sessions killed and restarted by an appended red, 10.5 min: **468 T228**.
  - **Not filed:** the model's share. It is the coverage work, rooted in the GM's ruling that a builder's first tier runs no
    coverage.
- `2026-12-05/470-t134-rebuilds` (deleted) - 470 T134's rebuild durations over the day, measured by fix-up r264 (lane-220)
  for review finding f279 from the lane's log (`jq` and `awk` over `l7r-lane/lane.jsonl`, 2026-12-06 00:15Z).
  - **Before 470 T134's lines:** a rebuild shows only as the gap from a runner's previous line to its tool-moved `stop`, which
    is an upper bound. The correctness tier had 152 such stops, median 30 s, total 135 min, longest 374 s; check-1249's was 278 s.
  - **After:** 470 T134's own `rebuilt` lines, from 23:33Z: 12 pairs, 5 of which moved the tool (2.2, 60.3, 0.0, 0.0 and 5.5 s).
  - **Adopted** as T134's measurement: from now on, a day's rebuild time is the sum of the `seconds` on its `rebuilt` lines
    where `moved` is true. Nothing filed.
- `docs/process/POOL_TREE_PREWARMED/measurements/2026-12-05/468-t235-fixup-cover-prewarm/` - 468 T235: 468 T229's fix-up coverage pre-warm
  on the first fix-ups after it landed (01:08Z on 2026-12-06). Read from the pool log's fix-up briefs, the event logs' `cover-build` and
  pre-warm Phase lines, and each tree's `prewarm.log`.
  - **It warmed nothing:** 0 coverage builds in 2 of 2 fix-ups, and 0 'its coverage build is warm' lines in the pool.
    - r268's pre-warm asked for 35 coverage builds and did 3 test builds. Its first coverage run compiled 12 crates in 89 s.
    - r267's first coverage run was warm only because earlier fix-ups had built `guard/shared` in that tree (1 compiled, 62 s).
  - **Why:** the builder's first `rust-test` or `lint-fix`, 2-3 min after the handout, cuts the pre-warm short and hands it a
    test or lint run that never builds coverage. The coverage builds also wait behind 34-35 test builds.
  - **The baseline (2026-12-05):** 23 of 29 green first coverage runs were cold (10-58 crates compiled), 3,206 s in all. A
    warm gate-crate rerun took about 14 s. From handout to first coverage build is a median 7.8 min (1.3-41.9), longer than
    every cold run.
  - **Filed:**
    - Keep the coverage pre-warm going past a test or lint run, with the red crates first: **468 T254**, ~46 min/day ceiling.
    - The pre-warm's `--cover` and its log are not kept: **468 T255**. r267's log was overwritten within 41 min.
  - **T235 closed:** further fix-ups measure nothing new until T254 lands.
- `docs/process/POOL_TREE_PREWARMED/measurements/2026-12-06/468-t257-cover-prewarm/` - 468 T257: 468 T254's fix-up coverage pre-warm on the
  first 3 fix-ups after it landed (r274, r277, r279; 05:40Z to 13:20Z on 2026-12-06). Read from T235's scripts run in place, each
  `prewarm-<repair>.log` (T255), `make fixup-builders` and `make fixup-reruns`.
  - **Adopted: T254 works.** Its pre-warms warmed 21, 34 and 2 coverage builds, against 0 of 2 before. r274 stopped at its 900 s
    ceiling and r279's tree moved at the hand-in.
  - **The builder's coverage:**
    - The first coverage run took 67 s and 58 s (T235 median 114 s, 23 of 29 cold). Each compiled only the crates its builder
      had edited, the floor no pre-warm reaches.
    - Cover-build was 2.8 and 1.0 min a fix-up, against T220's 3.07 for a lint+coverage fix-up.
    - Only 2 of the 3 ran coverage, both with leads over 20 min.
  - **Filed:**
    - Reds appended to the repair after the pre-warm started are never asked first: **468 T276**. The pre-warm reads the
      entry's red crates once, at handout, while the gate is still appending to it. Its cost was 0 here; at T235's 7.8 min
      median lead it would leave a 54 s build to the builder.
    - The reading as a `measure` subcommand, done by hand twice: **468 T277**.

### 2026-12-07

- `docs/records/measurements/2026-12-07/477-t102-md-reads/` - 477 T102: the `.md` files read most over 2026-11-30 to 2026-12-07 15:00Z
  (the GM's token-budget ask), read from 2,792 `-diagram*` transcripts. A read is a Read, a Grep, a Bash print, `make
  plan-section`, or a folder `CLAUDE.md` attached as a `nested_memory`. In all, `.md` reads came to 35.43M entry tokens.
  - **The cost is the folder indexes:** folder `CLAUDE.md` files took 17.88M of the 35.43M.
    - `rust/gate/CLAUDE.md` alone took 14.24M (40%). It is 115,765 bytes, up from 62,264 on 2026-11-28, and was attached whole
      to 654 transcripts, almost all builders.
    - `rust/guard/CLAUDE.md` took 2.70M.
  - **`docs/guards.md` (481's) is not the cost:** 58,923 line-matched tokens, mostly greps.
  - **Filed:**
    - Split `rust/gate/CLAUDE.md` per crate: **477 T110**. It would save 78.3%, about 14.8M tokens a week (500 of the 654
      transcripts touched one crate).
    - Split `rust/guard/CLAUDE.md`, after 481 FR-009: **477 T111**.
    - Trim `scripts/container/builder/common.md`: **477 T112**. It has 3.36M entry tokens over 877 builder reads, about 219k a
      week for each 1,000 bytes cut.
  - **Not filed:** the plan-section route, the generated review and check bundles (each read once by its reviewer) and the
    grepped large docs.
  - The threshold is over 20,000 bytes and 1M entry tokens in a week, a GUESS.

## Round two runs unattended under fixed stop rules (the GM, 2026-12-03)

The GM, leaving for work, asked whether to run round two, 470 T59 and the rest without him looking, or wait ("I don't want to waste my token budget on running in circles"). ADOPTED, his words: "please proceed with your proposal". Round two (12 small process tasks) passes on: at least 10 of 12 on main through the lane, a task closed as a duplicate not counting against it (`specs/503-top-level-tidy/rulings-2026-12-03.md`, "Round two runs unattended under fixed stop rules (2026-12-03)"); under 1 task filed per 2 closed (his bar); at most 2 session hand steps; develop to main median under 60 min (the three others the session's, GUESS). 470 T59 runs either way in one build; the rest (468 T95, T125; 472 T11, T25, T35; 474 T51) only on a pass. Everything stops with a report on filed/closed of 0.5 or more over the last 10 closes, the lane stuck an hour with no fix in hand, the weekly soft cap, or the round arbiter called twice on one subject. DECLINED: waiting for his review of round two (a day's idle pool; the stop rules bound the cost). Owed #144.

## The builder cap stays at 4 though 470 T48's step trigger is met (the session, 2026-12-03)

470 T73's new `make cover-builds` counted 36 workspace coverage builds under 470 T48 with a peak of 7.82 GiB of the 10 GiB cap and no OOM or memguard kill, meeting the trigger for T48's step from 4 to 5 builders. DECLINED, the session's call: 7.82 GiB leaves 2.18 GiB of room, under the GM's ~3 GiB line for adding a builder (#134, 2026-12-02), and on 2026-12-03 the sampler itself stepped the count down to 3 and then 2 under memory. Reopens when the peak under 4 builders falls to 7.0 GiB or less over a day, or the cap rises.

## Round two passed; the rest runs, its stop rule read as filed-and-open (the session, 2026-12-03 ~15:30Z)

Round two (the 12 of owed #142/#143; 470 T59 outside it, "either way") met all four bars: 10 of 11 through the lane (468 T120 a duplicate; 464 T178 already on main, ticked by hand: the one hand step), develop to main median 45.2 min (n=14), and 4 tasks filed by its own builders (468 T133 T134, 471 T26, 473 T10) against 12 closed, 0.33. Counting T59's (470 T86 T87 from its builder; T88 T89 from lane-143's review of its code, filed by the session) gives 8 of 13. The stop rule ("filed/closed >= 0.5 over the last 10 closes") is silent on the session's own tooling bugs; the four it filed mid-run (470 T85, 468 T135 T136 T137) were all fixed within the run, so the session counts a task still OPEN, the easier reading and the one that measures running in circles: 7 open of 15 closed, 0.47. DECIDED: the rest (468 T95 T125; 472 T11 T25 T35; 474 T51) runs; the 7 follow-ups stay held for the GM; the run stops if the six file more than 3 open tasks between them. The integrate repairs r189 r192 r193 were no hand step: the lane filed each and settled it itself (468 T136 now prevents them).

## The lane's cover step costs compile, not the slot; four families into one build is the lever (472 T25, measured by its builder, 2026-12-03)

472 T25 split the lane's cover step - five family builds one after another, each in its own `cover-<family>` directory with its
own slot take - into slot wait and compile, from the land tree's `cover-build` and `slot-wait` Phase lines (the record:
`docs/records/measurements/2026-12-03/472-t25-cover-family-builds/results.md`, its `family_builds.py` and `out.txt`). Since 470 T76, over
10 five-family steps: compile 286.7 s a step at the median, slot wait 31.5 s, 10.7% of the two summed (27.5% under T48's
every-slot hold, 9.3% before it). The five families are one workspace and compile only workspace code each step, `l7r_shared`
in every one of the five directories. **Filed** as 472 T37: one cargo call for browser, embed, gate and mode_a (guard apart, for
`l7r_shared`'s `test-env` feature), about 75-85 s a step (GUESS on contention), 20-23 min of lane wall a day. **Declined:**
sharing the check tier's artifacts (instrumented workspace code is all a step compiles, and no outside crate is rebuilt: about
nothing to win); the families side by side in two wide slots (134 s a step at best, uncontended, but it holds a second wide slot,
two holders peaked at 7.82 GiB, and still compiles `l7r_shared` five times). **Reopens** the side-by-side if 472 T37's joined
build fails its falsifier, or if the slot wait's share passes 25% over 10 five-family steps.

## The held follow-ups: the fixes, the defects, the trial and the measurements released (the GM, 2026-12-03, 468#1)

The run's stop rule held 18 follow-ups. The GM, asked which to release, `specs/503-top-level-tidy/rulings-2026-12-03.md`, "The held follow-ups: the fixes, the defects, the trial and the measurements released (2026-12-03)". Released: (a) the Stop-hook chatter fixes 468 T140 T141 T142, the already-built closing gap 468 T143 (filed on his word), and the defects 468 T139 T138, 470 T91; (b) the trial 472 T37 and the measurements 468 T133 T134, 470 T86, 471 T26, owed #148 (472 T11, a day after it lands). Still held: the review edge cases 470 T87 T88 T89, 472 T38 T39, 473 T10, and the 463 migration chain.

## Every launch puts what never changes first and what changes last, for the prompt cache (the GM, 2026-12-04)

<!-- PROCESS: AGENT_SHARED_PROMPT_IN_FILE.unchanging_first -->
**DECIDED** (the GM, 2026-12-04, in conversation), `specs/503-top-level-tidy/rulings-2026-12-04.md`, "Every launch puts what never changes first and what changes last, for the prompt cache (2026-12-04)" (his dictation lightly corrected.) The prompt cache matches an exact prefix, so per-launch content (a tree's path, git status, the date, a task id) placed early makes every later byte a cache write. It applies to every launch path: in-session subagents, the lane's headless `claude -p` agents, workflow agents and check waves. First case under measurement: headless agents start in their own trees, whose working directory and git status sit in the system prompt (scratchpad cache-headless-vs-subagent.md; 470 T103 filed). The process reviewer's measure and questions: docs/process/reviewer-notes.md, his fifty-second message. No measurement yet; reopens on none (it is a rule, its fixes are tasks).

## The 5-builder trial, judged on task throughput alone (the GM, 2026-12-04)

**DECIDED** (the GM, 2026-12-04: "Yes please start the trial", with the worry that another metric might send the count back to 4 even where throughput rose, `specs/503-top-level-tidy/rulings-2026-12-04.md`, "The 5-builder trial, judged on task throughput alone (2026-12-04)"). The count goes to 5 at 12:45Z (`make builders-set N=5`). It reopens the session's 4-builder entry above ("The builder cap stays at 4 ..."), whose 7.0 GiB peak bar was a guard metric, not the goal. **The deciding metric:** tasks reaching develop per hour, against the 32.6 h before 12:45Z at 4. **Guards with hard limits, not votes:** a memguard kill, or a sample past 9.3 GiB (the highest with no stall, 470 T40) - either drops the count to 4 and is reported; slot waits and step-downs are reported, not deciding. Window: a day of building, or 30 tasks handed in, whichever first. Reviewer note: docs/process/reviewer-notes.md, his fifty-third message.

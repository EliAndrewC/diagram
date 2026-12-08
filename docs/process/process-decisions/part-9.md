# How we work, and why: the process decisions with their reasoning and numbers - part 9 of 10

Part 9 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## The prompt cache, measured (2026-12-04, a reader agent; scratchpad cache-headless-vs-subagent.md)

Headless builders DO read the fixed prefix from cache: 29 builder launches over two days each read 11.7-13.0k tokens (the system prompt and tools) on their first request and wrote ~20k. In-session general-purpose subagents read a median 18.7k and wrote ~23k; defined-agent subagents (spec-fidelity, escalation-check, ...) usually read 0 and wrote 7-14k. The ~20k each launch writes is per-launch content placed before stable content: the working directory and environment, then both CLAUDE.md files, the git status and the brief. Under the prompt-cache rule above, the fix is order - the stable text ahead of the tree and git status - filed as a 470 task (the cache order).

## How a shakedown run is measured (the GM, 2026-12-05)

A SHAKEDOWN is a set of ordinary tasks run through the system end to end to see that it basically works - landings, no rescues
by hand, nothing stuck - before a change of course that needs a stable system (the first: 463 step 11, before the process
reviewer; the GM, 2026-12-05: "every time in the past that we have attempted to Run through a dozen tasks or so at a time, it has
resulted in us finding just really ... basic issues where things were not able to land, or they had to be rescued and fixed by
hand, or they got stuck"). It starts on the GM's explicit go, once the tooling it depends on has landed, and a run going poorly
stops for a talk. Measured against a recorded start time:
- wall time per task (hand-in to main) and tasks landed per hour;
- batches, fix-ups, ejections and repair builders;
- every stall and every intervention by hand, logged as it happens;
- tasks filed during the run by kind - a regression the run caused, a pre-existing defect it found, a review finding, a planned
  filing (the run's own planned units are not growth);
- the GM's queued-message waits (the coordinator is busier during one).

## Validation skips the hook tests when no hook changed (the GM, 2026-12-05)

**DECIDED** (the GM, ~18:55Z, dictated, then "So please make that change now"): "we want to run all hook tests if any hook has
changed since the last time we ran the full hook tests in a validation. However, if no hook has changed, then I think it is a
waste of time and CPU and everything to be rerunning them. ... our hook tests are essentially, in a lot of ways, just a
different project ... I am not concerned about map generation code breaking our hook tests. ... Even though it is run side by
side, I think that just the effect on CPU and memory alone is enough for us to want to skip it in that case." Why the rest of
the gate does not get the same rule, in his words: "our code base can have things interact in weird ways, and you can have a
unit test fail in one place because of code in a totally different place". This amends 461 FR-008 for hooks-test alone, by his
words. Built as 468 T208. Figures: hooks-test ran a median 119 s per full gate on 2026-12-05 (12 full gates; lane-213's 4.3
min under load), beside the static group. What would reopen it: a hooks-test red that a change outside the hook paths caused.
468 T210 widened the hook paths to the gate (`rust/gate`) and all of `scripts/`, the tools the suites call: 135 of the 146
`tests/hooks/*.sh` suites run `l7r-gate` or make targets; the skip stands for a batch touching only the engine and its records.

## Validation re-runs only what the fix-up touched (the GM, 2026-12-05)

**DECIDED** (the GM, ~18:15Z, dictated): "I feel like the rerun gate should be partial, right? I mean, even if they rerun fast,
that's not guaranteed to be the case because we will always have some tests and checks which are inherently slow. So being able
to skip them probably massively speeds up the process ... go ahead and make that change to make reruns partial, unless there's
some reason why we aren't doing that that I'm unaware of." The reason it was whole: 461 FR-008 ("Nothing of the existing checks
is dropped: a change lands only through the same gate") and the knob `land-tier-checks` = `full`, "moved only on the GM's
words" - these are those words. Nothing is dropped: the first attempt ran every check over the batch, and the re-run covers
everything the fix-up's commit can reach (its crates and their reverse dependents, its files' lint, the hook suites its paths
select, spec-lint and the push checks over its delta); a main that moved meanwhile reruns whole. Built as 468 T203. Kept as he
said: ONE fix-up per batch, and a fix-up that starts at the first one-pass red - both handed to the process reviewer.

**Measured, too few batches** (468 T205, 2026-12-05 ~21:30Z; `docs/records/measurements/2026-12-05/468-t205-partial-rerun/results.md`,
its table `reruns.txt`): of the four fix-up batches since the knob moved at 18:48Z, lane-213's runner predated T203's code,
lane-214's fix-up touched the Makefile and `tests/hooks/hookrun.sh` (it reaches everything, 0 kept), and lane-215 and lane-216 kept
only what the class table's lint row keeps (15 cover crates; 35 of 39 guard suites and 3 cover crates), through a defect - the
keep reads only a fix-up's first red, not the reds appended later (filed 468 T222; lane-215 kept cover on a crate its fix-up
changed). Re-runs on the fix-up's commit: 3.4, 4.5 and 2.1 min, against a median 3.7 min (1.3 to 11.9) for the day's 15 lint
fix-ups at `full`. No later gate went red in a kept crate or suite. lane-216's landing run went red on the keep itself (no hooks
stamp beside kept suites), cost 11.8 more gate minutes and a wrongful ejection, mended by c93861f36a (r259) and its
misattribution filed as 468 T218. The reach rule's saving is unmeasured: measured again under 468 T223 once 6 or more batches run
at `fixup-partial` with T222 fixed. What would reopen the value: a later gate red in a crate or suite a re-run kept.

**Measured again, 4 of 6** (468 T223, 2026-12-06 ~03:00Z; `docs/records/measurements/2026-12-06/468-t223-partial-rerun/results.md`,
its table `reruns.txt`): lane-218 to lane-221 ran with T222 in the runner (lane-222's fix-up still running). Each answered a tier
review's red, which has no class, so the reach rule alone decided. GUARD SUITES: 36, 61, 47 and 66 of 74 kept, re-runs ran 0 to
299 suite-seconds against 1,259 to 2,923 at the red attempt, no later gate red in a kept suite, every landing pushed. CRATE CHECKS:
0 kept in all four - the `reach` test reads the stamp key's own inputs, so an unreached crate already stands unchanged; rust
cover (156 to 419 s, 34 crates where a fix-up touched rust/guard/shared) was the re-run's longest step. Re-runs 4.1, 6.1, 9.8, 6.3
min. The knob stays `fixup-partial`; the rest measured under 468 T252 (by 468 T251's `measure fixup-reruns`), a review red's class
row priced as 468 T253.

**Measured, 6 of 6** (468 T252, 2026-12-06 ~06:00Z; `docs/records/measurements/2026-12-06/468-t252-partial-rerun/results.md`, its tables
`reruns.txt` and `builder-split.txt`): lane-223 and lane-224 re-ran (5.8 and 7.8 min); lane-222 ended unmerged with main, no
re-run. Rust cover bounds the re-run in 5 of 6, rust lint in lane-224 (306.3 s against cover's 298.8 s), hooks-test in none
(longest shard 10.6 and 18.7 s, 69 and 66 suites kept). lane-224's runner carried 468 T253's review-red row: cover kept 27 of 35
crates, yet its whole rose to 298.8 s, its build 242.9 s. No later gate red in a kept crate or suite. The knob stays
`fixup-partial`. A batch with a fix-up is long for its builder, not its re-run: lane-224 took 100.2 min, its fix-up r273 81.5 of
it (68.0 past the red attempt) - `make lint-fix` 41.1 min over 5 runs, `make crate-checks` 32.1 over 3 (one killed at the
harness's 10-minute background limit and run again), clippy 76% of the whole; lane-223's r270 took 18.0. Levers filed: 468 T262
(`lint --fix` re-linted unchanged crates, 14.4 min in r273), T263 (refuse a builder's background make, 9.9 min in r273, 2 kills in
79 transcripts), T264 (`measure fixup-builders`).

**The fix-up builder measured by a tool** (468 T264, 2026-12-06 ~06:20Z;
`docs/records/measurements/2026-12-06/468-t264-fixup-builders/results.md`, its output `fixup-builders.txt`): `make fixup-builders` reads
every lane fix-up builder of a window - its transcript's make runs, each run's steps from its `Phase` lines, minutes by make
target, the model's rest, runs killed or repeated - and gives T252's hand figures back (r273 lint-fix 41.1 over 5 runs,
crate-checks 32.1 over 3, builder-done 1.3, one kill; r270 13.8, 2.5, 0.5). Over the 4 fix-ups finished 00:00-06:20Z (142.5 min),
`lint --fix` steps took 86.5 min (61%), 37.9 of it inside `make crate-checks`. No new lever priced beyond T262 and T263; filed 468
T266, the tool marking a crate unchanged since its last clean lint, so T262's saving is read per window.

**T262's saving priced by the tool** (468 T266, 2026-12-06 ~06:45Z;
`docs/records/measurements/2026-12-06/468-t266-fixup-lint-unchanged/results.md`, its output `fixup-builders.txt`): `make fixup-builders`
now marks each crate a run lint-fixed `first`, `changed` or `UNCHANGED since <run>`, against its builder's last clean `lint --fix`
of it, from the transcript's edits (`fixup_builders/edits.rs`); `(dep edited)` where only a crate it builds on was edited. Over
T264's 4 finished fix-ups (142.5 min), 9 crate lints (23.6 min) were UNCHANGED, 10.1 min of them with no dependency edited: T262
saves 10.1 to 23.6 min (7% to 17%). It agrees with T252's hand reading of r273 on 6 of its 7 UNCHANGED crates (19.7 of 21.3 min);
the seventh, land at run b (1.65 min), sits in a red run whose per-crate verdict only the builder's log held, so the tool reads it
`first` and errs low. Filed 468 T269, `lint --fix` writing each crate's verdict on a Phase line, so a red run's clean crates
and T262's skips are read; not filed, a builder's `timeout N make` (19 such calls in 50 transcripts, one cut, 2.9 min).

## One repair builder for promotion's ejected commits (the GM, 2026-12-05)

**DECIDED** (the GM, ~18:00Z, dictated: "I actually would like you to make this change now before we move forward"), after he
asked why two ejected commits get two repair builders ("all of the correctness checks are fundamentally things that have the
same shape of repair, which is keep iterating on them until failing correctness checks pass ... So why is two ever better than
one then?"). The session's account of the reasons for two - parallel repairs, each task's own intent, a combined commit coupling
two fixes, the second ejection found only after the first repair began - was weighed in his favor: none is unavoidable (one
commit per task; a late ejection joins the running repair as validation's fix-up takes late units), and repairs are not on
promotion's critical path. Built as 468 T200. Not measured: tokens and minutes per repair builder; the process reviewer's notes
(`docs/process/reviewer-notes.md`) hold the exchange. What would reopen it: a measured cost of the combined repair
(re-ejections from coupled fixes, or a repair's context past its budget).

## The two stages are PROMOTION and VALIDATION; "land" stays generic (the GM, 2026-12-05)

**DECIDED** (the GM, 2026-12-05, dictated): "we say that things land on any branch. So something can land from a builder onto
staging, it can land on develop from staging, and it can land on main from develop, and that's all fine. However, something is
promoted from staging to develop, and it is validated from develop to main. I think that promotion and validation more closely
match what we are talking about in terms of what those steps are doing, and then that allows us to use words like landing or
land more generically."

**Amended** (the GM, the same afternoon, ~17:30Z, dictated): "I am not saying that we need to stop calling something a
correctness tier or that I have any problem with that ... the correctness tier is the checks, and then promotion is the act of
moving something. So you perform the correctness tier checks in order to promote something, and that's all just fine. We don't
need a rename. ... I think that the word check should be generic ... we do checks within the builder and we do checks at the
Correctness tier, and we do checks ... as part of the validation process ... correctness check can remain the thing that we
perform in order to promote something." So, the terms:

- **Promotion** (`staging` -> `develop`) is the ACT of moving; **the correctness tier** (the correctness checks; the code's tier
  `check`, `check-tier-*`) is the CHECKS run in order to promote. Both names stay; they name different things.
- **Validation** (`develop` -> main) is the act of moving a batch onto main, with its own checks (the gate, the review) as part
  of it; the runner that does it stays "the lane" (`make lane`, `land-tier-*`, batches `lane-<n>`).
- **Land** is generic: a hand-in lands on `staging`, a promotion lands on `develop`, a validation lands on main.
- **Check** is generic: a builder's checks, the correctness checks, the validation's checks. "Correctness check" names the
  promotion's.
- The status segment says "promotion queue empty" for an idle promotion (the GM, the same afternoon; 470 T127).
- The status segment opens with the builder slots the system allows, "3 builder slots" ("1 builder slot"), before the two stages
  (the GM, 2026-12-05: "before showing me the promoting stats and the validating stats, I would like to see something like 3
  builder slots"; 470 T150) - the slots, never the builders active, which the GM sees.
- The status segment's words since 470 T155 (the GM, 2026-12-05): "build slots" in place of "builder slots" ("1 build slot"),
  and "queued" in place of "waiting" for both stages ("1 promoting since 7:48 (checking), 1 queued", "validation: 3 queued").
- No rename of any command, knob or code name. The docs' definitions say promotion and validation where they describe the
  moves (CLAUDE.md's three branches, `docs/process/worktrees.md`'s "The three branches and the switch"), filed as a task. What would
  reopen this: the GM.

## The tooling run before the process reviewer and the Rust port, under stop rules (the GM, 2026-12-04, 470#0)

**DECIDED** (the GM, 2026-12-04, ~13:10Z: "Okay, please raise the soft cap to 70% and proceed with starting the run under those rules now. You are pre-approved to permanently delete the parked old clone and trees when the time comes."). The run builds every tooling task we said we want before the process reviewer and the port resume: feature 463's chain (steps 9-13), 470's and 468's open tasks, and what they file. Engine and map work stay out. Soft cap 70% (hard stop 75%), Julie's account.

**The evidence it converges** (scratchpad filed-closed-by-round.md, defect-severity.md, 2026-12-04, reader agents): 103 filed against 119 closed since 12-03 02:00Z (0.87); REAL defects (a wrong outcome, not lint, wording or a nit) per closed: overnight and round one 0.43, round two 0.21, the rest run 0.65 (coordinator-found lane and hook bugs), round three 0.20. 54 of the 103 were real, 14 trivial ones became their own task, 35 were not defects (planned steps, measurements, speed-ups).

**Stop rules** (the run stops and reports through escalation-check if either trips):
1. REAL-defect filings per closed task over the last 20 closes reach 0.6 or more.
2. The open tooling list fails to shrink across a 6-hour window.

**463 step 13** (the park deleted, the point of no return): pre-approved by the GM in the words above; it still waits for its own precondition (a day of landing on the new layout since step 12, `make layout-check` clean).

**Amended** (the GM, 2026-12-05 ~09:20Z: "we can delete the old clone and old trees as soon as the new layout is confirmed to work and we know they have no unsaved work we want to keep. We don't need to wait a day."). Step 13's precondition is now: the new layout confirmed working (step 12 landed and a batch landed through it since) and nothing unsaved in the park (`make layout-check`: every parked ref and commit reachable from `/diagram`'s refs or `origin`, and no parked tree holding an uncommitted change, untracked file or stash entry). The one-day wait (GUESS: 24 hours) is dropped; 463 T036's line amended to match.

Declined: holding the run for the GM's 1-per-2 bar on every filing (all counts miss it, 0.87 and 0.60; the real-defect count is the one that measures circling, his words: "only if 'defect' means a real defect and not a lint error we're trivially fixing").

**Amended** (the GM, 2026-12-05 ~01:00Z, answering 470#1 after rule 1 tripped at 0.60: "I thought we had relaxed that rule about the ratio"; earlier, 12-04: "I am okay relaxing the specific 1 per 2 requirement so long as we are converging"). The run resumes. Rule 1 (real defects per closed) is REPORTED at each 6-hour check, not a stop; rule 2 (the open tooling list shrinking across 6 hours) is the one that stops the run, as the measure of converging.

**Amended again** (the GM, 2026-12-05 ~13:05Z: "we can stop worrying about that 6 hour window, since I'm home all day today."). The 6-hour checks end: no further TOOLING RUN CHECK is owed, and neither rule stops the run while he is home and watching. The last check (owed #171, 13:00Z) passed: open tooling tasks at develop 14 -> 10 (463 7, 468 2, 470 1, 472 0, 473 0), main 10; its rule 1 measurement was stopped unfinished, being reported only. What would reopen a window: an unattended run again (overnight or away).

**Amended** (the GM, 2026-12-05 ~15:05Z: "also please raise the soft cap to 90%"). The weekly soft cap goes from 70% to 90%, so the hard stop moves from 75% to 95% (`usage_cap.py cap 90`; the account read 58% when it was raised). The run carries on under the new figure. What would lower it again: another word from the GM.

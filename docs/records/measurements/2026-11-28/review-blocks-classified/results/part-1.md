# What the BLOCKED plan reviews of 461 and 462 demanded, classified (2026-11-27 and 2026-11-28) - part 1 of 7

Part 1 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## How many, and how found

- `plan-review.json`: **45 BLOCKED rows** (461: 40, 462: 5), no two rows identical (a second recording of one round revised its text).
- Transcripts: 214 plan reviews of 461/462 since 2026-11-26 18:00 UTC; **41 ended BLOCKED** (5 more NOT-REVIEWABLE or refused,
  no verdict). The 45 against 41: T104's one round recorded twice (+1), T120's two reviewers each recorded twice (+2), 461's
  plan three rows against two transcripts (+1), T126 five rows against four transcripts (+1, untraced), and T79's block of
  04:25 UTC in the transcripts but no longer a row (-1).
- The unit below is the EPISODE: one task's run of BLOCKED rounds until CLEAR (or open). **28 episodes: 26 tasks, and 2
  plan-level reviews dispatched by the coordinator with no code standing (counted apart).** results.md 3(b)'s seven are among
  the 26.
- Method: four parallel passes, one rubric, each reading the reviewer's final text and the builder's actual Edit calls from
  the verdict to the next dispatch, confirmed against the landed commit; the INTERFACE rows and the dependent "yes" rows
  re-read by the assembling session and checked in git (T47's `lane_works(p, &clone, pid)` call in 349a5337f7; T95's default arms
  in `builder_brief.rs` and `builder_queue/repairs.rs`, 6738d0ad04; `Refusal::Unnamed` kept by T24's fe64e2947d;
  `L7R_LAND_READY` read by `speckit.rs` alone outside the land crate).
- ONE rule for INTERFACE: the changed signature or format is used by code OUTSIDE what the task itself wrote or edited. By it
  the assembling session reclassed two of the passes' rows: T59/T60 (a pub enum variant read only in T60's own files) to EDGE,
  and T101 (a format whose one reader the same fix changed) to INTERNAL-REDO. The episode records below keep the passes' words.
- Every one of the 26 but T82 was blocked BEFORE its hand-in, with its code already built (measure and design tasks aside).
  So the dependent test is the counterfactual: who built on the same symbol, format or behavior afterwards.

## The table (26 task episodes, then the 2 plan-level)

Class by widest reach. Lines are code / test, rough, from the Edit calls. "Dep" = would a later review have forced a dependent
task to change. Exposure: LIVE = run by the session's own lane, hooks or make targets; likelihood of the CASE in a day.
Minutes: `3b` = results.md 3(b), builder minutes BLOCK to round-2 dispatch; others are this record's own verdict-end to
next-dispatch gaps on the builder's transcript, per round. Never summed with the counts.

| # | task | what was ruled | class | code/test | dep | exposure, case | min |
|---|---|---|---|---|---|---|---|
| 1 | 461 T05 | coverage named as the task's exit against "runs no coverage" | PROSE-ONLY | 0/0 | no | none | 0.4 |
| 2 | 461 T12 | watchdog exemption covered every session of the clone, not the one waiting | INTERFACE (`lane_works` signature, in-crate) | 45/75 | YES T47: one call and a fixture | live hook, rare | 4.6, 2.7 |
| 3 | 461 T20 | a double wake for one red left on purpose | EDGE | 9/31 | no | live, rare | 0.4, 1.4 |
| 4 | 461 T15 | a refusal naming no change ejected the whole batch; r2: one naming two stopped the lane | EDGE | 90/85 | YES T24: fix re-sited in its handler, tens of lines | live, OCCURRED twice 11-28 (T76's, T109's why-lines) | 4.6, 2.1 |
| 5 | 461 T59/T60 | a measurement's hand-in also skipped the feature close | EDGE | 8/15 | no | live path, rare | 2.3 |
| 6 | 461 T68 | an unnumbered "T61's D2" read as the plan's own decision | EDGE | 45/15 | no | live (`make decide`), OCCURRED (the reviewed block) | 5.7 |
| 7 | 461 T24 | a row naming several changes ejected all unhalved, innocents too | EDGE | 25/35 | no | live, plausible (row form occurred) | 4.3 |
| 8 | 461 T79 | ticks would close an arbiter's repair; a lone hand-in held the Stop rule | EDGE | 14/20 | no | live, plausible (precondition occurred) | 4.0 |
| 9 | 461 T81 | unlisted `[bugfix]` tasks unnamed; r2 coverage as exit (prose) | EDGE | 55/30 | no | dormant until T82 wired it, then plausible | 3.7, 1.2 |
| 10 | 461 T25 | a failed carry with no conflicting path stopped the runner at every restart | INTERFACE (a new `why: carry` value in `repairs.jsonl`) | 40/45 | YES T95: a match arm, a guard, a test (conservative) | live, rare (0 of 28 entries) | 3.5 |
| 11 | 462 T562 | the GM's lever closed "rejected" unmeasured (measure task) | PROSE-ONLY | 0/0 | no | none | 0.8 |
| 12 | 461 T95 | a several-change push repair still refused at handout | SCOPE-ONLY (T102 filed, open) | 0/0 | no | dormant, rare | 5.4 |
| 13 | 462 T547 | "every output the same" as the requirement | PROSE-ONLY | 0/0 | no | none | 0.2 |
| 14 | 461 T104 | a mixed bundle passed a class pick; a read error passed a start | EDGE | 45/40 | no | live, plausible / rare | 3b 26.5 |
| 15 | 461 T82 | a brief skipping a queue's order neither refused nor recorded (after hand-in) | SCOPE-ONLY (T118, T119; arbiter accepted) | 0/0 | no | live in kind, left unfixed | 7.5 |
| 16 | 461 T125 | one re-run a batch, not one a red | EDGE | 40/2 tests | no | live, plausible | 2.4 |
| 17 | 461 T101 | a second feature's ready group left out of the push | INTERNAL-REDO (the second group's push redone; `L7R_LAND_READY` format and its one reader changed in the same fix) | 45/35 | no | live, plausible (8 of 16 replayed batches mixed) | 3b 7.9 |
| 18 | 462 T573 | a no-binary hook call still waits 45 s, then unguarded | SCOPE-ONLY (T577 filed) | 0/0 | no | none for the change | 2.0, 0.6 |
| 19 | 461 T126 | three design rules (design task; D3 ended by the arbiter) | PROSE-ONLY | 0/0 | no | none | ~18 |
| 20 | 461 T143 | one `make owe` released every deferred line of a turn | EDGE | 25/40 | no | live Stop hook, OCCURRED (the incident behind the task: several promises in one turn) | 3b 8.3 |
| 21 | 461 T152 | `make lane-wait` quiet under a stale hold; other guards' notices dropped | INTERFACE (weak, additive: `protocol::run` reply, a log line kind) | 70/165 | no | live, plausible | 3b 15.2 |
| 22 | 461 T35 | count not set, figures deferred (measure task, 3 rounds) | SCOPE-ONLY | 0/0 | no | none | 6.9, 1.8, 0.7 |
| 23 | 461 T120 | a coverage red could still eject through a halving | SCOPE-ONLY (T156, T165; set grown; demand not met at landing) | 0/0 | no | live, left unfixed, rare | 3b 1.7 |
| 24 | 461 T153 | restart by stop-and-spawn let `make lane-stop` miss the runner | INTERNAL-REDO | 75/130 | no | live, rare (seconds-wide window) | 3b 6.8 |
| 25 | 461 T151 | `LANDING=` entries left "carried always" | EDGE | 4/4 | no | live path, rare | 1.6 |
| 26 | 461 T155 | the fix-up's hand-in asked no first pass; T168 left out | EDGE | 95/125 | no | live once asked, plausible; never ran unfixed | 3b none (never cleared) |
| P1 | 461 plan (2 rounds) | tripwire could never fire, a batch reordered hand-ins, no fresh agent for two wakes | PROSE-ONLY (design, ~140 plan lines) | 0/0 | n/a (nothing built) | none then | 4.6, 1.0 coordinator |
| P2 | 462 moved blocks | "disk work later" against the GM's order | SCOPE-ONLY (T549 filed) | 0/0 | no | - | 1.0 coordinator |

## Counts (26 task episodes; the 2 plan-level apart)

- By class: **EDGE 12, INTERFACE 3, INTERNAL-REDO 2, SCOPE-ONLY 5, PROSE-ONLY 4.** Code changed in 17; no code in 9.
  Sensitivity: by the question's literal wording (any pub name or format other code reads, the task's own files included) T59/T60
  and T101 are INTERFACE too: INTERFACE 5, EDGE 11, INTERNAL-REDO 1. By a stricter one (a consumer's code had to change) T152
  is EDGE + SCOPE: INTERFACE 2.
- The 3 INTERFACE are additive or in-crate (a parameter added, a value added to a file format, a hook reply merged): none
  would have broken code another task wrote, except T12's one call in T47 (written after the fix, on the fixed signature).
- **Dependent test: 3 of 26 would have forced a dependent to change, none its own design**: T12 -> T47 (one call and a
  fixture); T25 -> T95 only on the conservative reading (T95's two readers take the new value by a default arm and a
  `!= "conflict"` guard, so a T95 written before the fix may have needed nothing); T15 -> T24 as a fix RE-SITED in the handler
  T24 rewrote (tens of lines, borne by the fix, T24's logic unchanged). 23: no (file overlap alone in most).
- **Exposure test, the 17 code-changing blocks** (all in code the session itself runs, since this is tooling): the wrong
  case **occurred on the record 3** (T15, T68, T143 - cited), was **plausible in a day 8** (T24, T79, T81, T104, T125, T101,
  T152, T155 - this record's judgment where no line is cited), and was **dormant 6** - a live path whose case is rare (T12,
  T20, T59/T60, T25, T153, T151).
- **Neither** (no dependent change, and no occurred-or-plausible live defect fixed): **13** - the 9 no-code episodes and T20,
  T59/T60, T153, T151. Live-exposure (occurred or plausible) 11; dependent 3; T15 is in both.
- Of the 9 no-code blocks, 4 left a live or dormant defect standing as a filed task (T82, T95, T120, T573): the block
  changed the record, not the behavior.

## Minutes (separate; not to be added to anything above)

results.md 3(b), builder minutes from BLOCK to the round-2 dispatch: T104 26.5, T152 15.2, T143 8.3, T101 7.9, T153 6.8,
T120 1.7, T155 none (open at the cap); 66.4 over the six, which that record says it cannot split between redoing and work owed
anyway. The other episodes' figures in the table are this record's own gaps (median about 3; largest T126's ~18 on a design).

## Facts beside the classes

- Several forced fixes were themselves redone within a day by later tasks: T20's by T15 (41 minutes later), T15's by T76 and
  T109, T24's by T109; T60's finding was mooted by T75 four hours later; T549 (filed by P2) was ruled "a session's reading".
- T82 is the one episode blocked AFTER hand-in, on text three earlier rounds had cleared; it ended in scope and an arbiter.
- T155 is still recorded BLOCKED; its fix was made by a successor with no second round. T120 and T155 landed without the
  tasks T120's block said must land with them.
- 11-27's work all reached main in one landing (01:03 UTC 11-28): every 11-27 dependent was in flight in a pool tree.

## What this sample cannot show

- Two features, both TOOLING (the landing lane, hooks, gates), two days, one coordinator. Tooling is run by the session
  itself, so every code path here is one the session runs; the sample holds no engine or map work.
- Whether a CLEAR review missed something (168 CLEAR rounds unexamined), and whether the reviewer's account of a wrong
  outcome is right - the outcomes here are the reviewer's, checked against the hunk but not reproduced.
- The dependent test is a counterfactual: all but T82 were fixed before hand-in, so no dependent actually changed. What
  WOULD have been built on the unfixed form is inferred from what was built on the fixed one.
- What a later review costs the blocked task itself (a second trip through the lane: T101 was ejected twice for other causes
  and took two repair builders) is not a dependent's cost and is not measured here.
- Line counts are rough; the likelihoods marked plausible or rare are judgments unless a line is cited.

---

# The episodes, one record each

## 461-T05

EPISODE: 461 T05 - phase 1's first task: the hand-in's carry (the land crate's no-commit apply)
ROUNDS: r1 11-27 17:51-17:54 UTC a0f6e15f6c999eff5 BLOCKED (plan-delta blocks, 10 decisions, 1 NOT LEGITIMATE); r2 17:55-17:56
  a53643c76d1561ee1 CLEAR. Dispatched by a35d9a96ccc21d5e0 "Closing half: 461 T05 the hand-in's carry". Code BUILT at round 1 (the
  land crate 185 tests green).
1. RULED: the section made coverage the task's exit - "That step brings back the closing-step coverage the GM questioned" (FR-002,
  SC-002: the hand-in "runs no coverage"). WRONG OUTCOME: no wrong outcome in the code: a wording of the task's done line. The
  builder had ALREADY run the coverage (its brief's CHECKS line told it to); the block removed the claim that it is an exit.
2. CLASS: PROSE-ONLY. LINES: code 0 / tests 0; plan.md 4 edits, about 7 lines.
  HUNK: plan.md T05 part A item 6 "Green: the land crate's tests and coverage as above." -> "Green: the land crate's tests and
  `make builder-checks` as above; coverage is the gate's, at the landing."; also "Filed as T32; lands before T16" -> "before T12"
  (the reviewer's aside on T32's order).
3. DEPENDENTS: fixed before hand-in. No code changed, so nothing to depend on. Same files (the land crate) touched next by T06,
  T07 (17:5x-18:38). LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no.
4. EXPOSURE: NONE (no runtime effect). The practice it ruled on - a builder running coverage at closing - is a brief's CHECKS line,
  not this section; the block did not change the brief.
MINUTES (builder's clock, mine): verdict 17:54:59 -> r2 dispatch 17:55:25 = 0.4.
CONFIDENCE: high.

## 461-T12

EPISODE: 461 T12 - phase 2's runner (make lane-start/lane-stop, the detached `l7r-gate lane --work`, the stall watchdog learns it)
ROUNDS: r1 11-27 21:11-21:14 UTC a2c99851212d63730 BLOCKED; r2 21:18-21:20 a9783f98761be727a BLOCKED (a NEW demand on round 1's
  fix); r3 21:23-21:26 ae2c24b70c57c95e1 CLEAR. Dispatched by a5070889f896f6aa4 "Closing half: 461 T12 the lane's runner". Code
  BUILT and committed in the pool tree at round 1 (the build half, c1ea68801b, 20:57 UTC).
1. RULED: r1 - Decision 7's watchdog exemption "also covers every other session claiming that clone, a page session for example";
  r2 - round 1's narrowed form still "look[s] at the clone, not the session ... Nothing ties the wait to the session being judged".
  WRONG OUTCOME: a stalled session other than the coordinator, in a clone whose lane runner lives (all night on a working night),
  is never nudged by the stall watchdog. Who meets it: the GM, with a second session (a page session) stalled in the coordinator's
  clone, unnoticed.
2. CLASS: INTERFACE (in-crate; secondaries EDGE, and round 1's own fix thrown away in round 2). `pub(crate) fn lane_works(p,
  clone) -> bool` became `lane_works(p, clone, session: Option<u64>)`, and a new `pub(crate) fn waits_on_lane(argv)` was added; at
  the landed commit both are used by OTHER tasks' code: T47's long-run exemption (pass.rs:714, `lane_works(p, &clone,
  entry.get("pid")...)`) and T21's Stop rule (pool_idle_hooks.rs:160, `pass::waits_on_lane`); T20's `l7r-gate lane wait` takes no
  flags "to match the argv T12's watchdog looks for" (T20 Decision 5). The behavior changed is an exemption TIGHTENED (an EDGE in
  kind); the interface reach is the signature and the new matcher.
  LINES: code about +45 / -7 standing (r1 wrote +34 - `lane_wait_in`, `page_session_of` - of which r2 deleted about 20 and wrote
  +42: `descends`); tests about +75 / -23. 
  HUNK: stall_watchdog_hooks/pass.rs `lane_works`: before `cmdlines(p).iter().any(|argv| runs_lane(argv, &common))`; after r1
  `runner && lane_wait_in(p, clone) && !page_session_of(clone, sid)`; landed (r2) `runs_lane(..) && <a `l7r-gate lane wait` with
  cwd in the clone> && descends(p, d, session)` - the wait must descend from the judged session's registry pid.
3. DEPENDENTS: fixed before hand-in (everything of 11-27 landed in one `make land`, b795423e46, 11-28 01:03 UTC). Built on the
  fixed form before that landing: T47 + T21 (one builder a04ce27919fea8f1a, commit 349a5337f7 23:37) and T20 (closing half 22:29-
  22:40, the wait's argv). LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: yes, small - T47: its call `lane_works(p, &clone)` would carry
  the same clone-wide exemption into the long-run warning, so the fix changes that call and its test (one line and a fixture; a
  compile fix, not its own design). T21 and T20: no (the fix would write its matcher to whatever argv T20 had built; T21 would have
  had its own match).
4. EXPOSURE: LIVE code (a hook's pass, run for every session) but the CASE is DORMANT: it needs a second, stalled session claiming
  the coordinator's clone while the runner lives. LIKELIHOOD: rare, my judgment - no record of such a session on 11-27/28 that I
  found; the lane ran with one coordinator. Before T20 landed the round-0 form exempted the coordinator too, with no wait at all.
MINUTES (builder's clock, mine): r1 verdict 21:14:16 -> r2 dispatch 21:18:54 = 4.6; r2 verdict 21:20:52 -> r3 21:23:35 = 2.7.
CONFIDENCE: high on the hunk and the users (read at HEAD). Not established: whether T47's builder would in fact have copied the
  clone-wide form.

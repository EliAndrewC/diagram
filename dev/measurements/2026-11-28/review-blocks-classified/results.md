# What the BLOCKED plan reviews of 461 and 462 demanded, classified (2026-11-27 and 2026-11-28)

Read-only, from the record: the two `plan-review.json` files, every plan reviewer's transcript and its dispatching builder's
edits (the session's subagent transcripts), the landed commits and the done refs. No tracked file changed, nothing built or run.
Working files: `/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/rbc/` (`dig.py`, `show.py`, `revs.txt`,
`dig/` one digest a blocked round, `out/` one record an episode, `RUBRIC.md`).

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

## 461-T20

EPISODE: 461 T20 - phase 2's coordinator wake-up: `make lane-wait` (wake.rs), the mark, the runner-dead line
ROUNDS: 11-27 22:29-22:31 UTC a8302a9b4d15dcd36 NOT-REVIEWABLE (a figure without its label; no round); r2 22:31-22:34
  a4e9ea3dea2696268 BLOCKED; r3 22:34-22:36 ac3c45de693b35f12 BLOCKED (same decision, the builder's first answer - an ordering
  argument in prose - refused); r4 22:38-22:40 a0aff01ccfc25b7f4 CLEAR. Dispatched by a360b8465cd8b6dd0 "Closing half: 461 T20
  make lane-wait". Code BUILT at round 1.
1. RULED: "two wakes for one red run until T15" left on purpose - "a wake FR-005 does not list ... a known defect being left";
  the builder's first answer ("No real batch meets it: T15 lands before T23") "depends on an order of landing that the block
  states but does not show". WRONG OUTCOME: the coordinator woken twice for one red batch (each wake 540k-966k tokens by the
  section's figure) while T14's red stand-in stood.
2. CLASS: EDGE (one predicate inside wake::dead; its signature and the log format unchanged). LINES: code about 9 (17 with the doc
  comment) / tests +31. First answer (r2 -> r3) was PROSE-ONLY, 3 plan edits.
  HUNK: rust/gate/crates/lane/src/wake.rs `dead()`: `told = ... l["event"]=="owed" && l["why"]==DEAD` -> `... && (l["why"]==DEAD
  || l["batch"]==open.id.as_str())`.
  AS LANDED IT DOES NOT STAND IN THAT FORM: T15's closing half, 41 minutes later (ada42fb1a4, 23:21), rewrote the predicate to
  `(l["batch"]==open.id && l[STOPPED]==true)` and added a `stopped` field to the runner's owed line, with the reason in the doc:
  "since T15 a red attempt's ejection owes its line and the runner goes on ..., so a runner killed after it left an open batch no
  line said" - T20's rule, written for the stand-in, had become a wrong outcome of its own (a death never told) once T15's red
  path existed.
3. DEPENDENTS: fixed before hand-in (landed in b795423e46, 11-28 01:03). In flight on the same function: T15's closing half
  (a6a1062282969d57b, 22:5x-23:21), which had to REDO the block's rule (wake.rs 18 lines, tests 37, a new log field). T56/T64
  (f1d63b5a53, 00:36) also edits `dead`'s neighborhood (waiting hand-ins). LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no - the other
  way round: with a later review T15 would already have replaced the stand-in (the builder's own argument), the double wake for a
  RED would be gone, and T15's `stopped` rule covers the stops that remain; the EARLY block made T15 change T20's rule.
4. EXPOSURE: LIVE path (the coordinator's own wait) but the case never occurred: it needed a red batch through the lane between
  T20 and T15 reaching a shared branch, and both landed in the same `make land` (01:03); the first real batches are 11-28 (T23).
  LIKELIHOOD: did not occur and could not on main; on a shared branch with T20 ahead of T15 by 41 minutes, rare (my judgment).
MINUTES (builder's clock, mine): r2 verdict 22:34:08 -> r3 dispatch 22:34:29 = 0.4; r3 verdict 22:36:47 -> r4 22:38:12 = 1.4.
CONFIDENCE: high (both diffs read).

## 461-T15

EPISODE: 461 T15 - phase 2's red path: a red batch attributed from the gate's record, ejection as repair entries
ROUNDS: r1 11-27 23:06-23:09 UTC aff6fcf7ec67cffbb BLOCKED; r2 23:14-23:18 aeddbec2a0eecf773 BLOCKED (a NEW case inside round
  1's fix); r3 23:20-23:21 a91196d6b644ff36e CLEAR. Dispatched by a6a1062282969d57b "Closing half: 461 T15 the red path". Code
  BUILT at round 1 (build half aa99c611ea, 22:26).
1. RULED: r1 - "a first-pass refusal that names no change ejects the whole batch as `unplaced` and files a repair entry for every
  task ... though none is at fault" (a hold, a lock, an owed claims round), against "ejects the failing change. The rest of the
  batch lands". r2 - "a first-pass row that names two changes of the batch stops the runner and ejects nothing".
  WRONG OUTCOME: r1 - the lane, on any `make land` refusal before the gate (another landing's lock, a task hold), ejecting every
  hand-in of the batch and the coordinator dispatching a repair builder per task with nothing to repair. r2 - a refusal naming two
  tasks stopping the whole lane with a false "naming no change" line.
2. CLASS: EDGE (cases added inside the lane's own red classification; `attribute::refusal`/`Refusal` are new, used only by
  runner/run.rs at that commit; lane.jsonl's events unchanged). Secondary: r2 re-shaped r1's own fix (`Red::first_pass` deleted,
  the `Refusal` enum in its place).
  LINES: code r1 about +30 (attribute.rs `first_pass` 8, run.rs the stop branch ~20); r2 about +60 / -12 (attribute.rs `Refusal` +
  `refusal()` 35, run.rs `unplaced: Vec<usize>` and its uses ~25); tests r1 +40, r2 +45.
  HUNK: runner/run.rs red handling: before - every non-zero exit but -1 -> `Verdict::Unplaced => vec![(todo.to_vec(), ..,
  "unplaced")]` (all ejected); r1 - `if refused && verdict == Verdict::Unplaced { ...the runner stopped, the batch open, nothing
  ejected...; return Err(line) }`; landed (r2) - `if let Refusal::Unnamed(rows) = &refused { stop }` and `Refusal::Named(named) =>
  named` ejected as one entry, the rest run again.
3. DEPENDENTS: fixed before hand-in (landed in b795423e46, 11-28 01:03). Built on `Refusal` afterwards (git log -S'Refusal::'):
  T24 the halving (fe64e2947d 03:30), T76/T26 (b73b7800f9 03:37), T109 (2d76f3893d 15:20), T101 (1aad9b90dd 18:38); T18/T19
  (23:53-23:55, in flight at the block) use the `stopped` line of the same commit. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: yes,
  T24 - small: its rewritten red handler (it deleted `unplaced: Vec<usize>` and kept `Refusal::Unnamed`) would need the refusal
  branch put in front of the halving, a few tens of lines in run.rs written against T24's code, not T24's design. T76 and T109 are
  not dependents that would change: they are DEFECT tasks that redid this very rule the next day (below).
4. EXPOSURE: LIVE (the lane's runner, on every batch whose first pass refuses). LIKELIHOOD: occurred - the case (a first-pass
  refusal) is on record twice on 2026-11-28: T76's why-line "batch 462-2's first pass refused on '### T278 (...)' ... yet the
  runner stopped with the batch open (461 T15's no-change rule) instead of ejecting T278's change", and T109's "batch 461-5's
  attempt 3 ... refused 461 T36 on 'held by T107 ...' and the lane ejected T36 as repair r7 (why red) where it should wait". Under
  the round-0 code both batches would have been ejected whole to repair builders. Note what those two lines also show: the rule
  the block forced was itself wrong on those cases and was reworked by T76 and again by T109 (arbiter fix ask:lane-T301, "a
  landing refusal is no change's red").
MINUTES (builder's clock, mine): r1 verdict 23:09:30 -> r2 dispatch 23:14:04 = 4.6; r2 verdict 23:18:00 -> r3 23:20:03 = 2.1.
CONFIDENCE: high on hunks (the two edit scripts read whole) and the occurrences (tasks-done.md lines); the T24 counterfactual is
  inference from its diff's Refusal lines.

## 461-T59-T60

> Reclassed by the assembling session: EDGE (the variant's readers are T60's own files).

EPISODE: 461 T59/T60 - T60: a build half's hand-in puts off the feature-close check; T59: the likeness test leaves out the lane's tree
ROUNDS: r1 11-27 23:22-23:25 UTC ac1239659ae536d1b BLOCKED (4 blocks, 9 decisions, 1 NOT LEGITIMATE, on T60); r2 23:28-23:29
  a6bdd1313bb1202bf CLEAR. Dispatched by abd219f51e28bef8f "Fix: 461 T60 and T59". Code BUILT at round 1.
1. RULED: "T60 also puts the close off for measurement hand-ins ... a measurement has no closing half that the block names", so
  such a hand-in "passes and the landing (`Pass::Landing`) refuses it". WRONG OUTCOME: a measurement task that is its feature's
  LAST open box hands in clean and is then refused at the landing (report.md, the close's ledger rows) - the lane ejects it and a
  second builder is sent, the cost T60 exists to remove for build halves (451 T537: 38 minutes).
2. CLASS: INTERFACE by the mechanical test, at its smallest: the pub enum `task::tick::refusal::Section` gained a variant
  (`Closing`), and `Section` is read outside the task crate by the land crate (land/hand_in.rs `section_of`, land/cheap.rs) - but
  both users are files T60 itself edits; no OTHER task's code read it then. In kind it is an EDGE (one kind of hand-in keeps a
  check). LINES: code about 8 (the variant, `ask.section != Section::Owed`, `section != Section::Closing`, `section_of`'s arm) plus
  ~12 doc lines / tests about +15 / -14.
  HUNK: task/src/tick.rs `if section == Section::Owed {` (ask the close) -> `if section != Section::Closing {`; land/hand_in.rs
  `"build-half" | "measurement" => Section::Later` -> build-half `Closing`, measurement `Later`.
3. DEPENDENTS: fixed before hand-in (9566e1b51a 23:29; landed in b795423e46 01:03). Built on it: T75/T27 (285f406d37, 11-28
  03:26) REMOVED `Section::Later` altogether ("a measurement writes and has reviewed its plan section before it hands in"), leaving
  `Closing`/`Owed`. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no - and four hours later the finding was moot: once T75 made a
  measurement's hand-in `Owed`, a measurement's close is asked at hand-in whatever T60 had said.
4. EXPOSURE: LIVE path (`make builder-done`, every hand-in) but the case DORMANT: a measurement as a feature's last open box.
  LIKELIHOOD: rare in a day, my judgment (461 and 462 each had tens of open boxes throughout; a measurement closes a feature at
  most once). The neighboring case did occur - hand_in.rs's doc: "462 T278's batch stopped at the tick on its stub (2026-11-28)" -
  but that is T44's put-off of the SECTION, which this block did not touch.
MINUTES (builder's clock, mine): verdict 23:25:51 -> r2 dispatch 23:28:07 = 2.3.
CONFIDENCE: high on the hunk; cheap.rs's use of Section read from grep only.

## 461-T68

EPISODE: 461 T68 - the plan review bundle reads a task's decision ("451 T274's D3") from that task's section, not the plan's top-level D<k>
ROUNDS: r1 2026-11-28T00:19:53Z..00:23:26Z reviewer a938f00e07bb58a94 BLOCKED (2 changed blocks; the section review beside it was not blocked);
  r2 dispatched 00:29:05Z, CLEAR (JSON row 65). Dispatched by builder ad6e28fe06678c2cc ("Fix: 461 T68 plan bundle cites another feature's
  decisions", whole task). Code stood BUILT at round 1 (bundle.rs 1,028 lines, tests green). Landed fd37dc1014 (2026-11-28T00:31Z), ticked b795423e46.
1. RULED: Decision 2 left an UNNUMBERED `T<n>'s D<k>` as it was - "In an unlabeled section, it is still read as the plan's top-level `D<k>` ...
  the exact failure T68 was filed for"; in a labeled section "still dropped without a word".
  WRONG OUTCOME: a plan reviewer (spec-fidelity, on the bundle `make decide` / `make plan-delta` writes) is handed the plan's top-level D2 as
  the text of "T61's D2", or no text at all, and rules on the wrong words; the builder who ran decide meets the mis-ruled verdict.
2. CLASS: EDGE (one more citation form read by the task's own reader). Secondaries: an internal signature change
  (`pub(super) fn owners_of` -> returns `Vec<(Vec<String>, BTreeSet<String>)>`, `cited_text`'s `owners` argument the same type), all inside
  `plan/bundle{.rs,/cited.rs,/section.rs}` - the task's own files; no user outside them (`grep owners_of|cited_text(`: bundle.rs only).
  The move of the reader into `bundle/cited.rs` in the same window was the file-scale bar's (1,028 lines) and the advisor's, NOT the block's.
  LINES: code about 45 changed (cited.rs ~12, section.rs ~25, bundle.rs ~3), tests about 15 (two assertions restated, expectations of two tests).
  HUNK (bundle/cited.rs, `named`, the NAMED closure):
    before:  let is_own = OWN_NAMES.contains(&word.as_str()) || IDS.is_match(&c[2]).unwrap_or(false) || is_task(&word);
    after:   if is_task(&word) { // a task's decision is its section's in this feature's plans, its requirement the spec's (461 T68)
                 return n.claim(own_no, own_no, Some(&c[2]), &c[3]); }
             let is_own = OWN_NAMES.contains(&word.as_str()) || IDS.is_match(&c[2]).unwrap_or(false);
  and section.rs: `!SECTION_NAMES.contains(&word.as_str()) && !is_task(&word)` -> `!SECTION_NAMES.contains(&word.as_str())`.
3. DEPENDENTS: fixed BEFORE hand-in (fix 00:23-00:29Z, commit 00:31Z). In flight at the block: T22, T67 (neither in these files). Built on it
  after: T69 46ae95dd6e (00:48Z; cited.rs +47, new cited/forms.rs), T70 c2b05618ac, T71 d28a49d733 / 4d2be0b56e, 462 T543 82e95267d1 - all in
  bundle.rs / bundle/. T69's diff uses none of `is_task`, `owners_of`, `own_defined`, `n.claim` (grep of its hunks: none).
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap (a textual merge in cited.rs at most): T69, T70, T71, 462 T543.
4. EXPOSURE: LIVE - the bundle is built by `make decide` and `make plan-delta`, which every builder runs before every plan review.
  LIKELIHOOD: occurred - the reviewer cites the form in the block under review ("The block uses this form itself: checklist item 12 says
  'T61's D2'"); the task's why-line is the same misreading met by a real review ("the plan review bundle read '451 T274's D3'...").
MINUTES: r1 BLOCKED 00:23:26Z -> r2 dispatch 00:29:05Z = 5.7 min (holds the file-scale split, which the block did not ask).
CONFIDENCE: high on class and dependents (hunks read in the builder's transcript; edits were made through python heredocs, read whole with
  show.py). Not established: how many real sections cite the unnumbered form.

## 461-T24

EPISODE: 461 T24 - the lane's halving: a red the record cannot place is halved, only the bad change ejected
ROUNDS: r1 2026-11-28T03:18:34Z..03:22:04Z reviewer aa07bed2bc99592f9 BLOCKED; r2 dispatched 03:26:20Z, CLEAR (JSON row 79). Dispatched by
  builder a550e8591189795ba ("Fix: 461 T24 the lane's halving", whole task). Code BUILT at round 1 (crate tests green). Committed fe64e2947d
  03:30Z, coverage follow-up 9efdb75b83 05:09Z, ticked bdfc50a764 05:20Z.
1. RULED: Decision 7 kept T15's rule for a first-pass refusal whose rows name several changes - "every named change is ejected as one
  `unplaced` entry, with no halving" - "Innocent changes get ejected. The block's own item 12 names that outcome as the defect T24 exists to
  fix." (7c, a row naming no change, shut out of the halving: answered in PROSE, the T15 ruling kept with its reason.)
  WRONG OUTCOME: a builder whose change was merely NAMED in a shared first-pass row (`T13, T14: owe their claims round`) has it ejected to a
  repair entry beside the guilty one; the coordinator gets a repair with nothing to repair.
2. CLASS: EDGE (one case re-routed into the task's own halving). Secondary: PROSE (7c). Internal only: the private `Redden` struct lost its
  `unplaced` and `halve` fields and `eject()` (pub(super), run/eject.rs) gained a `placed` argument - no user outside `lane/src/runner/run*`.
  The repairs.jsonl format did not change (`why` `unplaced` still exists for other reds; this case now ends `red` after its own run).
  LINES: code about 25 (run.rs ~20, eject.rs ~3), tests about 35 (one test replaced, the stand-in Makefile's `refuse-<task>` line).
  HUNK (lane/src/runner/run.rs, the red's handling):
    before:  if out.verdict == Verdict::Unplaced && out.halve { ...Halving::new(...) ; return Ok(()) }
             let ejected = eject(l, id, tree, todo, &out)?;          // a multi-name refusal fell through: all named ejected `unplaced`
    after:   let Verdict::Placed(placed) = &out.verdict else { ...Halving::new(...) ; return Ok(()) };
             let ejected = eject(l, id, tree, todo, &out, placed)?;
3. DEPENDENTS: fixed BEFORE hand-in (commit 03:30Z, 4 min after r2's dispatch). In flight at the block: T76/T26 (b73b7800f9, 03:37Z: attribute.rs,
  batch.rs, land.rs, repairs.rs - not run.rs; its hunks name none of `unplaced`/`halve`/`Redden`/`eject(`), T75/T27, T40/T28. Built on it
  after: T25 8c86c117dc (05:45Z, "rebuilt on T24's halving": run.rs +134, eject.rs +65 - its hunks import `Redden` but use neither removed
  field nor `eject(`'s arguments), T77/T79 (rebuilt on T24), T78 (narrowing to the named candidates), T84.
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap: T25, T77/T79, T78 (run.rs, eject.rs). Separate fact: T25 and T77/T79 were each
  rebuilt whole on T24 - because of T24's landing, not of this block.
4. EXPOSURE: LIVE - the lane's runner, the session's own landing process.
  LIKELIHOOD: the FORM occurred the same day - repairs.jsonl r20 and r21, 2026-11-28T17:14:24Z, units "T77, T79, T124: tick: refused - the
  round arbiter's tooling fix is open" (one first-pass row naming several changes). In that instance every named change WAS refused, so the
  unfixed rule would have filed one entry for two changes, not ejected an innocent; an innocent-ejecting instance: plausible, my judgment.
MINUTES: r1 BLOCKED 03:22:04Z -> r2 dispatch 03:26:20Z = 4.3 min.
CONFIDENCE: high on class; the first edit was a python heredoc cut at 4,000 characters in the transcript view - the fields' removal and the
  new branch are read from it, the whole of its tail is not. WHAT STANDS NOW: the fix landed with T24 (fe64e2947d) but its behavior was
  replaced later the same day - at HEAD the test is `a_first_pass_row_naming_two_changes_routes_each_as_a_refusal_and_the_rest_lands`
  (run/tests.rs:590) and r20/r21 carry `why` `refusal`: a later task routes each named change as its own refusal entry, no halving. So the
  block's code change lived about half a day before a later task redid the case.

## 461-T79

EPISODE: 461 T79 - a change whose every task origin/main already ticks is read landed (the 462 T278 case); a repair entry so answered closes
ROUNDS: r1 2026-11-28T04:25:07Z..04:28:18Z reviewer a9ff705328a01618a BLOCKED; r2 04:32:17Z aba5944622225f9a5 CLEAR. Dispatched by builder
  a5be97c0d860b5634 ("Fix: 461 T77 and T79, superseded and ticked changes"). Code BUILT at round 1. WHAT BECAME OF IT: that build never
  landed as handed in - T24 landed first; builder a275cfe0770d113e9 rebuilt T77/T79 on T24 (05:24-05:52Z; its T79 section CLEAR 05:38Z, a
  round 2 CLEAR 05:46Z), then repair r5 (hanging tests, 11:34Z) and repair r11 (carry conflict, 16:21Z; section CLEAR 16:30Z). Landed
  616ccc8861 2026-11-28T17:43Z, ticked 74aa49a1d6 18:10Z. Both of the block's fixes stand at HEAD: `rust/guard/shared/src/builder_queue/
  repairs.rs:411` `if e["why"] != "arbiter" && !tasks.is_empty()`, and `lane/src/runner/run.rs:200` "A HAND-IN READ LANDED WITH NO BATCH
  (461 T79's plan review)".
1. RULED: rule 4 ("an entry whose every task origin/main ticks closes") also reached `why`=`arbiter` entries - "Closing the entry would
  mark a ruled repair as complete when it was not." And, flagged "not verified (D4)": a lone ticked hand-in whose done ref stands is read
  as waiting by the Stop rule - "that hold has no end and is a defect, not a cost" (the builder confirmed it by reading `holds_at`).
  WRONG OUTCOME: (a) the coordinator and every free builder stop being offered an arbiter's process-fault repair once its task is ticked,
  the repair undone; (b) the coordinating session is held at every Stop by a hand-in no batch will ever take.
2. CLASS: EDGE (two cases inside the task's own rule; nothing that calls it changed - `open()`'s signature and the repairs.jsonl format the same).
  LINES: code about 14 (repairs.rs: one condition, ~4 net; run.rs: +6, the done ref's deletion), tests about 20, doc comments ~6.
  HUNK (builder_queue/repairs.rs, rule 4):
    before:  if !tasks.is_empty() && tasks.iter().all(|t| ...archived(text, t)) { continue; }
    after:   if e["why"] != "arbiter" && !tasks.is_empty() { ... if tasks.iter().all(|t| ...archived(text, t)) { continue; } }
  HUNK (lane/src/runner/run.rs, `step`): added
    for (name, sha) in named.iter().filter(|(_, s)| on_main.contains(s)) { let _ = git(l.common, &["update-ref", "-d", name, sha]); }
3. DEPENDENTS: fixed BEFORE hand-in. In flight at the block: T81 (build half), T84, 462 T321 - none in these two functions. Between the
  block and the landing 13 hours later: T76/T26 (repairs.rs), T25 and T24 (run.rs), T95/T96 6738d0ad04 (repairs.rs: `integrate_read`,
  not rule 4), T82/T94. None reads rule 4's arbiter exclusion or the done ref's deletion.
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap: T24, T25, T76/T26, T95/T96, T78, T109, T113 (the task itself was re-merged
  onto them three times - by landings, not by this block).
4. EXPOSURE: LIVE - (a) `builder_queue::repairs::open` is read at every Stop and by every builder's `make builder-next`; (b) the Stop rule
  (`lane_wake`) is the coordinator's own hook.
  LIKELIHOOD: (a) the precondition occurred the same day - repairs.jsonl r14, 2026-11-28T15:00:39Z, `why` `arbiter`, units "process-fault:
  The repair builder first writes T301's and T374's missing ledger rows ..."; its tasks were ticked on main at 17:12Z (630074a137). Whether
  that tick came with the process repair done (then no wrong outcome in this instance) the record does not say. (b) the task's own case
  (a task ticked under another commit: 462 T278's repair r2, its why-line) occurred once; a hold from it: plausible, my judgment.
MINUTES: r1 BLOCKED 04:28:18Z -> r2 dispatch 04:32:17Z = 4.0 min (checks started in the background at 04:31:40Z, not waited on).
CONFIDENCE: high (Edit calls read whole). Not established: whether r14 would in fact have closed early under the unfixed rule.

## 461-T81

EPISODE: 461 T81 - the builders' scheduling policy record and its one reader (`builder_queue::policy::ranked`), `make task-add BUGFIX=1`
ROUNDS (all dispatched by builder af8397d036cbf798d, "Closing half: 461 T81 the scheduling policy"; code BUILT by the build half before):
  r1a 2026-11-28T04:47:14Z..04:50:26Z a9e445a1d166378af section BLOCKED (Decision 8b);
  r1b 04:47:16Z..04:51:21Z adce330a0adf7f27d plan-delta blocks BLOCKED (the SAME Decision 8b - one finding, two records);
  r2  04:54:10Z..04:58:18Z ad36c6d05cb210a8b section BLOCKED (a NEW item: the coverage exit); blocks r2 aa7043e CLEAR 04:54Z;
  r3  dispatched 04:59:28Z, CLEAR (JSON rows 93-94). Landed b596ee0c4a 05:02Z, ticked 7a17fda0c5 06:17Z.
SUB-ENTRY A (r1a + r1b):
1. RULED: "an unlisted `[bugfix]` task of a `share` feature" is not named, against the GM's "performance fixes and process-based bugfixes
  get priority over everything else regardless of what feature they are attached to"; "It hits the common case: ... `make task-add
  BUGFIX=1` only add[s] the tag ... a freshly filed bugfix starts out unlisted".
  WRONG OUTCOME: a free builder (through the handout paths T82 wires) is given an ordinary task of an `all` feature ahead of a freshly
  filed process bugfix; the session must remember to queue each bugfix by hand.
2. CLASS: EDGE (a second class walked by the same walk). Secondaries: additive API - `pub fn open_bugfix` (set_down_hooks.rs), a
  `pub bugfixes: BTreeSet<String>` field on the policy's read struct; both used only in policy.rs and set_down_hooks.rs (the task's own
  files; `grep -rn 'bugfixes\|open_bugfix' rust` at HEAD: those two files alone). `ranked`'s signature unchanged; its output names more tasks.
  LINES: code about 55 (set_down_hooks.rs ~35: `open_performance` split into `open_where(.., perf: bool)`; policy.rs ~22), tests about 30.
  HUNK (builder_queue/policy.rs):
    before:  if quiet || !(forward(&key) || perf.contains(&format!("{key} {id}"))) {
    after:   let classed = |t: &String| perf.contains(t) || g.bugfixes.contains(t);
             ... if quiet || !(forward(&key) || classed(&format!("{key} {id}"))) {
    with     bugfixes: crate::guards::set_down_hooks::open_bugfix(clone, &common, &prefer_dir).unwrap_or_default()...
3. DEPENDENTS: fixed BEFORE hand-in. In flight at the block: 462 T562 (a measurement). Built on it after: T82/T94 (builders from 06:5xZ,
  landed 987a82222c 17:41Z: the first code to CALL `ranked`), T104 (set-down and task-start onto the policy), T105 d1c3c6333b. They call
  `ranked` and read its `work` list; the fix changed neither the signature nor the element type.
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no (at most a test of T82's that pins a ranked list on a fixture holding an unlisted bugfix
  would move - not looked for). File overlap: T82/T94, T105 (policy.rs).
4. EXPOSURE: DORMANT at T81's own landing - "T81 wires no handout path ... until then nothing reads the ranking" (the reviewer); LIVE
  from T82's landing (17:41Z), on every handout. LIKELIHOOD once live: every bugfix filed with `BUGFIX=1` and not queued - the common
  case by the reviewer's account; plausible-to-daily, my judgment (no line of the record shows a bugfix passed over).
SUB-ENTRY B (r2, new):
1. RULED: checklist items 6 and 9 made `l7r-gate rust cover` the builder's exit - "It brings back the closing-step coverage the GM
  questioned, which was reversed on 2026-11-26". WRONG OUTCOME: no runtime one - a process narrowing (builder minutes on coverage at
  the exit, against SC-002). A difference in the plan's words.
2. CLASS: PROSE-ONLY (two clauses struck from plan.md by one perl call; the only code edit in the window is a comment moved for the
  formatter). LINES: 0. Note: the builder still ran `l7r-gate rust cover` in the background at 04:59:27Z after striking the clause.
3. DEPENDENTS: none. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no.
4. EXPOSURE: NONE.
EPISODE CLASS (widest): EDGE.
MINUTES: r1a BLOCKED 04:50:26Z (r1b 04:51:21Z) -> r2 dispatch 04:54:07Z = 3.7 min (2.8 from r1b); r2 BLOCKED 04:58:18Z -> r3 dispatch
  04:59:28Z = 1.2 min.
CONFIDENCE: high on class (Edit calls read whole; one perl edit's tail cut in the view). Not established: whether any T82 test would move.

## 461-T25

EPISODE: 461 T25 - a carry conflict becomes a repair entry (kind `integrate`), the batch going on - rebuilt on T24's halving
ROUNDS: r1 2026-11-28T05:36:15Z..05:39:49Z reviewer a54b1b86b0d41759c BLOCKED; r2 dispatched 05:43:21Z, CLEAR (JSON row 88). Dispatched by
  builder a3cd319959075a7bd ("Fix: 461 T25 rebuilt on top of T24"). Code BUILT at round 1 (31 of 31). Landed 8c86c117dc 05:45Z, ticked
  3d10ce1e4c 05:48Z. (An earlier multi-task block review holding T25, JSON row 86, was CLEAR.)
1. RULED: Decision 4's second case - "a carry whose verified end failed" stops the runner with the batch open - "each `make carry
  COMMIT=` carries exactly one change, so a carry that ran and failed does point at that change ... Every later `make lane-start`
  carries the same change again and stops again."
  WRONG OUTCOME: the lane wedges - the coordinator restarts it and it stops on the same change each time; every other builder's change
  in that batch never lands until someone removes the change by hand.
2. CLASS: INTERFACE (narrow, additive): the fix adds a new VALUE to a file format - a repairs.jsonl entry of kind `integrate` with `why`
  `carry` and `units` = the carry's own stop lines (data-model.md's "A repair entry" row and CLAUDE.md changed with it) - and code outside
  the task's files reads that field at HEAD: `rust/gate/crates/task/src/builder_brief.rs:299` (`match r.why.as_str() { "push" => ..,
  "conflict" => .., _ => "carry failed" }`) and `rust/guard/shared/src/builder_queue/repairs.rs:196` (`if self.why != "conflict" ||
  self.units.is_empty() { return log; }`), both T95's. Also a new `pub const CARRY_REFUSED` (used in run.rs alone). The mechanism
  itself is EDGE-sized: one condition narrowed and the existing `conflicted()` eject path reused.
  LINES: code about 40 (run.rs ~18, eject.rs ~22: the `(why, units)` pick and `stop_lines`), tests about 45 (conflict.rs -8/+41, the
  stand-in Makefile), docs (data-model.md, rust/gate/CLAUDE.md) apart.
  HUNK (lane/src/runner/run.rs, the carry loop):
    before:  if conflict.is_empty() { l.append("carry", ..)?; return Err(format!("lane: batch {id}: the carry of {} stopped (exit {code})
             with no conflicting path - the batch stays open ...")); }
    after:   if conflict.is_empty() && (code == -1 || output.contains(CARRY_REFUSED)) { ...the same stop, "on the lane's own tree" }
             conflicted(l, id, tree, h, &conflict, &output)?;       // any other failed carry is ejected
  HUNK (run/eject.rs, `conflicted`): let (why, units) = if conflict.is_empty() { ("carry", stop_lines(output)) } else { ("conflict", conflict.to_vec()) };
3. DEPENDENTS: fixed BEFORE hand-in (commit 05:45Z). In flight at the block: T77/T79 rebuilt on T24 (run.rs), T93/T86, 462 T562. Built on
  it after: T95/T96 (builder af5e860e1e39c92c0 from about 06:30Z; landed 6738d0ad04 14:40Z) - T95's task line reads "a repair entry of
  kind integrate (why push, T19; why conflict, T25)", its review notes "a one-change entry (`conflict` or `carry`, from T25)", and its
  tests build a `why: "carry"` entry.
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: yes, T95 - a few lines, not a design: with T25 unfixed there is no `carry` entry, so T95's
  brief line and `integrate_read` would have been written for `push` and `conflict` alone; the later fix would owe T95 the fall-through
  arm (`_ => "carry failed"`), the `why != "conflict"` guard that keeps stop lines from being listed as conflicting files, and one test.
  (As built, both are a default arm, so a T95 written with a catch-all would need nothing: the "yes" is the conservative reading.)
  File overlap: T77/T79, T78, T109, T113 (run.rs, eject.rs).
4. EXPOSURE: LIVE - the lane's runner. LIKELIHOOD: rare on this record - of the 28 entries of `.git/l7r-lane/repairs.jsonl` through HEAD,
  8 are `integrate`/`conflict` and NONE is `why` `carry` (counted 2026-11-28, a script over the file): a carry that fails with no
  conflicting path did not occur in the two days. When it does, the unfixed code stops every landing until a hand fix.
MINUTES: r1 BLOCKED 05:39:49Z -> r2 dispatch 05:43:21Z = 3.5 min.
CONFIDENCE: high on the hunk (Edit calls read whole; eject.rs's edit was a python heredoc, read whole). The INTERFACE call is the
  mechanical rule's; the parent should re-read it - the format gained a value, no existing value changed.

## 462-T562

EPISODE: 462 T562 - IO contention measured: who writes, what the stall costs, the levers priced (a MEASURE task; no source change)
ROUNDS: r1 2026-11-28T05:39:00Z..05:41:38Z reviewer a643cb9c86d3e5101 section BLOCKED; then the plan-delta blocks review dispatched
  05:42:25Z (a6258602993ae2132) returned NOT-REVIEWABLE at 05:45Z (a figure with no label - no verdict recorded, not a block); r3
  ad3a6ad4a7d67dd4a 05:53Z CLEAR; the section's second round CLEAR (JSON 462 row 14). Dispatched by builder afb9570e4978d6030
  ("Measure: 462 T562 IO contention"). NO CODE stood at round 1 or after: a measurement record and a plan section.
  Landed 741e407f10 / a9ea37bc79 05:54Z (carried twice; f6824a86a0 removed the duplicate filing), ticked 67a32d6494 11:41Z.
1. RULED: D6 closed lever C (a tmpfs for cargo's small files) as "rejected" on "it removes no forced commit", a premise that "carries no
  measurement" - "the GM asked about this lever himself ... The session closes it ... itself, while B and G, also host-level, go to him."
  WRONG OUTCOME: no runtime one. The GM's own question would have been answered "rejected" in the record on an unmeasured ground and not
  put to him - a decision taken from him, not a defect in code.
2. CLASS: PROSE-ONLY (one line of plan.md and two passages of `dev/measurements/2026-11-28/t562-io-contention/results.md` restated: lever C
  listed for the GM beside B and G, its effect on time said to be unmeasured). LINES: 0 code, 0 tests.
  HUNK (plan.md): "... so it fits, but it removes no forced commit: rejected." -> "... so it fits ...; its effect on time and on the
  forced commits is NOT measured (no tracing of fsync callers): host-level, for the GM beside B and G, with that said."
3. DEPENDENTS: none built on it (T563, the fixtures' fsync trial, was filed from lever A, not C). LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no.
4. EXPOSURE: NONE (no code). The cost of a later review would be the GM reading a wrong "rejected" in the meantime.
MINUTES: r1 BLOCKED 05:41:38Z -> next dispatch 05:42:25Z = 0.8 min. (The NOT-REVIEWABLE return then cost 05:45Z -> 05:53Z, about 8 min,
  for a figure's label - not this block's.)
CONFIDENCE: high.

## 461-T95

EPISODE: 461 T95 (built with T96) - `make builder-brief` / `make builder-next` take a repair entry of kind `integrate`, its conflict left in the tree
ROUNDS: r1 2026-11-28T06:55:34Z..06:58:14Z reviewer a3685b668b6effea2 BLOCKED; r2 dispatched 07:03:40Z, CLEAR (JSON row 110). Dispatched by
  builder af5e860e1e39c92c0 ("Fix: 461 T95 and T96, repairs that can be briefed"). Code BUILT at round 1. Landed 6738d0ad04 14:40Z (after
  an `inferred` ejection, repair r9, 12:50Z), ticked b3d5083e2a 15:47Z.
1. RULED: Decision 3 - for a push entry of several changes the handout keeps the conflict only when the LAST change stops; if an earlier
  one conflicts "the handout is 'refused as before'. The entry is still offered READY, with a command that refuses ... it brings back
  the hand brief T95 exists to remove."
  WRONG OUTCOME: the coordinator, running `make builder-brief REPAIR=` on a twice-failed push of several changes whose earlier change
  conflicts, gets a refusal and writes that brief by hand.
2. CLASS: SCOPE-ONLY. The block was answered by its second offered route ("name the task that handles this case and record it under
  found-and-left"): `make task-add` filed T102 (06:58:33Z) and three plan.md edits restated Decision 3 and "Found and left?". No code
  changed for the block; the defect was LEFT and T102 is still OPEN at HEAD (tasks.md:92). (A probe of task-add filed T103 by mistake,
  withdrawn 06:59:32Z.) The code edits in the same window - `Env` moved to `builder_tree/env.rs`, the repair tests to
  `builder_done/tests/repairs.rs` - are the file-scale bar's (1,012 and 1,143 lines), not the block's.
  LINES: 0 code, 0 tests for the block (about 90 + 250 lines MOVED for file scale).
  HUNK: none in code. plan.md: "Only the last change's conflict is kept ... Label: the easier route" -> the same, with the earlier-change
  case named as left and "Filed as T102".
3. DEPENDENTS: none could be forced - nothing changed. In flight at the block: T94/T82 (build half), T78, 462 T547.
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no.
4. EXPOSURE: the left case is in code the coordinator runs (`make builder-brief REPAIR=`), DORMANT until a twice-failed push of several
  changes meets an earlier-change conflict. LIKELIHOOD: rare on this record - no entry of `why` `push` among the 28 of repairs.jsonl
  through HEAD (counted 2026-11-28). The review's position changes nothing here: the outcome landed unfixed either way, with a task.
MINUTES: r1 BLOCKED 06:58:14Z -> r2 dispatch 07:03:40Z = 5.4 min (holds the file-scale splits, the mistaken T103 and two refused `make decide`
  runs on a figure's label - most of it not the block's).
CONFIDENCE: high that no code answered the block (every action of the window read). plan.md edits read only at their heads.

## 462-T547

EPISODE: 462 T547 - `make decide` reads each plan record once a call, the spec lint each feature file once a lint ([perf])
ROUNDS: r1 2026-11-28T07:11:16Z..07:13:28Z reviewer a0cf567a4dcb0d031 BLOCKED (3 changed blocks); r2 a99e8aa9597757249 dispatched 07:13:42Z,
  CLEAR 07:14Z. Dispatched by builder a6e21d28aa1cb0171 ("Fix: 462 T547 a split archive's repeated reads"). Code BUILT at round 1.
  Landed 990de98319 16:07Z (after carry conflict repair r10), ticked 5ce40ecd4c 16:24Z.
1. RULED: decision T547-g - three passages make identical output the requirement ("say exactly what they said before", "constitution XIII
  (no known regressions: every output the same)", "before and after outputs are the same"); "Constitution XIII says the opposite ... The
  fix is to the wording only."
  WRONG OUTCOME: no wrong outcome: a wording. (The standard the GM removed on 2026-11-18, written back into a plan section.)
2. CLASS: PROSE-ONLY (one python call replacing three passages of plan.md). LINES: 0 code, 0 tests.
  HUNK (plan.md): "constitution XIII (no known regressions: every output the same)" -> "constitution XIII (no known regressions; a
  differing output is not one)"; the green exit "before and after outputs are the same" -> "decide and the spec lint still do their job".
3. DEPENDENTS: none. In flight: T82/T94's closing half (other files). LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no.
4. EXPOSURE: NONE.
MINUTES: r1 BLOCKED 07:13:28Z -> r2 dispatch 07:13:42Z = 0.2 min.
CONFIDENCE: high.

## 461-T104

EPISODE: 461 T104 - the set-down Stop's start-the-next and `make task-start` (single and bundle) onto the one scheduling policy
ROUNDS: r1 2026-11-28 12:40-12:47 UTC, reviewer aa7264c (4 changed blocks, T104 + T79's blank template), BLOCKED, dispatched by builder
  a4dac5b "Fix: 461 T104 set-down and task-start onto the policy"; r2 14:01-14:03, reviewer a915b40, CLEAR, dispatched by successor
  a150edd "Close: 461 T104 policy-wired set-down". Code was BUILT and green at round 1 (dispatched at builder minute 44).
  The JSON's TWO BLOCKED rows (#103, #104) are ONE round: the reviewer's final text says "I recorded it twice: the second record
  replaces the first after I revised Decision 6 and Decision 5's reasoning". No missed round.
1. RULED: two narrowings NOT LEGITIMATE - "Decision 3b: a mixed bundle takes one member's class" and "Decision 6: a read error
  passes the start silently". WRONG OUTCOME: (3b) a session or builder running `make task-start` on a bundle holding one class task and
  one no-class task starts the no-class task ahead of the policy's open class pick, unrefused and unrecorded ("any task bundled with a
  class task would get past the rule"); (6) with an unreadable start/set-down log, tasks.md or plan.md, `make task-start` passes with
  no check and the Stop names the feature's own box - the ordering rule silently off while the state is broken.
2. CLASS: EDGE (two cases added inside T104's own mechanism). Secondary: a signature change on two `pub` functions T104 itself had just
  introduced - `policy_pick` and `policy_departure`, `Option<Pick>` -> `Result<Option<Pick>, String>` - whose only callers are T104's
  own files (set_down_hooks.rs itself; `rust/gate/crates/task/src/task_start.rs:108`, checked at HEAD by grep: no other user), so not
  INTERFACE by the rubric. Also new: one refusal message and one record tag (`policy-unread`), a `{unread}` clause in the Stop's text.
  LINES: code about 45 (set_down_hooks.rs about 30 incl. doc comments, task_start.rs 12); tests about 40 (set_down_hooks/tests.rs,
  task_start/tests.rs, by perl/heredoc - rough). The successor made NO code edit: its 16.2 min were re-reading, the section's
  restatement (a python rewrite of plan.md), a coverage run queued behind a landing, decide and the round-2 dispatch.
  HUNK (set_down_hooks.rs, `policy_departure`): before - the bundle ranked as one `Work` and `-> Option<Pick>`; after -
    `let below = |(id, t)| { let w = Work { key: key.clone(), tasks: vec![id.clone()], ... }; let me = policy::rank(...); ... };`
    `Ok((!ours && asked.iter().any(below)).then(|| pick_of(git_dir, pick)))` and `first_class` now runs `open_performance(clone,
    git_dir, prefer)?` first. task_start.rs: `let Some(pick) = policy_departure(..) else { return Ok(None) }` -> a `match` whose
    `Err(e)` arm records `policy-unread` and returns "task-start: refused - the scheduling policy's pick cannot be read ({e}) ...
    SCHED_OK=...".
3. DEPENDENTS: fixed BEFORE hand-in (hand-in 14:03 UTC, landed c53d5856b6, ticked b3d5083e2a 15:47 UTC). In flight then, same area:
  461 T82/T94 (policy::asked/departs/handout; handed in, on the lane), T95/T96, T109, T110, T113. After landing, one commit touched
  T104's files: 987a82222c (T82,T94 repair r16, 17:41 UTC) - it only made `Lands` pub and added `waits_on` in set_down_hooks.rs; it
  calls neither `policy_pick` nor `policy_departure`. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap only: T82/T94.
  (The reviewer's aside - T82's brief asks a bundle as one piece the same way - was filed 13:35 UTC as a task, commit 51d9cd8ffe
  "T82's bundle departure asked member by member": a sibling fix in T82's own code, not a change forced on T82 by T104's fix.)
4. EXPOSURE: LIVE - `make task-start` and the Stop hook run in every session and builder. LIKELIHOOD: mixed bundle with an open
  class pick: plausible in a day (my judgment; bundles were started all day, no record line shows this exact case occurring);
  the read error: rare (my judgment). Consequence if met: an ordering departure, nothing corrupted.
MINUTES: 26.5 builder min (12:47:15 -> handoff 12:57:32 = 10.3 in a4dac5b, code fix green by 12:56; successor 13:45:26 -> round-2
  dispatch 14:01:31 = 16.1). Matches results.md 3(b).
CONFIDENCE: high on class and dependents (edits read whole; callers grepped at HEAD). Test line count rough.

## 461-T82

EPISODE: 461 T82 (with T94) - the scheduling policy on every handout path (builder-brief, the queue, pool-idle)
ROUNDS: earlier rounds of this section CLEAR (JSON rows #116-#118; 07:35 UTC blocks review abe932d CLEAR). The BLOCK: 2026-11-28
  14:39-14:42 UTC, reviewer a7ba5cf, dispatched by ad05676 "Repair r12: 461 T82/T94 coverage" - a coverage-only repair whose one
  "Repair" line in the section voided the verdict and owed a decide round (the arbiter calls it round 4). The reviewer "first recorded
  CLEAR with Decision 1 as a single ruling", then split it and re-recorded BLOCKED in the same tree. Code: BUILT, handed in, on the
  lane (ejected for coverage) - i.e. this is the one episode here where the block came AFTER the first hand-in.
1. RULED: "Decision 1's step 5 ... a queue's own order ... NOT LEGITIMATE": a `make builder-brief` that skips a ready entry ranked
  above it in its own queue's declared `#! order=queue` is "neither refused nor recorded as an escape", against SC-007. WRONG
  OUTCOME: the coordinator briefing a builder out of a queue's GM-set order is not stopped and leaves no record (SC-007's count
  would read clean while the order was departed from).
2. CLASS: SCOPE-ONLY. No code and no section change: the builder filed T118 (the finding) and T119 (T104 lands before T83) by
  `make task-add`, asked the round arbiter (ask:461-T82-r12-decide), whose ruling was ACCEPT ("text r12 did not touch and that rounds
  1 and 3 already cleared ... belongs to T118, not to this hand-in"), and handed in. LINES: 0 code, 0 tests. HUNK: none - tasks.md
  gained the T118 and T119 lines. T118 and T119 are both still OPEN at HEAD (`- [ ] T118`, `- [ ] T119`), so the outcome ruled
  wrong still stands in the landed code (987a82222c).
3. DEPENDENTS: nothing changed, so nothing could force a dependent. Built on T82 between its first hand-in (07:40 UTC) and the block
  (14:39): T104 (told to use T82's departure test; landed 14:03), T95/T96, T110, T113. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no.
  When T118 is built it adds a refusal path in builder_brief.rs / policy.rs; T104's start does not ask queue order (its Decision 1:
  only a class pick departs), so on the record it would not have to follow - not established further.
4. EXPOSURE: LIVE in kind (`make builder-brief` runs at every dispatch) and still unfixed. LIKELIHOOD: plausible (my judgment; the
  record I read shows no line of a brief departing from a declared queue order tonight).
MINUTES: 7.5 builder min, mine: verdict 14:42:20 -> hand-in rerun 14:49:47 (task-add 2.9 min, arbiter ask and a ~3 min wait on its
  ruling); no round 2 - ended by the arbiter's accept, hand-in 0d42f62add at 14:53.
CONFIDENCE: high. Note for the question asked: this block is evidence of a LATER review finding what three earlier CLEAR rounds on
  the same text passed (the arbiter: "rounds 1 and 3 already cleared, round 1 calling it the closest call"), and it cost no rework.

## 461-T125

EPISODE: 461 T125 - a gate red only in hook suites has them run again alone (the round arbiter's tooling fix on ask:lane-T82-T94)
ROUNDS: r1 2026-11-28 17:19-17:24 UTC, reviewer a1d6c2b, BLOCKED; r2 17:26 dispatch (a1bad1f), CLEAR (JSON row #115); both
  dispatched by builder a8496cc "Fix: 461 T125 hooks-only red re-run alone". Code BUILT and green (8 tests) at round 1.
1. RULED: "D3, 'once a batch' (NOT LEGITIMATE)": the arbiter's fix gives each hooks-only red one re-run, the plan gave only the
  batch's first one. WRONG OUTCOME: in one lane batch, a second hooks-only flaky red on new content (a halving's half, the rest
  after an ejection) "goes to FR-004 with no re-run, and a change is ejected and pinned for a flaky suite" - the builder whose
  change it was gets a repair entry for a defect that is not theirs. Two non-blocking items fixed in the same revision (the
  superseded D6 step 5 named; the stale-stamp path's reason stated).
2. CLASS: EDGE (the limit rule inside T125's own new module: once a batch -> once per content of the tree; the stale-stamp path
  read as hooks-only). Secondary: the task's own new `flaky` log line gained a field, `tree`; the only reader of it is flaky.rs
  itself (grep at HEAD: `"flaky"` appears outside it only in log.rs's list of event names), so not INTERFACE. The `RETRIES`
  constant removed (it was T125's own, new). LINES: code about 40 in `rust/gate/crates/lane/src/runner/run/flaky.rs` (plus about
  30 doc-comment lines), tests +2 (8 -> 10), one python heredoc rewrite.
  HUNK (flaky.rs module doc and `only_hooks`): before "a batch that has had its one retry -> no re-run" (`RETRIES: usize = 1` a
  batch); after "EVERY SUCH RED HAS ITS ONE RE-RUN, AND THE LOOP ENDS BY CONTENT ... on the tree a `flaky` line of the batch already
  names (`tree`, read from the log so a resumed batch counts its earlier one) ... A later hooks-only red of the batch on other
  content ... has its own re-run"; `only_hooks` also accepts `const STALE: &str = "the hooks stamp is stale"`.
3. DEPENDENTS: fixed BEFORE hand-in (landed 41171e8a90 17:32 UTC). In flight: T101 (same crate; its integrate builder aa39b93
  merged onto T125 and "fixed a compile break against T125", results.md 3(d)). After landing, flaky.rs was touched by T101
  (1aad9b90dd: `spec_of`, `features`, `change_of(tree, h, mixed)` - the feature naming, nothing of the retry rule or `tree`) and
  T120/T155 (f76ff22502, +5 lines). LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no - neither uses the retry rule, `RETRIES` or the
  `tree` field. File overlap only: T101, T120/T155. (T127, the status reading of `flaky`, was left unbuilt.)
4. EXPOSURE: LIVE - the lane's runner executes this on every red batch. LIKELIHOOD: the first-order case (a hooks-only flaky red)
  OCCURRED tonight - it is why the task exists (arbiter.jsonl ask:lane-T82-T94, commit 66e4556bec "a load-timed hook test, no defect
  in the change"). The blocked case is a SECOND such red on new content in the same batch: plausible on a loaded night, rarer
  than the first (my judgment; no record line shows it).
MINUTES: 2.4 builder min, mine (verdict 17:24:25 -> round-2 dispatch 17:26:51), one lint red inside it.
CONFIDENCE: high.

## 461-T101

> Reclassed by the assembling session: INTERNAL-REDO (the format's one reader changed in the same fix).

EPISODE: 461 T101 - a lane batch is every waiting hand-in whatever its feature, landed by one `make land` over several features
ROUNDS: r1 2026-11-28 17:22-17:25 UTC, reviewer ac8e75f, BLOCKED; r2 dispatched 17:33:43, CLEAR (JSON row #145); both by builder
  af98b11 "Close: 461 T101 paperwork and hand-in" (the third of five builders). Code BUILT at round 1 (build a715c57, land half
  a874895).
1. RULED: "decision (6), 'the push names one group'" NOT LEGITIMATE: in a mixed batch a second feature's group that also rests on
  the ready ruling "becomes a hold row and is left waiting"; "It stalls the lane ... the runner stops after a batch that leaves a
  held change waiting, until someone runs `make lane-start`. Half of the 16 replayed batches (8) were of two features". WRONG
  OUTCOME: the lane itself, landing a two-feature batch where both groups land beside a started task, leaves one completed change
  out and (T123's remainder) stops until the coordinator restarts it.
2. CLASS: INTERFACE (additive, backward-compatible) - BORDERLINE with INTERNAL-REDO; the parent should re-read. What changed
  outside the land crate: the FORMAT of the environment variable `L7R_LAND_READY` (plain task ids -> plain ids for the primary
  group plus `<feature dir name>:<task>` tokens for each other group), and its READER, the pre-existing shared guard
  `rust/guard/shared/src/speckit.rs` `holding_for` (the push's and the CI merge's hold), edited in the same fix under a guard-edit.
  A one-feature landing's value is unchanged. Inside the land crate the second-group mechanism was redone: `hold(&self, g, rests)`
  -> `hold(&self, g)`, `export_ready(d, tasks)` -> `export_ready(groups, primary)`, `ready: Cell<bool>` -> `RefCell<Vec<PathBuf>>`
  (all `pub(super)`/private). LINES: code about 45 (ready.rs ~35, land.rs 6, cheap.rs 11, ticks.rs 3, speckit.rs ~10; minus
  overlap, plus ~15 doc lines in groups.rs), tests about 35 (speckit/tests.rs, land/tests/mixed.rs, ready/tests.rs); also
  rust/gate/CLAUDE.md and contracts/lane-cli.md one line each.
  HUNK (ready.rs `hold`): before `if let Some(other) = rests.filter(|_| why.is_empty()) { why.push("... the push names one
  feature's ruling (461 T101) - {named} land in the next landing") }`; after - removed, `self.ready.borrow_mut().push(g.d.clone())`.
  (speckit.rs `holding_for`): `if named && !ticked.is_empty() && ticked.iter().all(|t| ready.contains(t))` -> the same
  `|| ready.iter().any(|t| t.starts_with(&format!("{name}:")))`.
3. DEPENDENTS: fixed BEFORE hand-in (hand-in 18:15 UTC by aa39b93; landed 1aad9b90dd 18:38 UTC after an integrate and a re-apply
  builder, both of which carried the already-fixed code). In flight at the block: T125 (lane crate), T77/T79, T126 (design), T129.
  Built on T101's files after it landed: T120/T155 (lane runner), T130 (tiers), T152/T153 (runner). Readers of `L7R_LAND_READY`
  at HEAD: speckit.rs only (grep); nothing else calls `hold`/`export_ready`. `lane/src/attribute.rs` (T109) reads `held by` rows,
  which the fix made fewer, not different. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap only: T125, T120/T155, T130.
  What a later review WOULD have cost here is not a dependent but T101's own second trip through the lane (it was ejected twice
  and took two repair builders, results.md 3(d)).
4. EXPOSURE: LIVE - the lane's own landing; the defect bites the session's landings before any later review. LIKELIHOOD: mixed
  batches are common (8 of 16 replayed, the reviewer's figure from the section); the blocked case also needs BOTH groups to rest
  on the ready ruling (each landing beside another started task) - plausible in a day with several builders running (my
  judgment; no record line shows it occurring, since the code never landed unfixed).
MINUTES: 7.9 builder min (verdict 17:25:45 -> round-2 dispatch 17:33:43); matches results.md 3(b).
CONFIDENCE: high on the edits; the INTERFACE/INTERNAL-REDO call is a judgment (an env-var format read by another crate's guard
  changed, additively, and the task changed both ends in one commit).

## 462-T573

EPISODE: 462 T573 - a hook's call beside a good guard binary no longer waits 45 s for the guard's build (L7R_GUARD_STALE_SECS)
ROUNDS: r1 2026-11-28 17:24-17:27 UTC, reviewer a90a3f0, BLOCKED; r2 17:29-17:33, reviewer a685727, BLOCKED (the same decision,
  after the builder's answer); r3 dispatched 17:33:50, CLEAR (JSON row #31); all by builder a3d07f3 "Fix: 462 T573 hook's 45 s
  build wait". Code BUILT at round 1.
1. RULED: r1 "T573-3, a hook's call with no good binary" keeps the 45 s wait with no measurement that 45 s covers a build from
  nothing; r2 (`T573-nobinary-loaded-tail`) the measured 36.7 s holds only on a quiet machine, so under load the call "waits out
  its whole limit and then goes through unguarded ... the GM's 'worst of both worlds' again". WRONG OUTCOME: a session's first
  hook call in a tree with no guard binary, on a loaded machine, held 45 s and then unguarded - behavior that EXISTED BEFORE T573
  and that T573 neither introduced nor changed; the block is about what the task left, not what it built.
2. CLASS: SCOPE-ONLY (secondary PROSE). r1 produced a measurement (one cold build, 36.7 s, `dev/measurements/2026-11-28/
  t573-guard-wait/cold.tsv`), a 3-line COMMENT edit in `scripts/hooks/l7r-guard.sh` and section text; r2 produced `make task-add`
  T577 (the loaded tail, still OPEN at HEAD) and two section paragraphs. LINES: 0 code, 0 tests (3 comment lines).
  HUNK (l7r-guard.sh, comment): "a call with NO good binary (the 45 s: its only other answer is unguarded)" -> "(the 45 s, as long
  as the entries' 60 s allows: its only other answer is unguarded, and it covers a build from nothing on a quiet machine - 36.7 s,
  load 2 to 10, 2026-11-28 ... though not one under load)".
3. DEPENDENTS: fixed before hand-in (landed 5c5e966ecd 17:37 UTC). Nothing a dependent could use changed.
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. In flight on hook/guard files: 462 T568 (ordered after), T576 (filed by this task).
4. EXPOSURE: NONE for what the block changed (no behavior moved). The left case itself is LIVE in kind (every hook call) and
  older than the task; LIKELIHOOD rare-to-plausible: "451 T286 saw a cold build pass the default at load 56" (T577's line) - one
  earlier occurrence on record, none tonight.
MINUTES: mine: r1 2.0 (17:27:31 -> 17:29:30, incl. the cold-build timing), r2 0.6 (17:33:12 -> 17:33:50). Reviewer time for the
  two extra rounds about 7 min elapsed, the builder waiting.
CONFIDENCE: high.

## 461-T126

EPISODE: 461 T126 - the DESIGN for the three branches (staging / develop / main): plan D16 to D25, the build split into T130-T142
ROUNDS (all 2026-11-28 UTC; builder a47bc0f "Plan: 461 T126 three-branch design", then successor ac02011 "Close: 461 T126 design -
  arbiter's edits"): section r1 17:35-17:45 a122b45 BLOCKED (D3 a/b, D4); blocks r1 17:35-17:42 a76da15 BLOCKED (D22's wait with
  no end); blocks r2 17:43-17:49 a345d1c BLOCKED (two NEW items); section r2 17:52-17:59 add65db BLOCKED (D3 alone); round arbiter
  18:03-18:08 af71dd4 ruling "continue" (scratchpad/ruling-461-t126-d3.json); blocks r3 and section r3 18:17-18:19 a6321e2 /
  a5f3d7c CLEAR. So 4 BLOCKED transcripts; the JSON's 5 BLOCKED rows (#134-#138: T126 x3, blocks x2) hold one re-recording I did
  not trace to a transcript (a reviewer's second `plan-verdict`, as T104's and T82's reviewers did). NO CODE STOOD: a plan-only
  task, landed a864169fab (18:19 UTC) as plan text.
1. RULED, four distinct things:
  (a) blocks r1: "D22, 'where the first change is the held one, the batch waits'" - nothing ends the wait; "main stops for
      everything behind that change". (b) blocks r2: "the hold's owed line comes once per ended batch, not once per hold" - the
      coordinator woken every few minutes for up to an hour. (c) blocks r2: "the search breaks on a chain that holds an earlier
      ejection" - bisection lands on the already-ejected change, "a second pin on c3 that fires the tripwire"; "the ordinary case,
      not an edge". (d) section r1/r2: D3, the revert keeping the failing change's files under specs/ and the ledger - ruled NOT
      LEGITIMATE twice on how its ground was written; D4 (the cut at a hold) NOT LEGITIMATE in r1, LEGITIMATE in r2 once grounded.
  WRONG OUTCOME: none at the time - design text, nothing built. Had T131-T142 been built from the round-1 text: (a) the
  develop-to-main tier stuck behind one held change; (b) repeated coordinator wakes; (c) a wrong ejection and a tripwire at the
  second tier whenever the correctness tier had ejected anything since the last landing.
2. CLASS: PROSE-ONLY by the rubric's letter (no code; plan.md only), in TWO different senses the parent should keep apart:
  - (a), (b), (c) changed the DESIGN's rules: D22's hold became three rules in order with a new knob `HOLD_WAIT_S` (3600, GUESS)
    past which it is a US5 `integrate` entry; the owed line once per hold; D21/D22's bisection made to handle an earlier ejection
    in the chain. In built code these would have been INTERNAL-REDO (a) / EDGE (b) / INTERNAL-REDO (c) of T131+.
  - (d) ended by the ARBITER: "The reading that stands is the record kept ... The objections were to how the ground was written,
    not to the reading" - re-grounded on a replay (a whole-commit revert stops in 50 of 127 vs 22 with the record put back), the
    "returns as a repair" claims deleted, one path set worded the same in three places. Pure restatement; the design unchanged.
  LINES: 0 code, 0 tests; plan.md rewritten by python heredocs (D21, D22, D23, the knob table, T126's section); two measurement
  scripts added under dev/measurements/2026-11-28/461-t126-three-branches/ (spec-overlap.py, revert-replay.py).
  HUNK (plan.md knob table, as landed): "| `HOLD_WAIT_S` (new 2026-11-28, T126) | 3600 | GUESS (D22's hold rule: a bound on the
  silence, not on the wait) |".
3. DEPENDENTS: none could exist - every task built from this design (T130 the knob record, dispatched 19:28 UTC; T131-T142, 12
  still open at HEAD) started AFTER the design was CLEAR and landed. The tasks named in the blocks bundle (T80, T94, T101, T107,
  T121) were other open tasks' sections caught in the same delta ("unfilled templates" by the builder's note), not builds on the
  design; T101, T107, T125, T129 in flight then use none of D16-D25. `HOLD_WAIT_S` is in no Rust file at HEAD (grep; T130's
  tiers.rs does not hold it). LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no, as it happened. Counterfactual (a design reviewed only
  after T130-T142 were built on it): yes for whichever tasks build D22's hold rule and D21's bisection - their own design, not a
  compile fix; that is a reading of the plan, not a measurement.
4. EXPOSURE: NONE (no runtime; the staged tiers are not built). If built unfixed: LIVE in the lane; (c)'s case by the reviewer's
  account "the ordinary case", (a)'s plausible.
MINUTES (mine, builder clock, verdict -> next dispatch): blocks r1 0.8 (17:42:50 -> 17:43:35); section r1 6.1 (17:45:49 ->
  17:51:55, edits held until blocks r2 returned); section r2 + blocks r2 -> handoff 3.5 (17:59:12 -> 18:02:39, context cap), then
  the arbiter 5 min, then the successor 18:09 -> 18:17 dispatch 8. About 18 builder min + 5 arbiter min; elapsed 17:42 -> 18:19.
CONFIDENCE: medium-high. I read the verdicts and the arbiter's ruling whole and the action headers; I did not read every plan.md
  heredoc line by line, and did not trace the fifth JSON row.

## 461-T143

EPISODE: 461 T143 - the promise check and the owed list (a Stop hook: a deferred one-off held until it is owed)
ROUNDS: r1 19:01:58-19:06:31Z a96ee6963cc681e02 BLOCKED; r2 19:14:55-19:18:26Z a421715664bc3e973 CLEAR. Dispatched by the closing-half
  builder a91023ffd2c2e4a52 ("Close: 461 T143 promise check and owed list"). Code stood BUILT at round 1 (build half a71dccba, 18:13-18:41Z).
1. RULED: "one `make owe` answers for every deferred line in the turn, and nothing checks the count" (D4-i), and the same for
  "one filing answers for every `I'll file` line before it" (D10). WRONG OUTCOME: any session ending a turn with a multi-item
  "Still to do" list writes one owed item (or makes one filing) and the hook releases the whole list - "three one-offs, two dropped",
  the incident the task was filed for. A hole that passes, not one that breaks work.
2. CLASS: EDGE (a check tightened inside the task's own new hook: any -> count). Secondary: the refusal's wording changed (the count
  named), prose. LINES: ~25 code (promise.rs, owed.rs), ~40 test (promise/tests.rs 32, test-escalation-hooks.sh ~8).
  HUNK: rust/guard/src/guards/escalation_hooks/promise.rs, the Stop judgment:
    before: `if !owed::since(&owed::list(clone), &turn.start) {`  (any row written this turn passes)
    after:  `let written = owed::written(&owed::list(clone), &turn.start); if written < mine.len() {`
  and `Turn` gains `filed: Vec<Hit>` (one `I'll file` line answered a filing, oldest first; `waiting.remove(0)` per done filing);
  owed.rs `since() -> bool` became `written() -> usize`. Both are pub(crate), in files T143 itself created; the one caller is
  promise.rs. Stands as landed: c6935eb960 (promise.rs:371, owed.rs:94 at HEAD).
3. DEPENDENTS: fixed before hand-in. In flight at 19:06Z: none touching escalation_hooks (T120 and T152 builds started 19:29-19:31Z).
  After landing (c6935eb960..HEAD): no commit touches rust/guard/src/guards/escalation_hooks/ or its suite. T152 later relied on a
  T143 sentence in protocol.rs ("a Stop's additionalContext keeps the turn going") - not the changed symbols.
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap: none.
4. EXPOSURE: LIVE - the Stop hook runs at every turn's end of every session and builder. The defect fails open (a promise slips),
  so it would not have stopped work; it would have silently not done the task's job. LIKELIHOOD: occurred - the reviewer cites the
  incident ("three one-offs, two dropped"); the builder's own corpus scan the same minute counts 10-14 deferred one-offs a day
  (2026-11-26..28) - how many turns held two or more is not in the record (my judgment: plausible daily).
MINUTES: r1 verdict 19:06:31 -> r2 dispatch 19:14:54 = 8.4 (results.md 3(b): 8.3).
CONFIDENCE: high on class and hunk (edits read whole; landed code checked). Not established: the count of multi-item turns a day.

## 461-T152

EPISODE: 461 T152 - the landing lane's hold (make lane-hold / make lane-release; with T154, T158)
ROUNDS: r1 20:21:00-20:25:30Z a241ebe09ec99bee9 BLOCKED; r2 20:40:39-20:45:38Z a6e4b487c30d7dbba CLEAR. Dispatched by the closing-half
  builder a5d91e296f5d37066 ("Close: 461 T152 the lane hold"). Code BUILT at round 1 (build half a4e1880a, 19:31-19:59Z).
  Stands: 03e28b5da5 (the task), 565f44791a (origin/main merged), b357203f3f (runner.rs split); ticked with T154, T158 by cb60b39902
  ("expedited"). refs/l7r/done/461-T152 = 35f9b98ed3 is the builder's hand-in.
1. RULED: (a) "`make lane-wait` stays quiet under a hold that has gone stale" - the Stop rule and the prompt line fire only when the
  coordinator takes a turn; (b) the hold's printed prompt line drops "another guard's prompt notice" (left to T158) - "a defect this
  task makes worse". WRONG OUTCOME: (a) the coordinator forgets `make lane-release` after a landing by hand, its Stop passes (hold
  younger than 30 min), nothing wakes it, the builders' hand-ins wait unserved without limit ("idle since 3am"); (b) at every prompt
  while a hold stands, scratch-sweep's disk note (or any guard's notice) is lost to the session.
2. CLASS: INTERFACE, weakly - additive and behavioral, no signature broken. (b) changes what `protocol::run`
  (rust/guard/shared/src/protocol.rs, shared by every guard) replies when one guard prints and another gives a notice or a rewrite:
  before, the printed text alone as plain stdout; after, the printed text first inside the one `additionalContext`. Users outside the
  task's files: every prompt-time guard that prints (clone-sync's sync line, T143's owed line) beside one that notices
  (scratch-sweep). (a) adds a lane-log line kind (`owed`, `"why":"hold"`, `held_since`) to lane.jsonl and data-model.md, and a pub
  field `Wait.hold_s` + knob LANE_HOLD_STALE_S read by the wait. Secondaries: EDGE (the stale wake is a case added to T152's own
  mechanism); SCOPE (T158 "built here", ticked with T152; T160 filed).
  LINES: ~70 code (wake.rs ~58: `held_stale`, the loop's branch, the knob; protocol.rs ~10), ~165 test (wake/tests.rs ~100,
  protocol/tests.rs ~65); docs/contract lines apart.
  HUNK 1, wake.rs: new `pub fn held_stale(lane, h: &Hold, now, bound, waiting: &[HandIn]) -> Option<String>` - None while
    `h.age_s(now) < bound` or a `why == "hold" && held_since == h.utc` line is already in the log; else one line "lane: the lane is
    still HELD (...) and {batch N is open / k hand-in(s) wait} under it ... make lane-release".
  HUNK 2, protocol.rs `run`:
    before: `if !printed.is_empty() { return Reply { stdout: printed.join("\n"), .. } }`
    after:  `let stop = ["Stop","SubagentStop"].contains(..); if !printed.is_empty() && (stop || (notices.is_empty() && !rewritten))
            { return Reply {..} } printed.append(&mut notices); let notices = printed;`
  Both stand at HEAD (wake.rs:325, protocol.rs:128-136).
3. DEPENDENTS: fixed before hand-in. In flight at 20:25-20:40Z: T153 (runner.rs `work_cli`, same crate), T120 closing (lane
  runner/run/fixup.rs, wake.rs FIXUP_STALL_S), T130 repair r26, T35 (no code). After: T120+T155's merge 24346378be touched wake.rs
  (its own `fixup_stall_s` beside `hold_s` in one knob tuple - the finishing builder grepped "hold_s\|fixup_stall_s" at 22:15Z to
  merge them); 565f44791a merged T153's `adopt` after T152's hold check in `work_cli`. Neither uses `held_stale` or depends on the
  printed-beside-notice reply. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. Overlap as a separate fact: wake.rs with T120/T155
  (a knob tuple gaining a fifth element: a later fix would have been a few-line merge in T120's `Wait` construction, borne by the
  fix); runner.rs with T153; protocol.rs with T143's Stop sentence (unchanged by the fix: Stop is carved out).
4. EXPOSURE: LIVE for both - `make lane-wait` is the coordinator's standing wait, the prompt hook runs at every prompt. (a) needs a
  hold left standing past 30 min with work under it: the hold did not exist before this task, lane.jsonl (read 17:00 EST copy)
  holds no hold line; hand landings happened several times that day and "T160: a forgotten hold is ca[ught only by...]" is the
  task's own filed worry - my judgment: plausible within a day of use, and its cost is hours (the 290.5-min hang of batch 461-4 is
  the stall line's precedent). (b) needs another guard's notice at a prompt under a hold - plausible (disk notes peak at landings,
  the reviewer's point); cost: a lost note, no stopped work.
MINUTES: r1 verdict 20:25:30 -> r2 dispatch 20:40:38 = 15.1 (results.md 3(b): 15.2).
CONFIDENCE: medium on INTERFACE vs EDGE - nothing that calls the task's work had to change; I chose INTERFACE because a shared
  reply shape and a log line kind changed. If the parent's rule is "a consumer's code changes", read it as EDGE + SCOPE.

## 461-T35

EPISODE: 461 T35 - the number of builders, measured from the record (a MEASURE task: four stands, five on trial)
ROUNDS: r1 20:24:17-20:28:05Z a62a25d44b222f620 BLOCKED; r2 20:34:59-20:38:43Z a004a6d43e509392b BLOCKED; r3 20:40:32-20:44:04Z
  adef3b47117eedaaf BLOCKED; r4 20:44:46-20:48:54Z a4792dcc66879d5f8 CLEAR. All dispatched by the one builder a44f2bdfb70a17784
  ("Measure: 461 T35 the builder count"). NO tooling or engine code at any round: a measurement record, a plan section, an audit entry.
1. RULED: r1 - five narrowings: the count "is not set" though a fifth tree (b2) already ran; no dev/audits entry; tokens per landed
  task and the cross-blocking row "left to T159" though the record holds the three- and four-tree windows; the lane's queue wait
  dropped. r2 (NEW) - per-task figures set side by side across builder counts "with no task size beside them" (FR-007 "never
  alone"). r3 (the same rule on the one figure left) - tokens per landed task (260.7M / 25.2M / 140.9M) still without size.
  WRONG OUTCOME: no runtime one. A reader of the record (the GM, T159's trial reading) could take a per-task swing for an effect of
  the builder count when the tasks were twice the size; a fall-back threshold (a fix's median over 30 min) could send the count back
  on tasks that were only larger. A wrong reading of a measurement, not a defect in code.
2. CLASS: SCOPE-ONLY (the measurement's scope grown and follow-ups filed; no code that anything calls). Secondary PROSE.
  What the rounds forced: r1 - `make task-time` run over three windows, a new t35-lane.py (~40 lines, queue wait from lane.jsonl),
  dev/audits/builder-count.md (27 lines), the GM's sixteenth message added to request.md (15 lines), T161-T163 filed; r2 - t35-size.py
  (59 lines) and size beside each figure, D2's threshold given a size condition; r3 - t35-window-size.py (22 lines) and one bullet.
  LINES: 0 tooling/engine code, 0 tests; ~120 lines of one-shot analysis scripts under dev/measurements/2026-11-28/t35-builders/.
  HUNK (r1, t35-analyze.py): `if t >= ts(UNTIL): continue` added so the windows end at a stated time; the rest is new record text.
  Stands as landed: b04362bad5 (21 files, all dev/measurements, dev/audits, specs); ticked 19afa6eedb.
3. DEPENDENTS: fixed before hand-in. Nothing calls it. T159 (set five, read the trial) and T161-T163 are filed readers of the
  record, none started. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap: plan.md / tasks.md / request.md only.
4. EXPOSURE: NONE (no runtime effect). The live fact the reviewer noted in passing - five trees running under hooks that read
  four - was the session's act, not this section's, and was filed (T161), not fixed by the block.
MINUTES: r1 20:28:05 -> 20:34:59 = 6.9; r2 20:38:43 -> 20:40:31 = 1.8; r3 20:44:04 -> 20:44:45 = 0.7 (the builder worked on the
  next fix WHILE each round ran: the r2 fix's edits start 20:39:04, r3's 20:44:20). Not in results.md 3(b) (T35 is not one of its ten).
CONFIDENCE: high. Not established: whether r2/r3 would have been one round had r1's reviewer had FR-007 in view (r1's bundle
  lacked the GM's words; r2 is the first to judge against them).

## 461-T120

EPISODE: 461 T120 - the batch fix-up, lane side (a batch red only in coverage, lint or format waits for one fix-up commit)
ROUNDS: r1 two reviews at once - the section 20:26:52-20:35:13Z a1fef2da54e7d5026 BLOCKED, the 14 changed blocks 20:26:53-20:34:43Z
  a7eea20f5ec9bae4f BLOCKED; r2 section 20:36:25-20:39:53Z a2c51e161037223bb CLEAR, blocks a3805c0eb59c9fce9 CLEAR; one more block
  (D6's Why) 20:43Z a53b282b25be8201a CLEAR. Dispatched by the closing-half builder acb744117dec97fc8 ("Close: 461 T120 the batch
  fix-up"). Code BUILT at round 1 (build half ac49c7d2, 19:29-20:05Z).
  THE FOUR JSON ROWS (#152-#155) AGAINST TWO TRANSCRIPTS: each reviewer ran `make plan-verdict` twice in its one run. The blocks
  reviewer recorded "BLOCKED ... (20 decision(s))" then "(22 decision(s))"; the section reviewer recorded 27 decisions twice ("My
  first record was also BLOCKED. I recorded again after changing two entries"). Two reviews, one round, four rows.
1. RULED: "A coverage, lint or format red must never eject its change through a halving" - three mixed-red cases the built code
  halves are "outside FR-004's list of what a batch may eject"; and the two defects left to T156 must "be live no later than the
  fix-up path". WRONG OUTCOME: the lane, on a batch red in both a one-pass kind and another kind (placed on several changes, or on
  none), halves it and ejects a change whose only red is a coverage gap - a builder gets a per-change repair, "the per-change
  repair the GM asked to end"; and (T156) a red only in the fix-up commit's own files ejects and pins every change of the batch.
2. CLASS: SCOPE-ONLY (secondary PROSE). No code: verified from the builder's actions between the verdict and round 2 -
  `make task-add ... BUGFIX=1` (T165 filed, cases a-c, then d-e appended), one Perl rewrite of tasks.md (T156: "Lands in the one
  landing of T120 and T155, never after") and of plan.md D6 step 2a (the rule restated as FR-004's closed list; the three cases
  relabeled "NOT YET BUILT, a known defect against this rule and not a decision"). The landing set grew from T120 + T155 to four.
  LINES: 0 code, 0 test.
  HUNK (plan.md D6 2a): before "A mixed red the record places on several changes, or on none, is halved as before, and no fix-up is
  asked inside a halving." after "a change whose only reds are placed one-pass reds is NEVER ejected ... BUILT BY T120: the case
  where the record places every red on one change each ... NOT YET BUILT, a known defect against this rule".
  WHAT STANDS NOW: f76ff22502 (T120 + T155, "expedited"), merged 24346378be. T120, T155, T156, T165 are all unticked in tasks.md and
  no commit names T156 or T165: the one-landing-of-four the block demanded did not happen; the mixed-red cases and T156's two
  defects are on main as filed defects.
3. DEPENDENTS: T155 was built in the same tree on T120's lane side right after (a4175ee5, 20:45Z) and the finishing builder
  ab0c487a merged both. No code changed, so nothing could force a dependent. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no.
  Had the review instead forced T165's code (halve.rs, fixup.rs `owed`), T155 reads the `fixup` line's base and the batch ref, not
  the halving - still no, by my reading of T155's handoff (unverified against code that was never written).
4. EXPOSURE: the code is LIVE (the lane's own red path), and the block left it live - it changed where the defect is written down,
  not whether it bites. LIKELIHOOD: a batch red at once in a one-pass kind and in another kind placed on several or no changes -
  my judgment: rare in a day; results.md 3(d) shows the evening's reds as coverage-only (2 builders) or conflicts (4 of 8
  ejections), no mixed case named.
MINUTES: section verdict 20:35:13 -> r2 dispatch 20:36:25 = 1.2 (blocks verdict 20:34:43 -> 1.7, the figure results.md 3(b)
  gives, "after a 7.7-minute wait on the verdict").
CONFIDENCE: high that no code followed (every action in the window read). The four-rows explanation is from the reviewers' own
  `plan-verdict:` lines.

## 461-T153

EPISODE: 461 T153 - the lane's runner is the build of the tree it serves (a runner on a stale build restarts itself)
ROUNDS: r1 20:34:28-20:37:17Z ad2ae9ea4f2597416 BLOCKED; r2 20:44:05-20:46:59Z af41786068c74a2fb CLEAR. Dispatched by the whole-task
  builder ac13d834acfa2074a ("Fix: 461 T153 stale-build lane start"). Code BUILT and tested at round 1 (172 lane tests green).
1. RULED: D2's "accepted limit" - restarting by stop-and-spawn leaves two moments in which "a `make lane-stop` can miss the new
  runner"; "a stop that does not stop is a wrong outcome" and the first stop does not report the miss. WRONG OUTCOME: the
  coordinator runs `make lane-stop` (or NOW=1) just as the runner restarts after a landing of the lane's own code; the request
  names the old pid, the new runner drops it and goes on forming batches while the coordinator believes the lane stopped.
2. CLASS: INTERNAL-REDO - the restart re-implemented (spawn a new runner -> `exec(3)` in place, the lock's descriptor handed
  down), `make lane-stop`, the log's events and every caller's view the same. Secondaries: a new environment variable
  `L7R_LANE_LOCK_FD` (pub const `LOCK_FD`, added to `run::STRIPPED` in runner/run.rs - which put run.rs past the 1,000-line bar at
  hand-in, results.md 3(d)); the `stop` line's why text reworded. Nothing outside runner.rs/run.rs reads either.
  LINES: ~75 code (runner.rs: `adopt`, `exec_live`, `cloexec`, `work_cli`'s tail; run.rs 1), ~130 test (start_tests.rs ~110: a
  child test re-run under `setsid`; runner/tests.rs 20).
  HUNK, rust/gate/crates/lane/src/runner.rs:
    before (module doc and `work_cli`): "writes its `stop` line saying so, lets its lock go and starts the runner again through
      the tree's launcher" (`start_built`, the start's own spawn)
    after: `fn adopt(common, env) -> Option<File>` (takes up the descriptor `L7R_LANE_LOCK_FD` names, sets close-on-exec again)
      and `fn exec_live(launcher, common, fd) -> io::Error { Command::new(launcher)... .env(LOCK_FD, fd.to_string())
      .env_remove("L7R_GATE_STALE_OK").env_remove("L7R_GATE_NO_BUILD").exec() }` - "the same pid, the same process group, the lock
      never free"; plus a test that a stop request naming the pid at the new image's start "is kept and ends it before any step".
  Stands as landed: 8b80991c5b (runner.rs:90, 236, 254 at HEAD); ticked 24c2939433; coverage repair r27 after (a2d90609).
3. DEPENDENTS: fixed before hand-in. In flight at 20:37-20:44Z in the same crate: T152 (its hold check at the top of `work_cli`),
  T120/T155 (runner/run/fixup.rs, run.rs), T130 repair. After (8b80991c5b..HEAD on runner.rs, run.rs): 03e28b5da5 + 565f44791a
  (T152: "T153's adopt after the hold check in work_cli"), b357203f3f (T152's runner.rs split), f76ff22502/24346378be (T120, T155),
  13fbbdf1fc (T99). T152's merge had to order its hold check against `adopt` - a placement of a few lines inside the merge, made
  by the merging builder; T152's own code and design did not change, and none of them calls `adopt`, `exec_live` or reads LOCK_FD.
  LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. Separate fact: had the fix come after T152 was on the branch, the fix itself would
  have had to be written around T152's hold check in `work_cli` (same few lines, borne by the fix).
4. EXPOSURE: LIVE - the runner is the lane; the restart fires after every landing that moves the lane's tool, which happened
  repeatedly on 2026-11-28 (the task's why-line: "the runner of 2026-11-28T19:28..."; the reviewer: "the incident was a lane-stop
  NOW=1 at such a time"). The MISS itself needs a stop inside the read-to-spawn window (seconds at most) - my judgment: rare on any
  one day, on a path that did occur that day. Cost when it hits: a lane believed stopped that is running.
MINUTES: r1 verdict 20:37:17 -> r2 dispatch 20:44:03 = 6.8 (results.md 3(b): 6.8).
CONFIDENCE: high on class (edits read whole). The width of the race window is not measured anywhere I found.

## 461-T151

EPISODE: 461 T151 - a hand-in's pending arbiter fix is tied to its tree, then its commit (so another builder's landing cannot settle it)
ROUNDS: r1 21:06:40-21:09:57Z a5f6560b2b03a91d4 BLOCKED; r2 21:11:33-21:12:46Z a9b0a067f828be9b2 CLEAR. Dispatched by the whole-task
  builder a0cefd0f6230d97ec ("Fix: 461 T151 stale pending arbiter fix"). Code BUILT at round 1 (four crates' tests green).
1. RULED: D7a - "`LANDING=` entries are left 'carried always' and accepted as a limitation", "a known defect being left": the
  task's goal is that a fix is marked done only by the landing that carries its work. WRONG OUTCOME: the coordinator runs `make
  arbiter-fix-done LANDING=` in the clone; a landing rooted elsewhere (the lane's tree, a builder's hand-in) that does not hold
  that commit meets the pending entry and settles it - a done row for an arbiter's tooling fix whose work never landed.
2. CLASS: EDGE (one more entry kind brought under the task's own `carries`/`holds` rule). The pending-fix entry gains a `commit`
  key for `LANDING=` - a key hand-in entries already carried and T151's own reader already read; no reader outside changed.
  LINES: 4 code (arbiter/fixes.rs), 4 test (arbiter/tests/landing.rs); 3 doc-comment lines in reviews/closing/landing.rs.
  HUNK, rust/gate/crates/arbiter/src/arbiter/fixes.rs:
    before: `if l.hand_in { entry["tree"] = json!(root.to_string_lossy()); }`
    after:  `if l.hand_in { entry["tree"] = ...; } else { entry["commit"] = json!(git_output(root, &["rev-parse", "HEAD"])
            .unwrap_or_default()); }`
  Stands as landed: 07eae284e4 (fixes.rs:283-286 at HEAD); ticked fc584547e4. The landed commit is "lane repair r28" - a coverage
  repair of the landing tests' stand-ins (ae35c325), not of this hunk.
3. DEPENDENTS: fixed before hand-in. In flight at 21:10Z: T155 (land/hand_in/fixup.rs; its fix later added an ARBITER_FIX= refusal
  for fix-ups - it does not read the entry's `commit`). After 07eae284e4: no task reads `LANDING=` entries' commit but T151's own
  reader. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap: none found in arbiter/fixes.rs after it.
4. EXPOSURE: the path is LIVE (the coordinator's `make arbiter-fix-done LANDING=`, every landing's settling), the case DORMANT:
  it needs a pending `LANDING=` entry and a landing from another tree before the clone's own. LIKELIHOOD: rare - the section's own
  dated read says the clone's file "held none on 2026-11-28"; arbiter fixes were open that day (results.md 3(d): "another task's
  open arbiter fix 2 (T101)"), so not never.
MINUTES: r1 verdict 21:09:57 -> r2 dispatch 21:11:31 = 1.6. Not in results.md 3(b) (T151 is not one of its ten).
CONFIDENCE: high.

## 461-T155

EPISODE: 461 T155 - the fix-up builder's road to the batch (brief kind `fixup`, the queue's offer, a tree at refs/l7r/batch/<id>, the hand-in that moves the ref)
ROUNDS: r1 21:17:36-21:23:51Z a937145c7628eca7a BLOCKED - the only round. Dispatched by the builder a4175ee5e5d58ab8e ("Build: 461
  T155 fix-up builder's road"), which stopped at its context cap 21:24:33Z with the block open (handoff l7r-handoffs/T155-build.md).
  Code BUILT and green at round 1. NO ROUND 2 EVER RAN: plan-review.json still records T155 BLOCKED. The fix was made at
  22:04-22:17Z by ab0c487a1066969b6 ("Finish: 461 T120+T155 the fix-up, expedited") under a brief that says "NO `make decide`, NO
  plan review" (the GM's ruling of that night, docs/gm-rulings.md "The process fixes themselves bypass the normal procedure").
1. RULED: (i) D3c "the fix-up's `make builder-done` asks no first pass" narrows FR-002 - the plan "calls the skip 'the easier
  route'"; (ii) T168 (a fix-up commit that edits engine code owes claims nobody answers) "is left out of the one landing".
  WRONG OUTCOME: a fix-up builder hands in a commit the landing's cheap pass would refuse (file-scale, claims, review-gate); it is
  met at the batch's gate instead of in the builder's tree - a red batch after its one fix-up, so by FR-004 the batch's changes
  leave it; with an engine edit, "a batch that would land whole after its fix-up is stopped or loses a change".
2. CLASS: EDGE (a check added inside the task's own new hand-in path; nothing that calls T155's work changed). Secondaries: one
  visibility widened for the fix's own use (`claims::units::walked` made pub with `#[must_use]`, re-exported from claims.rs - no
  existing caller touched); two new landing refusals registered in dev/audits/lane-fixup.md; SCOPE - (ii) was answered only "for
  now" (an engine edit REFUSED), T168 left open and unticked.
  LINES (b9e19e30c6, the fix's own commit): ~95 code (land/cheap.rs +36 `fixup_refusals` + `delta_wide`; hand_in/fixup.rs ~40;
  hand_in.rs ~17; claims 4), ~125 test (hand_in/tests/fixup.rs); brief and contract text 10.
  HUNK, rust/gate/crates/land/src/land/hand_in.rs module doc and `fixup::handed`:
    before: "A BATCH'S FIX-UP IS NONE OF THIS ... no base read, no apply, no first pass, no done ref" (tests passed a first pass
      `never` that panics if asked)
    after: "the first pass is asked of it as of every hand-in (FR-002), in its delta-wide form over the fix-up's own delta" -
      `pub(super) fn fixup_refusals(&self, d: &Path, base: &str)` (history, stale exempt, the four gates, the push's table; no task
      rows), and a refusal "a fix-up fixes coverage, lint and format ...; an engine edit goes back as a repair" before it.
  Stands: b9e19e30c6, merged 24346378be on main. T155 unticked.
3. DEPENDENTS: not fixed before hand-in in the usual sense - the builder never handed in; the same tree was committed, fixed and
  merged by the successor before anything reached main. Between r1 and the fix nothing was built on T155 (T120's lane side is
  what T155 was built ON). LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no. File overlap: hand_in.rs with T130 (`base(cwd)`) and
  T151/T146/T149 named in the merge brief - conflicts of the merge, not of this fix.
4. EXPOSURE: LIVE once a fix-up is asked - `make builder-done` in a fix-up builder's tree is the session's own road. The path went
  live only with this landing (22:17Z), so at no time did it run unfixed. LIKELIHOOD had it shipped unfixed: (i) plausible within a
  day - coverage-only reds occurred that evening (results.md 3(d): two coverage repair builders, and its hand-in door refused "a
  file past its line cap 1 (T153, run.rs at 1,018 lines)", exactly a first-pass refusal a fix-up could meet); (ii) an engine edit
  in a fix-up - rare, my judgment (the day's work was tooling crates).
MINUTES: no round 2, so no verdict-to-dispatch figure (results.md 3(b): "-"). The successor's fix of the two points ran 22:04:15
  (its first read) to 22:10:29 (the audit covers lines) = 6.2 min inside a 13.7-min builder that also merged origin/main - mine,
  and it includes its reading of the handoff.
CONFIDENCE: high on what stands; the class rests on b9e19e30c6's stat and the edit scripts read in the successor's transcript.
  Not established: whether a reviewer would CLEAR the "refuse an engine edit" answer to (ii) - nobody asked one.

## 461-PLAN

EPISODE: 461 PLAN - the feature's implementation plan (D1-D15), reviewed as 28 changed blocks before any task existed
ROUNDS: r1 11-27 16:57-17:04 UTC a04db190f06715144 BLOCKED (4 NOT LEGITIMATE); [17:09:13 ab70e4efd355bb786, a spec-fidelity-verify
  agent that declined: "I did not review this" - no round]; r2 17:09-17:17 a3df874fb2af2e6d8 BLOCKED (1); r3 17:18-17:20
  ac25c573c9f252064 CLEAR. Dispatched by MAIN (the coordinating session; fixes are its commits d607280945 and 81fc55edf1).
  CODE AT ROUND 1: none - plan.md was committed at 16:56 (d537f837f5), tasks.md did not exist until 17:31 (054d48a41c). A DESIGN
  review, not a task's. The JSON holds 3 BLOCKED rows for it (#0-#2) against 2 BLOCKED transcripts; I could not find a third reviewer.
1. RULED: r1 - four narrowings: D6's tripwire keyed to "a second red of the same change set" ("the tripwire can no longer fire
  there"); D7/D9 name no fresh agent for a twice-failed push or an arbiter-owed set; D5's batch "puts later hand-ins of that
  feature ahead of earlier hand-ins of other features"; D12's likeness test leaves out FR-010's machine load. r2 - the tripwire's
  stand-down for any run "carrying" L7R_LANE_BATCH is "an unrecorded escape from an existing check".
  WRONG OUTCOME (had the code been built to the round-0 plan): the lane's red-gate tripwire never firing (a task red, repaired, red
  again, never asks the arbiter); the coordinator doing integration in its own turns; hand-ins landed out of order; a by-hand
  `make land` with the variable set silent on every red. None existed: no code.
2. CLASS: PROSE-ONLY by mechanics (plan.md 119+22 changed lines, data-model.md 13+2, contracts/lane-cli.md 5+5, quickstart 13; no
  code) - COUNT APART: it is a design changed before code. What it changed is design of INTERFACE reach had it been built first
  (the tripwire's key in lane.jsonl's eject lines - by task, not by change set; D7's `integrate` repair entry kind; D5's batch
  composition; a LIKE_LOAD_BAND knob). LINES: code 0 / tests 0.
  HUNK: d607280945 plan.md D6 step 4 "a second red of the same change set" -> keyed by TASK (a repair handed in red again, one task
  ejected twice); D5 "every waiting hand-in of the oldest hand-in's feature" -> "the oldest hand-in plus the same-feature hand-ins
  straight after it"; 81fc55edf1: the stand-down only for a run in the lane's tree whose batch id is open in lane.jsonl.
3. DEPENDENTS: fixed before any task was written. Every later task is a dependent of the plan (T15, T17, T18 the tripwire by task;
  T14 the batch; T19 the integrate entry; T59 the likeness test), all built AFTER the fix. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE:
  not applicable to the GM's question as asked (this is the plan review, which he has not proposed moving); if it HAD come after
  those tasks: yes - T17/T18 (the tripwire's key and stand-down, their own design), T14 (batch forming), T59 (the load band).
4. EXPOSURE: NONE at the time (no code). Had it been built unreviewed: LIVE (the lane's own red path and batch forming).
  LIKELIHOOD: reds in the lane occurred on 2026-11-28 (results.md 3(d): eight ejections) - so the tripwire design would have been
  exercised; my judgment for the rest.
MINUTES (the coordinator's clock, mine): r1 verdict 17:04:36 -> r2 dispatch 17:09:13 = 4.6; r2 verdict 17:17:53 -> r3 17:18:51 = 1.0.
CONFIDENCE: high on class and on "no code"; the counterfactual in 3 is inference.

## 462-PLANBLOCKS

EPISODE: 462 PLANBLOCKS - 17 blocks of 451 task sections moved verbatim into 462's plan (T22, T300, T301, T49, T51, T541)
ROUNDS: r1 11-27 23:02-23:07 UTC a2a02ea6e023f9b45 BLOCKED (1 NOT LEGITIMATE of 12); r2 23:08-23:10 a5cd26464a08bea95 CLEAR.
  Dispatched by MAIN; the fix is its commit e8c191f62d (23:11). No code of these sections stood in 462 (moved designs of tasks not
  yet built there). Not a task's decision review.
1. RULED: T301's moved text says disk work "begins later ... ordered by time saved", "the reverse of what the GM asked for" on
  2026-11-27 ("the disk cleanup tasks to be a higher priority than most of the rest of that new feature"). WRONG OUTCOME: the
  builders' queue and `make task-start` (451 FR-013's performance-first rule) holding 462's disk tasks behind its performance
  tasks; the coordinator dispatching in the wrong order.
2. CLASS: SCOPE-ONLY (secondary PROSE-ONLY). No code in the fix: plan.md's Summary gained the GM's order (8 lines; 5 `451 T<n>`
  prefixes), and T549 was FILED for the tooling. LINES: code 0 / tests 0 in the block's fix.
  HUNK: plan.md Summary + "**The order of 462's work is the GM's of 2026-11-27, not any a moved section states** ... (462 T549)";
  tasks.md + T549.
  WHAT THE FILED TASK THEN DID (not this block's lines): T549 was built that night (1136054db4, 01:40 UTC: a `#! order=queue`
  header on queue.txt, builder_queue, set_down_hooks; 13 files, +393) and at 03:30 a spec amendment recorded "T549's override was a
  session's reading; the record's four rulings agree" (73cdf56342, 461 FR-011: a queue's own order ranks below the classes) - the
  follow-up the block spawned was itself overruled within two hours. T549 is still an open box (refs/l7r/done/462-T549 exists).
3. DEPENDENTS: nothing built on these blocks at the time. After: 461 T81/T82/T104 (the scheduling policy) rework the same queue
  order. LATER-REVIEW-FORCES-A-DEPENDENT-CHANGE: no (no code in the fix).
4. EXPOSURE: LIVE in kind (make builder-next / task-start order every dispatch) - the order it protects was being applied by the
  coordinator's queue.txt already. LIKELIHOOD: plausible, my judgment; the record shows the opposite risk realized (the override
  built, then ruled a session's reading).
MINUTES (the coordinator's clock, mine): verdict 23:07:05 -> r2 dispatch 23:08:02 = 1.0.
CONFIDENCE: medium - I read the fix's diff and the two later commits' subjects/stats, not T549's code or the FR-011 amendment whole.

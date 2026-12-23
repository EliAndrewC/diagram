# What the BLOCKED plan reviews of 461 and 462 demanded, classified (2026-11-27 and 2026-11-28) - part 5 of 7

Part 5 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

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

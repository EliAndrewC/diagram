# What the BLOCKED plan reviews of 461 and 462 demanded, classified (2026-11-27 and 2026-11-28) - part 3 of 7

Part 3 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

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
1. RULED: "an unlisted `[bugfix]` task of a `share` feature" is not named, against the GM's order that process bugfixes come
  first (`specs/461-landing-lane/request.md`, "2026-11-28, scheduler priorities as first-class support"); "It hits the common case: ... `make task-add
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

# What the BLOCKED plan reviews of 461 and 462 demanded, classified (2026-11-27 and 2026-11-28) - part 4 of 7

Part 4 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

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

# What the BLOCKED plan reviews of 461 and 462 demanded, classified (2026-11-27 and 2026-11-28) - part 6 of 7

Part 6 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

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

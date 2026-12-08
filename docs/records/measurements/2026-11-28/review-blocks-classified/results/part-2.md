# What the BLOCKED plan reviews of 461 and 462 demanded, classified (2026-11-27 and 2026-11-28) - part 2 of 7

Part 2 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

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

## 2026-10-31: a rewritten stage lands clean (444 FR-021)

- **Weighed**: a stage landing with its findings listed at `report`, or closed first.
- **Taken**: `phase_task_clean`, the GM's ruling in 444's request, over the code the stage's change touches.
- **Rejected**: holding a stage for findings elsewhere in a file it edits: they belong to the open-claims feature.
- **Reopens**: a phase task held by a finding that its own change could not close.

## 2026-11-07: every crate read but a named few (444 T39, 449 T061, T138, T146, T165)

- **Weighed**: which code owes claims once the engine is Rust: what a hamlet's generation imports, as for the Python, or
  every crate under `rust/` less a list. The Rust reader had read every crate from its first version (444 T17, 2026-10-30),
  beside the import walk; with the Python engine deleted on 2026-11-07 it was all that was left.
- **Taken**: every crate less a list (`every_decision_claimed`), so that a new engine crate's claims are tracked from its
  first commit with nothing declared (449 T165). The parked stages left it on 2026-11-07, then the guard, whose crate had
  come to owe 83 claims though it decides nothing about a place, the gate, the browser program and the embedder.
- **Rejected**: the import walk. No source weighs it for the Rust; this entry is written from the commits (S65).
- **Reopens**: a tool's crate outside the list found owing claims, or a crate on it found deciding something about a place.

## 2026-11-17: the claims read from the Rust (449 T165, T166)

- **Weighed**: a Rust item's fingerprint of its own tokens alone, or with the constants it reads.
- **Taken**: the constants' values in the fingerprint, as the Python units' held them (`verdict_fingerprinted`).
- **Rejected**: the item's own tokens alone, under which a constant's new value would owe no check.
- **Reopens**: a claim found drifted by a constant its item reads, with no check owed.

## 2026-11-22: a comment in a Rust file counts as an engine change (449 T247)

- **Weighed**: whether a change of comments alone in a `.rs` file sends a carry to the claims feature, as the 2026-10-26 rule
  had it for the Python.
- **Taken**: it does not; any change of an engine file counts (`carried_filed`), as the Rust had been read until then.
- **Rejected**: letting a comment edit in a `.rs` file pass as no change of code. T247's plan section priced it, for the
  check that holds an engine edit under a running review and the check of a task's wording: it would cost a new approval and
  loosen those two over doc comments that hold tests. It was not built
  (`specs/449-rust-codebase/archive/plan-done/033-T061-T417.md`, T247).
- **Reopens**: a landing that changed comments alone in the Rust, held open by a carried finding it could not fix.

## 2026-11-23: the tool clears before the agent reads (451 T191, T195, T197, T223)

- **Weighed**: 73 claims owed a triage because one generated page was written again with two bullets changed; and a green
  landing of 920 s refused because 241 claims had been answered by a tool holding other builders' uncommitted code.
- **Taken**: `recheck_scoped`: the tool clears an edit no claim could rest on, a reply line it cannot read is refused, and a
  landing asks such an answer again from the last clean one, by triage before a full check.
- **Rejected**: a full check of every such claim, the only route the refused landing was offered; the round arbiter ruled it a
  fault.
- **Reopens**: a claim the tool cleared that a later full check finds drifted by the same edit.

## 2026-11-27: a hand-in answers for its own claims (461 T40)

- **Weighed**: refusing a builder for a claim that other staged work left owed.
- **Taken**: `hand_in_own_claims`, with the three bounds the spec-fidelity ruling set.
- **Rejected**: excusing a claim because it was owed at the base too, though the work touches it.
- **Reopens**: a landing refused for an owed claim that its own builder's hand-in passed over.

## 2026-11-27: the counter clear reads a hand-in's base (461 T41)

- **Weighed**: which version of a unit a counters-only change is held to at a hand-in: the merge base's, or that of the base
  the hand-in names.
- **Taken**: `counter_only_cleared` against the base a hand-in names, and the merge base where none is named.
- **Rejected**: the merge base alone, as 446 T02 had it: a gate reading the merge base judges another staged
  task's work and misses the hand-in's own. 461 T41's line gives that reason for form problems, and none for the counters in
  particular.
- **Reopens**: a unit cleared against a hand-in's base whose map is found to have changed with that edit.

## 2026-12-24: the decision in the new format (524 T45)

- **Weighed**: which of the behaviors recorded in the guard's table, the switch's feature and the research guidance are rules of
  this decision.
- **Taken**: fourteen named rules. `closes_checked` and `phase_task_clean` are named here as feature 503's sorting placed them.
  A renamed Rust item's changed fingerprint is a fault of the code, filed as 524 T70 (`verdict_fingerprinted`).
- **Rejected**: writing the rename as the rule: no task weighed it.
- **Reopens**: 1 or more of the last 50 landed tasks pushed with `CLAIMS_OK` (a GUESS; a bound, each escape taken as a task).
- **Measurements**: the gate's firings, its escapes and the claims standing
  - `2026-12-24T16-25-03Z`: 91 refusals logged since 2026-11-24, 521 escaped pushes, all in October and November, 3,703 claims
    in scope

## Where the code and the text disagreed at the close-out (524 T45, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `rust_core` in `units.rs` (524 T70): `sha(tokens(body))` hashes the item's own name with the rest, which why.md itself records as "a fault of the code". `counter_only` in `counters.rs` (526 T17): an added counter that reads a constant is cleared.
- **Taken**: the text stands, decided before the conversion ("docstrings, comments and formatting stripped, its own name removed"; "a counter removed, moved or rewritten, or one reading a constant, is owed as before"), and the code is to follow, filed as 524 T70, 526 T17.
- **Rejected**: the text brought to the code: it would accept what the faults do: a pure rename owes its claims a check again, and an old finding on the item reads as introduced by the change; a wrong write passes: a unit that gained a counter reading a constant has its claims recorded cleared and lands with no triage.
- **Reopens**: an item is renamed with its body unchanged, and the check that rename owes finds its research claim no longer true because the new name changed what the item decides (524 T70); the claims owed only because an added counter reads a constant, such as `BINS as u64`, are triaged, and none of those triaged in the last 50 landed tasks is named as touched (a GUESS) (526 T17).

## A claim whose blocks all stand is cleared with no agent (feature 432, R3)

- **Weighed**: the triage kept for a claim whose blocks all stand, against a clear by the tool with no agent.
- **Taken**: the clear with no agent (`recheck_scoped`), in place of the 2026-10-04 entry's triage for those claims. Of 5,304
  such re-checks 7 became a finding, against 66 of 1,115 where a block the claim rests on had moved.
- **Rejected**: the triage kept: the round arbiter ruled the price of clearing without it, those 7 findings, not material.
- **Reopens**: a claim cleared with no agent that a later full check finds drifted by the same page edit.

## Where the code and the text disagreed at the close-out (524 T45, drift run 2)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `delta_form_problems` in `report.rs` (526 T28): a module-level claim that does not parse is dropped: `coverage` words it "`<path>` module docstring: `<err>`", and the filter `changed.contains(x.split_once(':')...)` then compares "`<path>` module docstring".
- **Taken**: the text stands, decided before the conversion ("a claims-grammar form problem, is refused at the push"), and the code is to follow, filed as 526 T28.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: a malformed module-level claim is not refused at the push where the file's units still hold another claim, own or inherited, and only make static, for Rust, names it.
- **Reopens**: a push that touches a file is found held up by a malformed module-level claim make static had already refused, so asking module claims' form at the push catches nothing new (526 T28).

## 2026-12-25: `hand_in_own_claims` says at which setting it holds (528 T61)

- **Weighed**: the rule struck, since no hand-in onto `staging` has asked the claims gate since 462 T592, against the rule kept for the
  settings where one still does.
- **Taken**: `hand_in_own_claims` kept and bounded to them: the code still divides the owed claims there.
- **Rejected**: striking it, which would leave that code with no rule.
- **Reopens**: `staged` left the only setting of `hand-in-base`.

## 2026-12-25: an added counter that reads a constant is owed (526 T17)

- **Weighed**: how the code tells that an added counter reads a constant: by its all-capitals name, or by finding the constant's
  definition as a claim's fingerprint does.
- **Taken**: the name (`counter_only_cleared`), in a format string's braces too. The code now does what the text said.
- **Rejected**: finding the definition: another crate's constant is not found so, and its counter would still be cleared.
- **Reopens**: added counters found owed a triage for an all-capitals name that is no constant, such as a hexadecimal print.

## 2026-12-25: a malformed module-level claim is refused at the push (526 T28)

- **Weighed**: the module problem's wording changed to put a colon after its path, against each problem carrying its file.
- **Taken**: each form problem carries its file (`form_problems` in `report.rs`), so `every_decision_claimed` holds at the push for a
  module-level claim as for a unit's own, and no rewording can drop one again.
- **Rejected**: the wording changed: the file would still be read back out of a sentence.
- **Reopens**: a claims form problem is found that names no file of its own, so that carrying one file for each drops it.

## 2026-12-25: a known drift is recorded with the task that fixes it (S1526)

- **Weighed**: a row of the GM's queue, against a row in the task's own file.
- **Taken**: the task's file, `known_drift_recorded`, where `ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task` puts a ruling: the drift
  asks the GM nothing, and the queue's file is one all of a feature's tasks share.
- **Reopens**: a recorded drift that its task's builder did not find.

## 2026-12-25: a feature closes on a check that a task holds (S1579)

- **Weighed**: `closes_checked` refusing until the check is done, against passing once a standalone task holds it.
- **Taken**: the second, by the GM's words of that day; the weighing is in `docs/process/FEATURE_CLOSES_WITH_REPORT/history.md`. What is owed is
  counted as before, and the push refuses an owed claim as before (`owed_refused`).
- **Reopens**: as that entry says.

## 2026-12-26: an edit of a procedure section's text is the change's own (S1190)

- **Weighed**: a further attempt after 461 T06, 497 T59, S1798, not enough because a plain bug. A section's claim is fingerprinted by its
  own line alone, and `hand_in_own_claims` and `introduced_refused` took an unmoved line for an unmoved section: a hand-in left the
  builder's own edit to the landing, and a finding that the edit brought counted as carried.
- **Taken**: both compare the section's text too, with a test at each that failed before. The rules' words stand.
- **Rejected**: the section's text put into the claim's fingerprint: every edit of a section would then owe each of its claims a full check
  where a triage does.
- **Reopens**: a claim owed for a change's own edit that its hand-in called the landing's, at a `hand-in-base` other than `staged`.

## 2026-12-27: `hand_in_own_claims` names the one pass that still asks it (S1776)

- **Weighed**: a further attempt after 461 T40, 528 T61, not enough because each bounded the rule by the setting `hand-in-base`, which is gone:
  the rule struck with the setting, or kept for whatever still divides the owed claims.
- **Taken**: `hand_in_own_claims` kept, by the pass and not by a setting: the lane asks the claims gate over its own lint fixes in a
  batch's fix-up, with their base (`Land::fixup_refusals`), so the division (`claims/hand_in.rs`) is reached still.
- **Rejected**: striking it: those lint fixes would be refused for a claim another task of the batch left owed.
- **Reopens**: the lane's lint fixes asked no claims gate.

## 2026-12-27: `claims` leaves the settings file, where it stood at its default (503 T70)

- **Weighed**: an entry kept there that says what the code does without it, or its reason kept in a record.
- **Taken**: the record: who set `report`, when and why are in `F503/rulings-2026-12-27.md`. No rule's behavior changed.
- **Reopens**: the setting moved off its default, which puts an entry with its own reason in the file.

## 2026-12-27: a verdict is not dropped because the tool could not read its file (S1910)

- **Weighed**: a first attempt at this trouble under `verdict_fingerprinted`. On 2026-12-26 a tool older than 503 T65's move of the building
  procedures found no claim in them, took their 346 judged rows for claims that were gone, and saved the index without them at exit 0. The
  save refused, against the rows kept and named.
- **Taken**: kept and named (`saved.rs`), in the process index too: a file that still holds a claim's mark, or a procedure document gone from
  the place the tool names, keeps its rows; a moved claim's row waits for the rekey. The rule's words stand.
- **Rejected**: the save refused: the reply being recorded would be lost to its session until another tool was built.
- **Reopens**: rows lost for some of a document's sections while others of it were read, which the look at a whole file does not see.

## 2026-12-28: the map project's own tool programs hold no claims (532 T72)

- **Weighed**: a further attempt at the trouble of the entry of 2026-11-07, whose `Reopens` came true: the split moved tools from `rust/gate`
  to `rust/maps/`, off the list, and `make claims-coverage` found 486 units there with no claim. Each moved file given a module claim, against the folder on the list.
- **Taken**: the folder on the list (`walked` in `units.rs`, built by 532 T64). Here the 105 index rows recorded for `rust/maps/measures`
  and `rust/maps/reviews` before that are dropped, since nothing reads them.
- **Rejected**: a module claim in each file: a line saying `NONE` in most of the 111 there, each owed a check, of code that decides nothing about a place.
- **Reopens**: a tool's crate outside the list found owing claims, or a program under `rust/maps/` found deciding something about a place.

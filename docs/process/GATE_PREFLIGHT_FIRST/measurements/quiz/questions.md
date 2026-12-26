sources:
- /diagram/.git/l7r-decision-quiz/GATE_PREFLIGHT_FIRST/writer/bundle.md
- /diagram/.git/l7r-decision-quiz/GATE_PREFLIGHT_FIRST/writer/refs.json
- rust/gate/crates/measure/src/preflight.rs
- rust/gate/crates/measure/src/preflight/tests.rs
- rust/gate/crates/checks/src/checks/documents/derived_quick.rs
- Makefile
- specs/483-process-ident-format/tasks.md
- specs/483-process-ident-format/queue.txt
- specs/483-process-ident-format/plan.md
- specs/483-process-ident-format/request/03-the-gm-s-second-review-of-the-pilot-2026.md
- specs/483-process-ident-format/request/04-the-gm-on-one-procedure-for-every-kind.md
- specs/477-lane-builder-followups/archive/plan-done/143-T408-T409.md
- specs/477-lane-builder-followups/plan-review.json
- specs/477-lane-builder-followups/archive/tasks-done/134-T330-T330.md
- specs/477-lane-builder-followups/archive/tasks-done/130-T331-T331.md
- specs/375-enforced-wave-process/tasks.md
- specs/375-enforced-wave-process/spec.md
- specs/375-enforced-wave-process/plan.md
- specs/405-engine-findings-from-385/tasks.md
- specs/405-engine-findings-from-385/plan.md
- specs/405-engine-findings-from-385/plan-done.md
- specs/405-engine-findings-from-385/landing-analysis-2.md
- specs/449-rust-codebase/archive/tasks-done/001-T001-T147.md
- specs/449-rust-codebase/archive/tasks-done/003-T222-T288.md
- specs/449-rust-codebase/archive/plan-done/003-T050-T75.md
- specs/449-rust-codebase/archive/plan-done/004-T011-T86.md
- specs/449-rust-codebase/archive/plan-done/033-T061-T417.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/001-T01-T88.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/008-T434-T466.md
- specs/462-efficiency-backlog/tasks-done.md
- specs/481-guard-process-idents/archive/tasks-done/007-T10-T10.md
- specs/484-docs-dev-cleanup/archive/tasks-done/001-T01-T38.md
- git commit 7237f27e26 (message and file list only)

## Q1
kind: scenario
question: A builder adds a new cheap text check line to `_quick:` in the Makefile, placing it just below the existing `building-maps building-programs --check` line. The check itself is correct. What happens when `make static` runs, and what should the builder do instead?
answer: The `derived-quick` scan of its `check tree-scans` step goes red: `order_problems` finds the first `building-maps` line in `_quick` and names every non-`building-maps` check line after it, saying "make quick runs the cheap `<check>` after an engine build (`building-maps`, 342 s cold) - move the `building-maps` line below it, last in `_quick:` in the Makefile". The fix is to put the new line before the engine line, so the `building-maps` line stays last. Nothing is dropped or skipped. The order is the whole rule: `building-maps` builds `l7r-building-maps` from the tree's own sources when it is stale (342 s cold, 0.7 s warm), while every other line takes 0.07 to 3.4 s, so a cheap red placed after it waits behind the build.
source: rust/gate/crates/checks/src/checks/documents/derived_quick.rs:83-90 (order_problems, message at line 88; rule cited at line 67 as `quick_engine_last`); 477 T409 (specs/477-lane-builder-followups/archive/plan-done/143-T408-T409.md)

## Q2
kind: scenario
question: A task adds a fourth derived target, `footnote-census`, to preflight's `const DERIVED` in measure/src/preflight.rs so that `make done` regenerates it, but adds nothing to the Makefile's `_quick:` recipe. What does the tooling say, and what is the fix?
answer: The `derived-quick` scan of `check tree-scans`, a step of `make static`, goes red. `problems` reads DERIVED, sees that `footnote-census` is not in derived_quick.rs's CHECKED table, and says "preflight regenerates `make footnote-census` and make quick checks no such file - add its check line to `_quick:` in the Makefile and to CHECKED here". The fix is to add both the `--check` line in `_quick` and a CHECKED row. If the target is in CHECKED but its line is missing from `_quick`, the message instead says to add that line to `_quick:`. The reason: a derived file that only preflight regenerates passes every check a builder runs and costs a red `make done`, about an hour each time.
source: rust/gate/crates/checks/src/checks/documents/derived_quick.rs:52-57 (problems); 451 T198 (specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md)

## Q3
kind: scenario
question: While `make done` runs in a clone, a formatter that the session started earlier from the shell rewrites a tracked engine source file in the gated tree, and the gate's `make seeds` rewrites docs/settings/known-seeds.txt at rust-only. Every phase passes. Does the gate report green? What should the session do?
answer: The gate does not report green. At the end, `preflight --tree-check` compares the snapshot taken after the preflight with the tree as it is now. The rewritten source file differs, so the gate prints "GATE NOT GREEN: the tree moved while the gate ran - it vouches for none of it (feature 375 FR-004)", names the file, exits 1, and make done records "failed: tree moved". known-seeds.txt is not named, because it is one of the files the gate itself writes (GATE_WRITES) and is left out of the snapshot. The fix is to let nothing write the gated tree while the gate runs, then re-run `make done`. No escape excuses the move.
source: rust/gate/crates/measure/src/preflight.rs:305-329 (tree_check, message at line 327; GATE_WRITES at line 28, filtered at line 101); 375 T23 (specs/375-enforced-wave-process/tasks.md), feature 375 FR-004 and plan D14
## Q4
kind: scenario
question: A gate is running in the clone whose active feature (.specify/feature.json) is specs/405-x/. During the gate, the claims round writes docs/generated/claims-index.json and docs/records/claims-section-words.jsonl and appends to specs/405-x/noted.jsonl and to a part that specs/405-x/tasks.md rolled over into. The session also edits specs/405-x/plan.md and specs/406-y/tasks.md. Which of these void the gate, and what does the gate-write guard's question answer for a write to each?
answer: The claims round's writes do not void the gate. The claims-index and claims-pages records, claims-section-words.jsonl, the active feature's found.jsonl, noted.jsonl, arbiter.jsonl, claims-carried.jsonl and tasks.md, a part of that tasks.md, a review-ledger month file, and any change that leaves the bytes the same are all "unseen". The tree check passes them, even across a HEAD move: a commit is judged by the files it changes, less the unseen ones. The guard's `--would-write` question answers 0 (allowed) for such a write. The active feature's plan.md is seen, because the gate's spec-lint reads it. Another feature's tasks.md, or a part of it, is also seen. Either edit voids the gate, and the guard answers 1 for it.
source: rust/gate/crates/measure/src/preflight.rs:156-171 (plainly_unseen; RECORDS 30-35, FEATURE_RECORDS 36-43), 184-217 (seen_moves) and 290-302 (would_write); 405 T41 and plan D15 (specs/405-engine-findings-from-385/plan-done.md), 451 T215, 451 T229, 477 T330, 484 T04; pinned in preflight/tests.rs a_change_the_gate_does_not_see_does_not_move_the_tree
## Q5
kind: scenario
question: `make done` starts on a tree that has changed since its last green. `make record CHECK=1` fails in the preflight, or `make quick` fails there. What happens to the rest of the gate, and which escape lets a session skip the preflight phase if it really has to?
answer: The preflight stops at the first failing step and says which one failed: "preflight: the record does not build - the gate stops here (feature 375 FR-004)", or "a research pointer does not resolve", or "`make <derived>` failed", or "`make quick` failed". It exits 1, and make done prints "GATE FAILED: preflight (fix it and re-run; nothing expensive has run)". No expensive phase runs. The fix is to repair the named step and re-run. The only escape is PREFLIGHT_OK="<reason>", which skips the phase. It is reason-floored and logged through LOGESCAPE to the guard census (375's sixth escape).
source: rust/gate/crates/measure/src/preflight.rs:363-368, 394-399, 419-425 (each stop); Makefile:79-80 (PREFLIGHT_OK); 375 T23 (specs/375-enforced-wave-process/tasks.md) and 375 plan.md Amendment 2
## Q6
kind: history
question: Why does `make done` begin with a phase of cheap checks that stops the gate on a failure, rather than running every phase and reporting all failures together?
answer: It was measured from 372's wave 106 (2026-10-10). That gate went red about six times, and every cause was one a cheap check finds: a file edited mid-gate, building-programs.md stale twice, stub pointers in found rows, and two untested lines. So feature 375 FR-004 / plan D14 put the derived files, the record and its pointers, and the quick tier first, stopping there on a failure, and added the tree check so that a gate whose tree moved while it ran reports no green.
source: 375 T23 (specs/375-enforced-wave-process/tasks.md); specs/375-enforced-wave-process/spec.md FR-004; specs/375-enforced-wave-process/plan.md D14; rust/gate/crates/measure/src/preflight.rs:5-8
## Q7
kind: history
question: The record build (`make record CHECK=1`) took 43 of the preflight's 51 s when it was measured. Why was it kept in the phase anyway, and what does 375's plan say must happen before a slower step is kept in the preflight?
answer: Amendment 2 to 375's plan (D14 as built) kept it on purpose. The spec lists the record among the derived files, and every other step takes seconds. The whole phase costs about a tenth of a gate, while a red it prevents costs a whole gate, so the slow step still pays for itself. D14 says "seconds" is measured, not promised (m:preflight-cost): if a step makes the phase longer, the measurement says which, and keeping a slower step in the preflight is put to a MODE 1 exception check.
source: 375 T23; specs/375-enforced-wave-process/plan.md D14 and Amendment 2 (m:preflight-cost)
## Q8
kind: history
question: 375 D14's preflight ran the quick tests with coverage over the changed engine lines. Why did that step leave the gate, and what alternative was weighed and turned down?
answer: 405 T47 (D25, amendment 6) measured it on 2026-10-21. The step cost 98 s and 107 s of each gate. Since 2026-10-20 the preflight had run 46 times and refused 8, and the coverage step accounted for only about 2 of those, one of them wrong. Meanwhile the gate's own 100% floor judges every changed line minutes later. So the step left the gate: the done recipe passed --no-coverage, and `make preflight` kept the step on demand. Reusing its pass inside the gate was weighed and refused, because the gate measures coverage over the full suite, which is a different run. (The Python step has since gone with pytest. The leftover `--no-coverage` flag and the `make preflight` help line are stale text, filed as 483 T60.)
source: 405 T47 (specs/405-engine-findings-from-385/tasks.md; plan-done.md "T47 - the preflight's coverage step leaves the gate", Approach item 4, item 6 and D25); 483 T60 (specs/483-process-ident-format/tasks.md)
## Q9
kind: history
question: 375 D14 ran the preflight ahead of the "already verified" short-circuit, so that even a verified tree regenerated its derived files. Is that still so, and what changed it and why?
answer: No. D14 put the preflight first because a stale derived file is invisible to the verified-done key. 449 T070 reversed that: the preflight stands aside on a verified tree, so `make done`'s already-verified path starts no test (SC-002's second half, m:done-unchanged-after). The Makefile now runs the preflight only when FULL is set or the tree is not verified-done.
source: specs/375-enforced-wave-process/plan.md D14; 449 T070 (specs/449-rust-codebase/archive/plan-done/004-T011-T86.md, "AN UNCHANGED TREE RUNS NO TEST"); Makefile:80
## Q10
kind: history
question: When a builder's `make quick` went red on a cheap check only after an engine build (twice in 483 T33's conversion), why was the fix a reorder of `_quick` rather than a separate fail-fast pass of cheap checks, and what did it buy?
answer: make already stops at the first red line of a recipe, so putting the cheap lines first is itself the fail-fast pass. A separate pass would run the cheap checks twice on every green. 477 T409 therefore only reordered `_quick`, keeping every check: text, size and ident checks first (md-size and process-idents early, since the trial met those), then the tree-wide ones, then the derived files, and `building-maps building-programs --check` last. It added no new setting, so no new PROCESS: value, and the Makefile comment cites the decision. A red on a planted escapes_backticked came back in 3.6 to 7.4 s, down from 23.7 to 62.2 s. The order is pinned by derived_quick.rs's order_problems.
source: 477 T409 (specs/477-lane-builder-followups/archive/plan-done/143-T408-T409.md, Decisions; specs/477-lane-builder-followups/plan-review.json T409-D1, T409-D3)

## Q11
kind: history
question: Why does the tree check let some changes through ("unseen") at all, and what widening of that set was weighed and refused?
answer: 405 T41 wanted the gate and the landing cohort to start as soon as the code is final and run beside the claims round, so a landing waits for the longer of the two, not both. On 2026-10-21 (T14), the claims round's docstring claims and records, none of which the gate exercises, were refused by the guard and voided a running gate (5 min of machine time, killed). D15 defined one predicate, "a move the gate does not see": the claims round's records and the active feature's records (no feature's plan.md, which spec-lint reads), plus a `.py` change whose semantic id was unchanged. Widening it to any file was weighed and refused: the stamp's own semantic id decides, so the gate's tree check and its stamp cannot disagree. The docstring-blind half later went with codeid.py (449 T247), so unseen is now judged on path and bytes alone.
source: 405 T41 (specs/405-engine-findings-from-385/plan-done.md "T41 - the gate runs beside the claims round", Approach items 4-6 and D15); 449 T247; rust/gate/crates/measure/src/preflight.rs:10-11, 156-173
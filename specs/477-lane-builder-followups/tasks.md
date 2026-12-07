# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (470 T86) T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after 470 T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T31 a snapshot batch whose red is the base's (477 T30's base_red, rust/gate/crates/lane/src/runner/run/snapshot/red.rs) still lands nothing: its changes wait on the main-<tip> repair (snapshot.rs quiet) rather than land past a red origin/main already carries; landing them needs the gate to excuse a red the base shows in the same units, as 464 T150 excuses base lint debt (lane-253: 3 changes held 24.4 min, red in rust/guard/shared/src/speckit/tasks.rs cover-run from dd2ebaec16)
      research: rendering
- [ ] T66 the tier review of batch lane-260: finding f332 (edge, on 5aa89e962a, 477 T64 T63; carried, not fixed in place, 468 T165) - T63's fallback reason "set down since its last start" is also given when nothing was set down: when `open_unqueued` failed (its error becomes an empty `g.unqueued`, `policy/ranked.rs:80-81`), and for a ready feature holding a queue of another form (`unqueued::features` drops it), which a bugfix or performance task brings into `unlisted_of`. Fix: say "set down" only when `set-downs.jsonl` has a row for the feature since its last start; name the queue of another form as its own reason, and otherwise give a reason that names no cause it has not checked.
      research: rendering
- [ ] T67 the tier review of batch lane-260: finding f333 (edge, on 5aa89e962a, 477 T64 T63; carried, not fixed in place, 468 T165) - T64's `already_open` matches the exact task set, so `queue-add T10 fix` is appended while `T02,T10 fix` is open (the retyped `mechanisms` fixture keeps that line). T64's line asks to refuse "a T= whose open entry is already in the queue". Fix: refuse when the new entry's tasks overlap an open, not-built entry of the same kind, naming that line.
      research: rendering
- [ ] T68 [bugfix] a check bundle's page images from two sources with the same file names overwrite each other (pdf-p2, pdf-p15, pdf-p16 in 454 C3's quote-check bundle, 2026-12-07; the session renamed them by source by hand) - name each bundled page image by its source key as well as its page
      research: rendering
- [ ] T69 [bugfix] make apply-edits rewrites a source's British spelling inside a quotation: `centre` became `center` in Ng 1980's quoted sentence, 0354's notes (454 C3, 2026-12-07; restored by hand with Edit) - the house-style pass must stop at quoted source text, as house_style_hooks.rs does, in apply-edits' write path too
      research: rendering
- [ ] T70 the tier review of batch lane-261: finding f336 (edge, on cfc99f5ad6, 477 T65; carried, not fixed in place, 468 T165) - `kept_deletion` treats a file as "deleted by the base" whenever `before` lacks it and the commit's parent holds it. It never asks whether the base ever held the file. Example: a builder starts from staging, edits a file the landing tree has not received yet, and the modify/delete conflict is resolved as a deletion. Before this change that dropped edit was refused; now it passes verification silently. The task line asks to count as resolved "a deletion the resolution kept", which means the base deleted the file. Fix: also require the merge base of `before` and `sha` to hold the file, and add a test where the base never held it.
      research: rendering
- [ ] T71 [bugfix] builder-brief-hooks lets the coordinating session's notes under a brief ask a builder to run coverage, against the GM's 2026-11-26 ruling that a builder runs none (scripts/container/builder/common.md): on 2026-12-07 the session asked it in 4 dispatches (479 T09 closing half, T15 closing half, T10 closing half, T13 closing half), each from its compacted summary's 'prove 100% coverage', and one builder spent the run. Refuse a builder dispatch whose text outside the block asks for a coverage run (make crate-checks, make coverage, a line-coverage proof), except where the marker's job is a batch gate's coverage repair; the message quotes the ruling and says the landing tier measures coverage; escape COVERAGE_ASK_OK="<why>". Red-first, guard suite and message
      research: rendering
- [ ] T72 [bugfix] the coordinator's (switch home's) scripts/gates/l7r-gate.sh runs develop's tools build against whatever its tree has checked out, with nothing saying so: on 2026-12-07 at staging 64c5a43296 a check process-idents run there printed 8 false problems (develop 7462489ea4's build had 479 T22's reader but not T25's, judging T25's re-keyed baseline), and the session filed and dispatched a [blocking] task (479 T30, withdrawn). When the tree's checked-out sources differ from the tools build's commit in a crate the command runs, build the tree's own (or refuse, printing the L7R_GATE_TARGET line that does), never judge silently with the other build. Red-first in its suite
      research: rendering
- [ ] T73 test-l7r-guard.sh red 26 of 159 in the correctness tier's tree only (check-1591, check-1592 twice; kept logs /diagram/.git/l7r-hooks-failed/20261207T08*-l7r-guard.sh-*): every failing check reads build.log, which holds none of the detached build's stderr (E0308, the lld fix, the link-heal lines) though the fake cargo ran; green 159/159 in pool tree b4 at the same scripts (direct, hookrun.sh --suite, make hooks-changed, with L7R_GATE_TOOLS=1 too); first red at the first snapshot holding 477 T45 (cda05a2f47, scripts/hooks/l7r-guard.sh), green at check-1582/1583 - find what the tier's environment changes (repair r315)
      research: rendering
- [ ] T74 [bugfix] 477 T72's switch-home check (3764c7c943, scripts/gates/l7r-gate.sh) compares only the command's own crate between the tree's checkout and develop's tools build, so a change in a crate it builds on (core, tree, the guard's shared crates) is still judged silently by develop's build: compare every crate in the command's dependency closure (cargo metadata, or the build's own fingerprint), red-first with a shared-crate case
      research: rendering
- [ ] T75 [bugfix] 477 T71's coverage-ask rule (e8166c3161, builder_brief_hooks.rs) reads only the notes below the block's REPORT line, so a coverage ask written above the BUILDER-BRIEF marker still reaches the builder: read every line of the prompt outside the block (from its marker to its REPORT line), red-first with an above-the-marker case
      research: rendering
- [ ] T76 [bugfix] spec-cycle's ledger rows go unwritten: make ledger-owed AGENT= lists none of a spec-cycle's spec-fidelity passes, under its own session id or the coordinator's, so it writes no dev/review-ledger.md row. Twice on 2026-12-07: 479 amendment 3 (1 pass, 3a99c15f17) and amendment 4 (4 passes, 696e4717ec). Find which id a nested agent's (spec-cycle -> spec-fidelity) transcript is filed under, and make ledger-owed read it; then write the 5 owed rows. Red-first
      research: rendering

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
- [ ] T83 the tier review of batch lane-265: finding f342 (edge, on f9654c45f7, 477 T79; carried, not fixed in place, 468 T165) - `answered` in `snapshot/red/hand_ins.rs` treats the merge's repair as handed in whenever any `done` line has `repair_of` naming the `main-<merge>` entry. It never checks that this commit is in the snapshot's chain; the test `a_red_merge_whose_repair_was_handed_in_...` even uses commit `"f".repeat(40)`, which is in no chain. A repair handed in after the snapshot was cut, or a merge last in the chain (`whole`, with no hand-in after it), therefore gets main's own red (for example `hooks l7r-guard.sh`) filed as a "hand-ins'" repair at staging's tip. That repair is ranked first of all, and a builder is dispatched to fix a red the pending repair already fixes. Fix: count the merge as answered only where the done line's commit is in `snap.chain` after the merge; otherwise file main's red as before (`main_red`, filed once).
      research: rendering
- [ ] T84 the tier review of batch lane-265: finding f346 (edge, on b5f106b504, 477 T82; carried, not fixed in place, 468 T165) - T82's last decision names a known defect and leaves it unfiled. Since check-1595 the correctness tier skips `test-l7r-guard.sh` as "unchanged since green", on a green stamped outside the tier, so a red seen only in the tier stays hidden. That has already happened from check-1595 on. Once an outside green stamps the suite again, the diagnostic T82 adds can never fire in the tier, which defeats the task line's "so the next tier red names its cause". The plan's T82 section still has the template in its "Found and left?" item. Fix: file the stamp rule as its own task (`make task-add`) and name it in T82's "Found and left?" item.
      research: rendering
- [ ] T85 [bugfix] a lane fix-up's hand-in (builder-done's push-checks) runs develop's tools build against the batch's tree, so a check develop has gained since the batch was cut reads data the batch lacks: lane-265's fix-up r324 mended its 3 reds (crate-checks green) yet was refused with check-measurement-doc 241 problems - develop carries T33's check and dev/measurement-ruled-out.jsonl, the batch (base 4a5363fdae) has T33 4b46564630 without the jsonl that T33's re-hand-in f4e4bb2a5f (r323) adds. A fix-up's checks must run with the batch's own tools (or only the delta's checks), red-first with a check added to develop after the batch's cut
      research: rendering
- [ ] T86 [bugfix] guard_file_hooks.rs let a builder's first `sed -i` on the root Makefile through and refused a second of the same shape (477 T84's builder, report /diagram/.git/l7r-reports/477-T84.md): find which form slips past the Makefile's guard, red-first with the passing form
      research: rendering
- [ ] T87 make rust-test and make builder-checks said 'test unchanged on rust/guard/shared - its last green result stands' in /diagram/.worktrees/b2 after 477 T86 changed rust/guard/shared/src/tree/bind.rs and tree/tests/binds.rs, with no whole run of that crate since (only ONLY= runs, said not kept); L7R_RUST_FRESH=1 ran it, 1045 passed - find which kept key (rust/gate/crates/rustc/src/rustc/kept.rs Verdict::ask, or across.rs) stood over a changed source; red-first with the stale stand
      research: rendering
- [ ] T88 [bugfix] the pages tree (/diagram/.worktrees/pages, 476 step 11) has no hand-in route: make file-staged there refuses ('a linked tree, not the clone ... a builder's tree hands in by make builder-done'), and page sessions are no builder, so 454's 34 research commits (S3-S5, C3-C5) sat only in that tree until the coordinator carried them by hand (merge 04cbd6f2da, filed as 0f5299d561, 2026-12-07). A page-session queue's end should file its tree's commits onto staging itself (or file-staged accept the pages role tree), and sync the tree before the next queue, red-first with a pages-tree filing
      research: rendering
- [ ] T89 rust/gate/crates/land/src/land.rs stands at 998 lines, 2 under the 1,000-line bar: 477 T88's --file-pages arm (+4) took it to 1,002 and was folded into the --file-staged arm instead; split land.rs's cli_held verb dispatch (the --unfinished ... --keep arms, lines ~818-900) into a directory-module before the next arm is added
      research: rendering
- [ ] T90 hand-in verify (land/carry.rs missing, carry/apply.rs verified) reads a conflict resolved to the base's side whole as the change dropped: 477 T88's r325 hand-in, its land.rs dispatch moved by 477 T89 into land/verbs.rs, refused 'does not hold the applied commit's land.rs' until a comment edit made land.rs differ from the base; a resolution that moves the change to another file needs a road (a ruled path, or the resolver naming it)
      research: rendering
- [ ] T91 make rust-test's 'test unchanged on <crate> - its last green result stands' names no time or run the green was kept by (rust/gate/crates/rustc/src/rustc.rs, kept.rs Verdict::keep): 477 T86's builder read a stand on its own builder-checks run 1 green (12:48:29-34Z, its test lines hidden by tail -8 under a file-scale red, the log then overwritten by run 2) as stale and filed T87, which found no stale key - say when the standing key was kept (e.g. the kept file's mtime) on the line
      research: rendering

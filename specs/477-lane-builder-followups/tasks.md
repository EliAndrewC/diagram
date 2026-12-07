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
- [ ] T63 make builder-next's pass-over reason 'its feature is not put forward (not open and FAITHFUL, or set down)' names three conditions in one, so the session misread it for 479 T14 and T17 on 2026-12-07 (479's last verdict FAITHFUL, the feature queued): the cause is 479's spec Status opening 'Draft - taken up', which unqueued::ready reads as not open, so only queue.txt lines are offered - by design per 479 plan D24 (T14 is DEFERRED and never queued; T17 needs make queue-add); name the one that holds (Status <word>, last verdict not FAITHFUL, set down) in the reason (rust/guard/shared/src/builder_queue/policy.rs unlisted_of, unqueued.rs ready)
      research: rendering
- [ ] T64 [bugfix] make queue-add appends a second identical line for a task already queued: 479 T18 run twice (2026-12-07 ~05:35Z; the first printed a FLAG about KIND=fix, read as a refusal, though it had written the line) left 'T18 fix ... waits=T17' twice in specs/479-process-idents/queue.txt; refuse a T= whose open entry is already in the queue (naming its line), and make a FLAG say plainly the line was written
      research: rendering
- [ ] T65 [bugfix] a builder's hand-in resume refuses a modify/delete conflict resolved by keeping the base's deletion: rust/gate/crates/land/src/land/carry.rs missing() reports the deleted file 'not held', and only a rule's '.resolved' line exempts it - met by 479 T18 (scratch 0bb1beb9ab, 2026-12-07), worked around by git update-ref -d and a fresh hand-in; count a deletion the resolution kept as resolved
      research: rendering
- [ ] T66 the tier review of batch lane-260: finding f332 (edge, on 5aa89e962a, 477 T64 T63; carried, not fixed in place, 468 T165) - T63's fallback reason "set down since its last start" is also given when nothing was set down: when `open_unqueued` failed (its error becomes an empty `g.unqueued`, `policy/ranked.rs:80-81`), and for a ready feature holding a queue of another form (`unqueued::features` drops it), which a bugfix or performance task brings into `unlisted_of`. Fix: say "set down" only when `set-downs.jsonl` has a row for the feature since its last start; name the queue of another form as its own reason, and otherwise give a reason that names no cause it has not checked.
      research: rendering
- [ ] T67 the tier review of batch lane-260: finding f333 (edge, on 5aa89e962a, 477 T64 T63; carried, not fixed in place, 468 T165) - T64's `already_open` matches the exact task set, so `queue-add T10 fix` is appended while `T02,T10 fix` is open (the retyped `mechanisms` fixture keeps that line). T64's line asks to refuse "a T= whose open entry is already in the queue". Fix: refuse when the new entry's tasks overlap an open, not-built entry of the same kind, naming that line.
      research: rendering
- [ ] T68 [bugfix] a check bundle's page images from two sources with the same file names overwrite each other (pdf-p2, pdf-p15, pdf-p16 in 454 C3's quote-check bundle, 2026-12-07; the session renamed them by source by hand) - name each bundled page image by its source key as well as its page
      research: rendering
- [ ] T69 [bugfix] make apply-edits rewrites a source's British spelling inside a quotation: `centre` became `center` in Ng 1980's quoted sentence, 0354's notes (454 C3, 2026-12-07; restored by hand with Edit) - the house-style pass must stop at quoted source text, as house_style_hooks.rs does, in apply-edits' write path too
      research: rendering

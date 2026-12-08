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
- [ ] T122 a declared read reruns its whole crate: give the tests that read the tree a key of their own so a moved read reruns only them - 3,488 test runs over compiled-nothing builds, 32,844 s since 2026-11-27 (checks 9,072 s, task 8,414, lane 4,217, guard/shared 4,147, guard 2,646); price per-test reads before building (dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T151 lane: T146's other half, left on the round arbiter's ruling ask:lane-292-record-gate (no tooling fix for one occurrence) - a first-pass row naming no change and no file (lane-292's record gate, runner/run/unowned.rs's stop) leaves the batch open and every later hand-in restarts the runner into the same refusal (lane-292 attempts 1-3, 22:49-23:02, /diagram/.git/l7r-lane/attempts/lane-292-{1,2,3}.log; then 13 min of lane-hold, lane-end, lane-release); keep such a batch waiting until record-owed answers the units its row named - ask the arbiter again with this measured cost first
      research: rendering
- [ ] T178 the tier review of batch lane-324: finding f385 (edge, on f0f39fff28, 477 T175; carried, not fixed in place, 468 T165) - `chained` carries a `Superseded` dependency ahead on the strength of `superseded_all`, which only says a later hand-in of its task exists in the pool. That is not "its repair is in", the reason the decision gives for carrying it. If that later hand-in is not in this batch (put off by `held::put_off`, cut behind a held hand-in by `form`'s `take_while`, or itself ejected), the ejected change is carried with nothing to answer its red, and is ejected again with its dependent. Fix: carry a superseded dependency ahead only when a hand-in superseding it is in this batch (the formed list or already carried), otherwise make the dependent wait as for any other state; add a test with the repair put off.
      research: rendering
- [ ] T193 the tier review of batch lane-328: finding f394 (edge, on f90e39e56b, 477 T187; carried, not fixed in place, 468 T165) - A task landed unticked from the snapshot's box leaves no record that its tick is owed; it is only said once in the landing's output (the builder's report: "A lane line or owed record for it is not built"). The box stays open on staging and develop, and on main once main takes the filing. So the work is landed while the box reads as open work that the scheduler can hand out again, and nothing prompts the `make tick` the ruling names. Fix: write an owed-tick record when such a task lands (a lane log line, or a queued tick), and have it applied, or at least surfaced, once main holds the box. Pin it with a test that the record is written and then cleared by the tick.
      research: rendering
- [ ] T197 a task BUILT INSIDE another (484 T03, 'Built here' in T13's section) is never met as a queue wait on develop: rust/guard/shared/src/builder_queue.rs's develop rule (477 T61) reads the waited task's own done commit, and a built-inside task has none, so 484 T04 and T05 (waits=T03) sat 'waiting on T03' for 9h42m while T13's ac4e4b9106 stood on develop, and make queue lists T03 itself READY; a built-inside task's wait should be met by its host's done commit on develop
      research: rendering
- [ ] T206 make builder-next and builder-brief for repair r385 (477 T202, ejected from check-1924) printed CRATE="docs/generated/make-targets.html named by rust/gate/crates/checks docs/guidance/research/... specs/477-lane-builder-followups/tasks.md" - the repair's crate list is cut from the red's text, so file paths and words reach make builder-checks CRATE=; derive it from the crates holding the failing files
      research: rendering
- [ ] T215 a held-back filing keeps the clone's commits out of staging's ancestry: 3891dc7f55's filing said '432 commit(s) of the clone filed' (rev-list staging..HEAD), since held::without gives staging a one-parent commit and held::kept leaves the clone's own commits beside it; staging..HEAD, which builder_tree/settled.rs reads as unfiled, grows with every held filing until the held directory files (rust/gate/crates/land/src/land/file_staged/held.rs) - measure whether settled.rs or the count misleads, and say only the clone's commits staging lacks by content
      research: rendering
- [ ] T216 a batch's tier review dispatched twice: lane-331's runner tier-cycle (lane.jsonl 17:56:14Z, spec-fidelity 870 s) and the session's own tier-cycle (993 s, 6.95M tokens in) both reviewed and recorded it (findings.jsonl 18:11:01Z f398-f403 and 18:18:15Z f404; the second overwrote lane-331.reply.md) - the Agent-dispatch hook should refuse a session tier-cycle for a batch whose runner tier-cycle is running or recorded
      research: rendering
- [ ] T217 make builder-done accepts a fix hand-in whose message says the rest of its work was filed as other tasks ('filed as T32-T39', 484 T05 d85b193ce5) but has no Leaves open: line, as completing its task - rust/gate/crates/land/src/land/hand_in/completes.rs should refuse or warn on 'filed as T<n>' with no Leaves open: (seen by 484 T46)
      research: rendering
- [ ] T219 builder_tree/settled.rs's drafts (the start-base origin count, dormant since 2026-11-29T08:46Z) counts every merge in staging..HEAD, so each held filing's own held::kept merge refuses every handout there: the clone today, staging..HEAD 14 = 7 kept merges + 7 spec-only commits, would refuse with 7 where by content 1 commit (df4f117660, 482's held drafts) is lacked - count by content as file_staged/lacked.rs does (477 T215)
      research: rendering
- [ ] T221 a filing reached staging twice: 477 T220's task line and plan section stood twice at 1cce64d821 (tasks.md lines 43 and 45, plan.md 438-465 and 466-493), so check-1935's spec-lint refused 'task id T220 is taken' and develop stayed at c1f8eeffd7; the session removed the copy by hand - file-staged's content merge laid the same new block twice
      research: rendering
- [ ] T222 land crate's take_main/base/tests.rs two_ticks_numbering_their_archive_parts_alike_merge_with_the_later_sides_part_renumbered fails at line 251 on staging's a644898cec itself (3 of 3 runs, found by 477 T219): archive/INDEX.md lacks the row for tasks-done/005-T92-T92.md or still names 003-T92 after the archive merge renumbers the part; the index.json asserts above it pass
      research: rendering
- [ ] T224 refiled (477 T220 was filed twice by a double merge, and both copies were then removed): the correctness tier's promotion ticks (477 T198) fail as a whole when staging does not merge cleanly with the tick commit - check-1933 promoted 7 hand-ins (477 T208, T210, T212, T214, T218, 484 T45, T47) and ticked none ('refs/heads/staging a644898cec does not merge with fed83baaca cleanly'), leaving 7 hand ticks to the session; make the tick on staging's tip or retry after the conflict
      research: rendering

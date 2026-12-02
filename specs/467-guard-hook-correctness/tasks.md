# Tasks - feature 467, guard and hook correctness: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 27 boxes, false refusals and misses in the guards (the shell walk, make-only, the Python-program reader, shared::tree, gate-write), renumbered T01 to T27 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 467 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `467 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T25 (462 T541) the gate-write guard frees more held heredoc commits by expanding a variable assigned a literal earlier in the same command (S=/tmp/x; cat > $S/f <<EOF ... git commit ... EOF): 18 of the 149 commands still held, left by 451 T531; rust/guard/src/guards/gate_write_hooks/inert.rs
      research: rendering
- [ ] T26 (462 T576) make-only refuses a command that only NAMES a guard binary's path: a shell loop doing `b=$d/tool/l7r-guard; [ -e $b ] && stat -c %.Y $b` over ~/.cache/l7r-cargo-target/*/ was BLOCKED as 'a Rust binary run directly rather than through make' (rust/guard/src/guards/make_only_hooks.rs; observed 2026-11-28 by 462 T573's builder reading the targets' file times, one refusal, worked around by a script file) - a mention read as an invocation: the path is an argument of stat and of a test, never a command word
      research: rendering
- [ ] T41 tree/bind.rs reads no array-element or += assignment of a name as one: D=/s/y; D=/s/z; D[0]=<mirror>/x; touch $D/f from /tmp writes the mirror's x/f in bash (D[0] is D), but the walk binds D to /s/y and /s/z only (ASSIGN in tree.rs matches NAME= alone), so the mirror write passes; found by 467 T20, which reads D[0]= and D+= inside a brace group (flat's assigns_in) but not bare; red first on the bare shape
      research: rendering
- [ ] T42 spec-cycle commits dev/review-ledger.md whole: two cycles side by side in one clone each append rows to the one working-tree ledger, so a cycle's pathspec commit of it still carries the other's uncommitted rows (rust/guard/src/guards/spec_commit_hooks.rs allows the ledger to spec-cycle; .claude/agents/spec-cycle.md step 5) - stage only its own hunks, or give each cycle its own ledger file merged at landing
      research: rendering
- [ ] T45 lane-73 review f119 (97d600c159, 467 T02): T02 landed before 467 T17 (2d82aac1b2, handed in) that it waits on, so walk_scripts carried T17's known false refusals into gate-write's and make-only's script-file route; once T17 lands, replay T33's window corpora (#68, #69) and the T93/T51/T118 shapes through both guards and pin #305 and #309 in their tests
      research: rendering
- [ ] T46 pages/src/runner.rs 211, 265, 384: the page-session runner's create_dir_all and File::create error paths are untested (r113's coverage reds, 2026-12-01)
      research: rendering
- [ ] T47 a builder handed a tree at develop for a task whose file exists only in a staging-held done commit (467 T35 on T10's bca9d10f30, rust/guard/shared/src/tree/cdpath.rs) must carry it by hand (make carry-stacked), and the hand-in's verified end (rust/gate/crates/land/src/land/carry.rs missing()) then refuses 'the working tree does not hold the applied commit's rust/guard/src/guards/make_only_hooks.rs' because staging rewrote T10's change there (467 T11): the handout should build on the staging commits a task's file needs, or missing() read a carried predecessor's change as the base's; answered for T35 by a .resolved line, found 2026-12-01
      research: rendering
- [ ] T48 A builder's tree is handed out at develop while the code its task fixes stands on staging only (467 T34, 2026-12-01: with_argv was 467 T06's, e331bb6a93, on staging, 71 commits past develop e34d1e82f1): the builder applied T06's rust delta uncommitted to have the function at all, and the hand-in's verify (land/carry/apply.rs verified, carry.rs missing) then refused 'the working tree does not hold the applied commit's rust/guard/shared/src/tree.rs' - a file whose only change staging already held - until the scratch ref was dropped and the hand-in run fresh from the staging base; make builder-tree (or the queue's waits) should start such a task's tree where its code stands, or the verify count a path resolved by hand to the base's own text as kept
      research: rendering
- [ ] T49 make hooks-changed selects a shared module's DIRECT readers only (467 T38, rust/guard/src/suite_tools/deps/own/readers.rs): a guard reaching it through another shared module (spelled -> tree -> make-only) is left to the crates' tests and the promotion's full run; the closure over shared modules selects 55 of 60 guard modules (it reaches log and session), depth 1 sans protocol/log/session 23-44 (measured 2026-12-01) - measure whether a regression ever slipped through an indirect reader before widening
      research: rendering
- [ ] T50 staging's rust/guard/shared/src/tree/marks.rs (467 T18) is not rustfmt-stable: make builder-checks' format step reflows the trailing comment at line 286 ('// the root's own names are listed...') under the line before it on every run, so each builder whose tree carries the shared crate gets a 1-line marks.rs diff to undo by hand (seen twice in 467 T37, 2026-12-01); move the comment above its statement or onto its own line
      research: rendering
- [ ] T55 main's coverage debt make crate-checks names on lane-75's tree and no lane repair named (r120, 2026-12-02): lane review.rs 339, runner/run.rs 297-301, run/fixup.rs 306, fixup/late.rs 40 49 93-99 (468 T40's late reply untested), snapshot/review.rs 404, stream.rs 192 203 286 295, stream/root.rs 32 47 54; guard builder_confine_hooks.rs 59-63 82, spec_commit_hooks.rs 25 lines, readme_hooks/tests.rs 227 231, suite_tools/deps/own/readers.rs 59; guard/shared context.rs 29-46, shape.rs 174-209, tree/bind.rs 12 lines, tree/program/parse.rs 77-80, uses.rs 108 143 155, builder_queue.rs 435, facts.rs 193, freeze.rs 94, tree.rs 253, program.rs 174; measure book/gates.rs 79, book/loops.rs 99, tier_tests.rs 399-400, warm.rs 148; land carry/apply.rs 123, carry/overlap.rs 125, hand_in/fixup/later.rs 78 117, ready/tests.rs 379
      research: rendering
- [ ] T56 test-gate-write-hooks.sh reads 13 cases let through when the guard binary rebuilds inside its fake gate's 30 s sleep: twice red (passed 34, failed 13, every refusal case) on a first run after an edit of rust/guard, green on a warm rerun (24.1 s); tests/hooks/test-gate-write-hooks.sh, make guard-messages SUITE=gate-write-hooks (467 T25, 2026-12-02)
      research: rendering
- [ ] T57 [blocking] finish the open units r149 left (lane-99 superseded mid-pass, 2026-12-02; carried as 08998bddfa): measure lint (sampler/adjust.rs decide_owed 138/100 lines, mirror.rs:142 format! appended), coverage of rustc lint/fix.rs:51-54, land pull_tasks.rs:66 and bundle helpers.rs:196, and two lane fixup::halved tests failing (2 fixup lines where 1 is wanted); r149's unchecked fixes for all but the lane tests are in the session scratchpad's r149-unverified.patch - take them as a head start and run each to green
      research: rendering

# Tasks - feature 524, 523's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t02-to-t16.md`
- `tasks/02-t18-to-t20.md`
- `tasks/03-t23-to-t48.md`
- `tasks/05-t54-to-t70.md`
- `tasks/06-t75-to-t73.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T79 [bugfix] [kind: local/tooling] the staging-conflict check of make rust-test and make builder-checks gives up in a tree with uncommitted work: 'git update-index refused the stages' (rust/gate/crates/land_carry/src/carry/foresee.rs:114) and once exit 124, in b6 on 2026-12-24 (491 T52's report); the checks then go on with the conflict unasked
      research: rendering
- [ ] T82 [bugfix] [kind: local/tooling] the pair guard's cached engine key never refreshes: engine_key (rust/guard/run_state/src/guards/pair_hooks/state.rs) keeps <tree git dir>/pairing-key until a .py under l7r/ or pool/ is newer, and git ls-files counts 0 such files (2026-12-24), so a review of a unit with no snapshot is recorded at an old key; ask the engine's Rust sources and specs instead
      research: rendering
- [ ] T83 [kind: docs/tooling] two texts still say neither the gate nor the review runs alone, against REVIEW_ON_GREEN_GATE.gate_as_typed (383 FR-003): the printf opening make verify's recipe (Makefile) and docs/guidance/engine/loop.md, The paired gate
      research: rendering
- [ ] T80 [kind: local/tooling] make verify's printed line no longer says to send the review agents in one message (REVIEW_ONE_UNIT_PER_DISPATCH.sent_together): scripts/gates/review-tree.sh line 219 says 'dispatch <n> review agent(s), ONE PER UNIT' and not that all go in one message, or 4 or more as one check-wave workflow (docs/process/reviews/part-1.md); 0 dispatches of the 30 days to 2026-12-24 were logged serialized, 1 was dispatched
      research: rendering
- [ ] T81 [kind: local/tooling] the pair guard counts a review dispatch with no UNIT: line by its maps alone, so a glyph-check or size-audit asked in prose for two elements of one map passes as one unit (REVIEW_ONE_UNIT_PER_DISPATCH.one_unit_each): units_named and maps_named in rust/gate/crates/reviews/src/reviews/prereq.rs; the one dispatch logged in the 30 days to 2026-12-24 was such, glyph-check:kuwabata
      research: rendering
- [ ] T94 [kind: local/tooling] README_WRITTEN_BY_GM.unresolved_refused: no test holds a README in double quotes at a place the walk cannot tell, so process-drift in the close-out of 523 T87 could not settle rust/guard/command_rules/src/guards/readme_hooks.rs::written#README_WRITTEN_BY_GM@2 (the arbiter accepted it with this row owed). No wrong outcome: a redirect, a cp and a tee to a quoted $D/README.md after read D are each refused, observed 2026-12-24, method: the calls sent through tests/hooks/readme-hooks.sh pretool with CLONE_MAIN=/repo. Pin the three in rust/guard/command_rules/src/guards/readme_hooks/tests.rs, and say in the comment of written that the segment shows a quoted path without its quotes
      research: rendering
- [ ] T97 [kind: local/tooling] PORT_DEFERRED_REVIEWS_RECORDED: the code disagrees with the decision's text, which stands (process-drift in 523 T82's close-out): docs/process/reviews/part-1.md::WHICH review is owed: its OCCASION (feature 294, GM 2026-10-01)#PORT_DEFERRED_REVIEWS_RECORDED - the glyph-check row says a push redraws each live hamlet not current and refuses where that redraw fails, with no rust-only exception, and names the wait only for the settlement-review; decided: records each unit it sets aside - and a hamlet whose draw failed, with its elements at the base; fix: code (the row should say that at rust-only a hamlet's glyph-check waits too, and a failed hamlet redraw is recorded and refuses nothing); effect: a builder at rust-only reads that a hamlet's glyph-check or failed redraw holds the push, and works on it before landing when the gate would let it go
      research: rendering
- [ ] T96 [kind: local/tooling] the idle check's behaviors no card rule of SESSION_SET_DOWN_CHECKED names (524 T53): a builder read as running with no live work and a transcript silent past STALL_SECS (600 s) is named once, through any hold; the looks again each RECHECK_SECS (60 s) to WAIT_SECS (2,400 s) and the hand-on past it; make builder-status, the same reading; and the block that names the GM's ruling where only parked stages are left - give each its rule there or in another ident by docs/process/placement-checklist.md; rust/guard/shared/set_down/src/guards/set_down_hooks/{idle,stalls}.rs, set_down_hooks.rs (verdict)
      research: rendering
- [ ] T93 [kind: local/tooling] a ruling is owed on which files owe a green make done at the push: PUSH_NEEDS_GREEN_GATE's old decision asks it of engine code alone, while the code asks it of data too - the pool's .json, .svg and .notes.md, legacy-hand-authored-pool's .json and l7r/diagram/buildings/types.json (rust/gate/crates/tree/src/stamp.rs diagram area, rust/gate/crates/tree/src/delta.rs ENGINE_DIRS); 449 T218, T223, T224 and T231 added them as defects found, no ruling of the GM's names them, and 130 FR-008 has a pool map's .notes.md as no engine code; ask the GM: keep them, and the card's unstamped_refused then says so with his words in history.md, or take them out of both lists (found by 523 T83's close-out)
      research: rendering
- [ ] T98 [bugfix] [kind: local/tooling] the main-tree guard refuses, as naming the mirror, a write of the project's records in the git common directory that no .git/l7r-<name>/ holds: .git/page-sessions/ (the page runner's $L7R_CONTINUE and run logs) and a tree's own .git/worktrees/<tree>/ logs (make guard-log GUARD=main-tree SINCE=2026-12-17 EVENT=blocked: most of the 64 refusals, 2026-12-24); RECORDS in rust/guard/shared/tree_walk/src/tree/class.rs knows the l7r- prefix alone (485 T157) - git's own files there stay the mirror's
      research: rendering
- [ ] T99 [bugfix] [kind: local/tooling] the main-tree guard takes a scratch git repository inside a tree for the mirror: standing in /diagram/.worktrees/b6/494-t96-x, a repository of its own, rm -rf of it was refused (clone-missing, then named-main, 2026-12-20T15:12:49Z), since mirror() in rust/guard/tree_rules/src/guards/main_tree_hooks.rs asks the layout of the shell's own repository, not of the project
      research: rendering

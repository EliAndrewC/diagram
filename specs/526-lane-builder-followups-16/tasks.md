# Tasks - feature 526, 524's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [kind: docs/tooling] [procedure: close-out] the close-out of 524 T59, the conversion of `SPEC_VERDICT_READ_ONCE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T02 [kind: docs/tooling] [procedure: close-out] the close-out of 524 T53, the conversion of `SESSION_SET_DOWN_CHECKED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T03 [detection] [kind: local/tooling] PUSH_NEEDS_GREEN_GATE: a full make hooks-test stamps the guards' area beside suites kept across a fix-up, green in the lane's red attempt and not run on the fixed code (Makefile hooks-test, lines 505-506, repair r259), told as a fault in docs/process/PUSH_NEEDS_GREEN_GATE/why.md under stamped_on_green; bring it under the rule (each gate stamps what it ran over on success) without the landing refusing the push it just gated, then take that sentence out of why.md (old_rules_kept finding of 523 T83's closing format run)
      research: rendering
- [ ] T04 [detection] [bugfix] [kind: local/tooling] an Edit or Write call that names a file of the mirror (/diagram outside its trees' directories) meets no guard, against SESSION_WRITES_IN_OWN_TREE's named_refused: rust/guard/tree_rules/src/guards/main_tree_hooks.rs matches Bash alone, and routed in rust/guard/upkeep/src/guards/clone_sync_hooks.rs takes only the coordinator's tree and .clones/; found by reading the code 2026-12-24 (524 T56), no such edit observed
      research: rendering
- [ ] T06 [kind: docs/tooling] [procedure: close-out] the close-out of 524 T56, the conversion of `SESSION_WRITES_IN_OWN_TREE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering

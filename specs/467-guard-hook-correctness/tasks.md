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

- [ ] T60 [bugfix] the no-poll guard's ceiling rewrite breaks a for loop: a POLL_OK wait of the shape bash -c 'for i in $(seq 1 30); do ...; sleep 30; done' was rewritten to 'for i in $(seq 1 30) || { [ ... -ge 5400 ] && { echo WAIT TIMED OUT ...; exit 4; }; }; do', a bash syntax error (exit 2; 2026-12-05 ~18:55Z, the coordinator's retry of make tiers SET=land-tier-checks=fixup-partial); insert the ceiling inside the loop body (or into a while condition only), never into a for header; red-first on that exact command
      research: rendering
- [ ] T61 the no-poll guard's other loop-word readers still take while/until/for after any blank, prose included: shared::wait's LOOP_KW and no_poll_hooks/pace.rs's LOOP_AT ((?:^|[;&|\s(])(?:while|until|for)\s) read 'waiting until it lands' as a loop head, so sleep_in_loop and the pace reading can call a reason's words a loop; 467 T60 moved LOOP_HEAD and FOR_HEAD to a command position (at_command! in rust/guard/shared/src/wait.rs) and left these two
      research: rendering

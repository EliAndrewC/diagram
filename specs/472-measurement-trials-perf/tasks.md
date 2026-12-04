# Tasks - feature 472, measurement trials and performance: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 11 boxes, the long-running measurements and the perf tasks with their benefit estimates, renumbered T01 to T11 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 472 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `472 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T38 the tier review of batch lane-147: the fix-up 352300657f's own finding f204 (scope, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The change to `rust/gate/crates/land/src/land/hand_in/fixup/later.rs` (`running()` now treats any `run` or `beside` line of the attempt as ending it, wherever it stands) is a behavior fix that no finding names, in a file outside the batch's own changes (b6cd01f9e6, 47ac812ad8 and 91d66134d5 touch only the rustc crate and specs). The commit files it under no feature or task ("Feature -"). The fix itself looks right and has a test, and it freed a real hold: r196's hand-in was refused because of the re-owed early line at 15:42:46, written after the beside line at 15:37:58. The fix: file it as its own task with its own entry, so it has a box and a record instead of riding inside a fix-up.
      research: rendering
- [ ] T39 the tier review of batch lane-147: the fix-up 352300657f's own finding f205 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The same `later.rs` fix now reads `run` and `beside` lines from BEFORE the early line (`lines.iter().any(gate_end)`). That is only safe if each attempt file belongs to one gate run, and beside files do not. In `/diagram/.git/l7r-lane/lane.jsonl`, 13 batches reused `<batch>.beside-1.log` for a second beside gate (the fix-up check's): lane-108, 110, 114, 120, 123 to 128, 136 and 143, plus one more not printed. So an early `fixup` line written while that second gate runs would be released at once by the first gate's `beside` line, and the hand-in would go through while its gate still runs, which is the failure 468 T28 holds against. Today this cannot happen, because a fresh early owe needs the batch's one fix-up still unasked (`stream.rs`). The fix: only count a gate line that ended the run this early line belongs to. For example, stamp the early line with its gate's `t0` and match it against the `beside` or `run` line's `t0`, or give the check's beside gate its own file name.
      research: rendering

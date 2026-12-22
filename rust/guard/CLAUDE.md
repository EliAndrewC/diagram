# `rust/guard/` - the guards on Claude Code's tool calls (feature 449 phase 1)

One binary, `l7r-guard`, replaces the repository's 44 shell guards one task at a time (`specs/449-rust-codebase/tasks.md`,
T006-T049): Claude Code calls it once a hook event through `scripts/hooks/l7r-guard.sh` (T004), it reads the input once and runs
every guard's check in a fixed order, and merges their answers by `specs/449-rust-codebase/contracts/guard-protocol.md`.

**Where a guard stands** (494 T41, 501 T46): `l7r_guard` (`src/`) is the leaf - `guards()` in its fixed order, the command line, the suite tools -
over five family crates, each with its guards under `src/guards/`: `run_state/` (what runs or ran: the gate and its review, builds,
finished runs, the watchdog, the pool), `command_rules/` (the call itself: make-only, waits, guard files, spelling, a write under a
gate, the context cap), `upkeep/` (sweeps, the tree's base, idle tests), `session/` (the session's conduct: coordinator, briefs, stops, reviews, questions) and `tree_rules/` (what a call writes or
reads in the tree). `session` and `command_rules` build on `run_state`; no other family names another. A new guard goes into the family it fits, its line in
that family's `src/guards.rs`, the leaf's `pub use` and `guards()`.

**Reading the rows in the develop branch layout** (feature 463, cut over 2026-12-02; `docs/process/worktrees.md`): a row written before
it says "the clone" or "the session's clone" for the coordinating session's tree, now `/diagram/.worktrees/coordinator`, which
the guards resolve from the pool's registry; "the clone's git directory" for `/diagram/.git`, which every tree shares; and "the
mirror" or "main's tree" for `/diagram`, the one checkout, clean on `main`. Code names that keep the old word (`clone_sync_hooks`,
`session`'s clone fact) and a guard's message quoted as it prints it are 463 step 11's to reword.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

**The file table is split by area** (481 T04; spec FR-015, plan D15): the harness attaches this file whole to every agent that
reads a file under `rust/guard/` (434 times in the week 477 T102 measured, 2.70M entry tokens), so the table's rows live in
the parts below, one part per area, each at most 20,000 bytes, and this file is their index. Read the part for the area you
work in; this index is attached with it. The lines and bytes are the rows' own in the file before the split (`0c3bc66dfb`).

| part | look here when | its rows (lines, bytes) |
|---|---|---|
| [`guide/01-crate.md`](guide/01-crate.md) | the crate's surface (`src/lib.rs`: `guards()`, `cli`), the binary (`src/main.rs`), the suites' own tooling (`src/suite_tools/`) | 18, 141-147 (1,124) |
| [`guide/02-shared.md`](guide/02-shared.md) | the five shared crates (`shared/<piece>/`, 494 T40): the hook protocol, the modules the guards and the gate share, `spelled`, `signal` (`07-shared-queue.md` the pool, handout and queue rows) | 19-63 (12,911) |
| [`guide/03-guards.md`](guide/03-guards.md) | the guards (`<family>/src/guards/`, 494 T41), one module each, in the leaf's fixed order to `agent_model_hooks` (`08-guards-end.md` the rest) | 64-140 (17,608) |
| [`guide/05-shared-more.md`](guide/05-shared-more.md) | the shared crates' rows past `02-shared.md`'s bar: `procedure` (485 T02) | none before 485 T02 |
| [`guide/06-guards-more.md`](guide/06-guards-more.md) | the guards' rows past `03-guards.md`'s bar: `coordinator_hooks/archive_merge.rs` (477 T451), `builder_confine_hooks/sleep.rs` (477 T413) | none before 477 T451 |
| [`guide/07-shared-queue.md`](guide/07-shared-queue.md) | the shared crates' pool, handout and queue rows (`pool_hold`, `sched_pass`, `clone_refused`, `handout`, `owed_due`, `wait_for`, `builder_queue`), moved out of `02-shared.md` (500 T12) | 02's 53-71 before the move (7,898) |
| [`guide/08-guards-end.md`](guide/08-guards-end.md) | the guards at the fixed order's end, `builder_brief_hooks` to `shell_check_hooks` (last), moved out of `03-guards.md` (500 T12) | 03's 68-95 before the move (5,628) |
| [`guide/04-writing-a-guard.md`](guide/04-writing-a-guard.md) | writing or changing a guard: its message, its test companion, its hook entry, how it reads a command, its escape ("Writing a guard", moved from `docs/process/guards/` by 481 T05) | none (prose, no rows) |

A new row goes into its area's part, in its place among that area's rows. A part that would pass 20,000 bytes is divided
again by whole lines (plan D1), and the new part is named here. A new area is a new part.

`make rust-test`, `make static` check it beside `rust/phases` (the workspace, `rust/Cargo.toml`).

A guard's suite replays through its link `tests/hooks/<guard>.sh` -> `tests/hooks/guard-shim.sh`, which runs
`l7r-guard --only <guard> <event>`; `make hooks-test` finds a ported guard by that link.

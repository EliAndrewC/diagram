# `rust/guard/` - the guards on Claude Code's tool calls

One binary, `l7r-guard`. Claude Code calls it once a hook event through `scripts/hooks/l7r-guard.sh`; it reads the input, runs every
guard in a fixed order and merges their answers (`F449/contracts/guard-protocol.md`).

**Where a guard stands.** `src/` holds `guards()`, the fixed order, with the command line, the suites' tools and the test of the Stop guards' one-second budget (`stop_budget.rs`). All but six guards are in seven
family crates, each under its `src/guards/`:

- `run_state/`: what runs or ran - the gate and its review, builds, finished runs, the watchdog, the pool.
- `command_rules/`: the call itself - make-only, waits, guard files, spelling, a write under a gate, the context cap.
- `upkeep/`: sweeps, the tree's base, idle tests.
- `session/`: the session's conduct - the coordinator, its dispatches (briefs, models, shared prompts, workflows), reviews.
- `builders/`: a builder's confinement, checks and stop, and the coordinator's Stop over an idle pool or a stalled lane.
- `questions/`: what the session says and owes the GM - its questions, promises and owed list - and its calls a wake.
- `tree_rules/`: what a call writes or reads in the tree.

The map project's twelve are no part of `l7r-guard`: they are a program of their own, `rust/maps/guards/`, which `listed_hooks` asks by
`.settings/project/guards.toml` (F532.T77).

The six stand in the shared crates: `conflict_marker_hooks`, `feature_approval_hooks`, `house_style_hooks` and `listed_hooks` in
`shared/hooks/src/guards/`, `event_log_hooks` in `shared/event_log/`, `set_down_hooks` in `shared/set_down/`.

<!-- PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.shared_crate_instead -->
`builders`, `questions` and `command_rules` build on `run_state`; no other family names another. A new guard goes into the family it fits, with its line
in that family's `src/guards.rs`, in the `pub use` of `src/guards.rs` and in `guards()` (`src/lib.rs`). What the guards share with each other
and with the gate is the ten crates of `shared/`: `base`, `check_rounds`, `event_log`, `hooks`, `lane`, `paths`, `queue`, `records`,
`set_down`, `tree_walk`.

**Which file does what** is in the parts below; open the one for your area.

| part | look here when |
|---|---|
| [`guide/04-writing-a-guard.md`](guide/04-writing-a-guard.md) | you write or change a guard: its message, its tests, its hook entry, how it reads a command, its escape |
| [`guide/03-guards.md`](guide/03-guards.md) | a guard, by module: grep its name over this part and the next two, since no one of them holds a whole span of the order |
| [`guide/06-guards-more.md`](guide/06-guards-more.md) | a guard's module `03-guards.md` had no room for |
| [`guide/08-guards-end.md`](guide/08-guards-end.md) | more guards, `builder_brief_hooks` and most of those after it |
| [`guide/02-shared.md`](guide/02-shared.md) | the shared crates: the hook protocol, a command's words read, signals |
| [`guide/05-shared-more.md`](guide/05-shared-more.md) | a shared module `02-shared.md` had no room for |
| [`guide/07-shared-queue.md`](guide/07-shared-queue.md) | the shared crates' pool, handout and builders' queue |
| [`guide/01-crate.md`](guide/01-crate.md) | `src/` itself: `guards()`, the binary, the suites' tools |

A new row goes into its area's part as a line of its own, never inside another's, so two tasks edit different lines. A part that would pass
20,000 bytes is divided by whole lines and the new part named here: this file is attached to every agent that reads a file under
`rust/guard/`, so the rows stay out of it.

In a row or a message, "the clone" is the coordinating session's tree, `/diagram/.worktrees/coordinator`; "the clone's git directory" is
`/diagram/.git`, which every tree shares; "the mirror" and "main's tree" are `/diagram`, the checkout, which stands at `develop`.

A guard's suite runs through its link `tests/hooks/<guard>.sh`, to `guard-shim.sh`, which runs `l7r-guard --only <guard> <event>`
(a guard not built in is asked of the project's own program, that of the tree the suite stands in);
`make hooks-test` finds a guard by that link.

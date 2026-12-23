# `docs/guidance/engine/` - developing the engine (named from `l7r/diagram/CLAUDE.md`)

Each file opens with "Load this file when:"; a folder named as an `.md` beside it holds that file's parts.

- `loop.md` - before running the gate or a pool sweep, or deciding how much to re-run.
- `gate.md` - adding a rule about how a settlement is built, or why a rule missed something.
- `diagnostics.md` - you are about to look at regions of a drawn map.
- `decisions.md` - before building on an engine property nobody decided.
- `performance.md` - a gen or check got slow, or `make work-budget-review` refused.
- `test-cost.md` - making the gate or a test cheaper, or saying why a target slowed.
- `rust-code.md` - writing Rust: a lint's exception, a long function, a test's name or fixtures, a constant, a list that repeats code.
- `rust-tooling.md` - a check, hook or target that reads Python files or syntax.

What stood in the files gone from here is in the process decisions about maps (`docs/process/`), `docs/process/map-work-checklist.md`,
`docs/process/when-a-fix-fails.md` and `rust/gate/crates/pool/cache.md`.

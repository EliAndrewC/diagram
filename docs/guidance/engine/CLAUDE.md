# `docs/guidance/engine/` - developing the engine (named from `l7r/diagram/CLAUDE.md`)

Each file opens with "Load this file when:"; a folder named as an `.md` beside it holds that file's parts.

- `loop.md` - before running the gate or a pool sweep, or deciding how much to re-run.
- `gate.md` - adding a rule about how a settlement is built, or why a rule missed something.
- `diagnostics.md` - a map came out wrong and you need why, or who placed a feature.
- `decisions.md` - before building on an engine property nobody decided, or leaving one open.
- `placement.md` - a new map feature, or a change to where something is placed or drawn (its DRAW ORDER first).
- `pool.md` - touching a pool map or converting one to scripted generation.
- `cache.md` - the cache behaves oddly, or generation is driven differently.
- `interactive-page.md` - the interactive page's merge, raster or hover is wrong, or you changed how a page looks.
- `performance.md` - a gen or check got slow, or `make work-budget-review` refused.
- `test-cost.md` - making the gate or a test cheaper, or saying why a target slowed.
- `rust-code.md` - writing Rust: a lint's exception, a long function, a test's name or fixtures, a constant, a list that repeats code.
- `rust-tooling.md` - a check, hook or target that reads Python files or syntax.
- `lessons.md` - a fix is not working, before trying another: the attempts that failed.

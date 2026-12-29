# `rust/` - every Rust crate of the project, one workspace

| folder | what it is |
|---|---|
| `gate/` | the tools behind `make`: checks, reviews, the landing, the lane, builders' trees, measurements (its own `CLAUDE.md`) |
| `guard/` | the guards on Claude Code's tool calls (its own `CLAUDE.md`); `guard/shared/` holds the crates the guard and the gate both read |
| `building_maps/` | the engine for building and compound maps (its own `CLAUDE.md`): [`gate/guide/01-building-maps.md`](gate/guide/01-building-maps.md) |
| `phases/` | the settlement map stages, `src/driver/` rolling a hamlet through them (its own `CLAUDE.md`) |
| `maps/` | the map project's own programs, a package each, which the tools start by its lists in `.settings/project/` and are not built on: `reviews/`, `checks/`, `tasks/`, `commands/`, `guards/`, `lane/`, the research sessions beside the builders, and `measures/`, its reports (each its own `CLAUDE.md`), and `agent_sync/`, the agent files' copies, which `reviews/` and `landing/` answer for, and `record/`, the library of the research record's own files that `guards/` and the research crates of the gate are built on |
| `browser/`, `embed/` | headless Chromium, and the research search's vectors: [`gate/guide/02-browser-embedder.md`](gate/guide/02-browser-embedder.md) |
| `parked/` | later settlement stages that nothing compiles; not to be resumed without the GM (its own `CLAUDE.md`) |

<!-- PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused -->
Compile, test and lint through `make`, never a bare `cargo`: how is `gate/crates/rustc/`, and how the Rust is written is
`docs/process/rust-code.md`. An outside dependency's version is in `Cargo.toml` here, a crate naming it as
`{ workspace = true }`; the crates under `guard/` and `embed/` alone name versions of their own.

# `tests/` - the guard suites, and fixtures the Rust tests read

A crate's own tests stand in the crate (`rust/`), not here. For a red sheet, read `rust/building_maps/CLAUDE.md`.
The engine's data stands in `map-data/`: read `map-data/CLAUDE.md`, which says how a change to it is checked.

| path | what it holds |
|---|---|
| `hooks/test-<name>.sh` | a guard's or a script's suite; a long one is in numbered shards, `test-<name>.<n>.sh` |
| `hooks/<guard>-hooks.sh` | a link to `guard-shim.sh`, through which the suite runs the guard in `rust/guard/` |
| `hooks/` other `.sh` | what the suites share: `hookrun.sh` runs one, `parts.sh` runs its cases in parallel, `layout-world.sh` builds a scratch repository to stand in, `seen.sh` searches a text, `guard-cases.sh` runs a guard's Rust case tests |
| `hooks/fixtures/` | recorded commands the guards are replayed against |
| `fixtures/*-red.svg` | a building or compound sheet that a check must fail, listed in `rust/building_maps/src/audit/registry.rs`; one that no check names fails the pool sweep |
| `fixtures/rust/fixture/` | the small crate `rust/gate/crates/rustc` is tested on |
| `fixtures/`, every other entry | no reader is known (searched by name, 2026-12-23): `*.json`, `offmap_lines.txt`, `shrine-synthetic.*`, `modal-triage-343/`, `work-budget/`. Do not build on one |
| `tooling/` | fixtures of single gate and guard crates (`fixtures/brief_load`, `_deps_site`); `deleted-engine-logs.txt` and `fixtures/archive/` have no known reader |
| `soak/` | empty: the place for tests that roll more maps than the gate needs |

## Running it

    make quick                                         # while iterating: the fast tree checks
    make rust-test CRATE=rust/gate/crates/tree         # one crate's tests
    make hooks-test SUITE=<guard>                      # one guard's suite; without SUITE=, every suite
    make done                                          # the whole gate

A file here changes no map's cache key, since no engine reads one, and none should.

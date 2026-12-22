# `tests/` - the guard suites, and fixtures the Rust tests read

<!-- the engine's dev loop applies to test work too -->
@../l7r/diagram/CLAUDE.md

A crate's own tests stand in the crate (`rust/`), not here.

| path | what it holds |
|---|---|
| `hooks/test-<name>.sh` | a guard's or a script's suite; a long one is in numbered shards, `test-<name>.<n>.sh` |
| `hooks/<guard>-hooks.sh` | a link to `guard-shim.sh`, through which the suite runs the guard in `rust/guard/` |
| `hooks/` other `.sh` | what the suites share: `hookrun.sh` runs one, `parts.sh` runs its cases in parallel, `layout-world.sh` builds a scratch repository to stand in, `seen.sh` searches a text, `guard-cases.sh` runs a guard's Rust case tests |
| `hooks/fixtures/` | recorded commands the guards are replayed against |
| `fixtures/*-red.svg` | a building or compound sheet that a check must fail, listed in `rust/mode_a/src/audit/registry.rs`; one that no check names fails the pool sweep |
| `fixtures/rust/fixture/` | the small crate `rust/gate/crates/rustc` is tested on |
| `tooling/` | fixtures of single gate and guard crates (`fixtures/brief_load`, `_deps_site`) |
| `soak/` | empty: the place for tests that roll more maps than the gate needs |

## Running it

    make quick                                         # while iterating: the fast tree checks
    make rust-test CRATE=rust/gate/crates/tree         # one crate's tests
    make hooks-test SUITE=<guard>                      # one guard's suite; without SUITE=, every suite
    make done                                          # the whole gate

A file here changes no map's cache key, since no engine reads one, and none should.

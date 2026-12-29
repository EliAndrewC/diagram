# `rust/gate/crates/arbiter/` - the round arbiter

`karo-gate arbiter <verb>`: its rulings and tripwires, and the bundle it reads. Tests are in `arbiter/tests/`, by subject.
Paths are under `src/`.

| file | look here when |
|---|---|
| `arbiter.rs` | the verbs' dispatch, a ruling recorded, what lifts a hold; the one writer of a ruling (`rulings` says where it stands) |
| `arbiter/commands.rs` | the command lines: `ruled`, `ruled-batch`, `ask`, `fix`, `nit`, and what each refuses |
| `arbiter/home.rs` | which feature and which tree a ruling is filed in |
| `arbiter/fixes.rs` | a tooling fix a ruling asked for: open, pending on a hand-in, done (`make arbiter-fix-done`, `make builder-done ARBITER_FIX=`) |
| `arbiter/filed.rs` | a ruling filed onto `staging` at once |
| `arbiter/bundle.rs`, `bundle/sections.rs`, `bundle/reviews.rs` | `make arbiter-bundle`: what it gathers, and what a short record is refused for |
| `arbiter/project.rs` | what the project worked on adds to a bundle or a ruling, asked of the programs in `.settings/project/bundles.toml` |
| `checks_door.rs` | `checks-close`, behind `make check-closed` |

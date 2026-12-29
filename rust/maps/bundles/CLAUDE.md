# `rust/maps/bundles/` - what the maps add to the round arbiter's work

The program `karo-maps-bundles`, started by the lines of `.settings/project/bundles.toml`; `rust/gate/crates/arbiter/src/arbiter/project.rs`
asks them, and `rust/guard/shared/check_rounds/src/checks/project.rs` one. Paths are under `src/`.

| file | look here when |
|---|---|
| `lib.rs` | the verbs, and those of a few lines: a subject's files or its words, a sheet's files, what an accept answers |
| `cause.rs` | `round-cause`: which record units owe a capped round, and which changed line shows why |
| `question.rs` | `question`, `question-unstated`: the room table and the claims a question names; a route with no pool result |

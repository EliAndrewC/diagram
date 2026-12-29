# `rust/gate/crates/places/` - the turns that heavy commands take on the machine

`src/lib.rs` alone: the wait for a place, and its two doors, `held_here` for a command and `held_in_push` for a row of the push checks. Which
commands hold one is the project's list `heavy-commands` in `.settings/project/names.toml`.

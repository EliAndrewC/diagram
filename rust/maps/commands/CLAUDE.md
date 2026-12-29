# `rust/maps/commands/` - the map project's commands

The program `karo-maps-commands`, started by lines of `.settings/project/commands.toml` for the gate's verbs of the same names
(`karo-gate record ...`, in `rust/gate/programs/rest`): it has the caller's folder, input and output, so what it prints goes straight there.
`src/lib.rs` hands each verb to the crate that answers it; `claims` is `rust/maps/landing`'s.

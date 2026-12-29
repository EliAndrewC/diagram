No crate but the guard's own depends on the guard, so a hook edit rebuilds the guard's crates alone

- `no_dependent`: a `Cargo.toml` that names `karo_guard` or one of its seven families (`karo_guard_run_state`,
  `karo_guard_command_rules`, `karo_guard_upkeep`, `karo_guard_session`, `karo_guard_builders`, `karo_guard_questions`,
  `karo_guard_tree_rules`) as a dependency fails `karo-gate check guard-deps`, a step of `make static`, which names the file and line.
  Any dependency table counts: normal, dev, build, a target's or the workspace's, and a rename through `package`,
  whether written as a table, a dotted key or an inline table. A package or binary name, a comment or a feature passes. There is no
  escape.
- `guard_exempt`: the manifests of the guard and of its seven families may name each other. The shared crates' may not.
- `every_manifest_read`: every `Cargo.toml` under `rust/` is read, tracked by git or not. A `target` or hidden directory and a
  linked directory are not entered.
- `shared_crate_instead`: take what you need of the guard from the crate under `rust/guard/shared/` that holds it, by the path the
  refusal prints. A piece that only the guard holds is first moved into one of those crates.

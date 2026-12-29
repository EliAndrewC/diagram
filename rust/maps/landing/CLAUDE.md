# `rust/maps/landing/` - what a landing asks of the map project

The program `karo-maps-landing`, started by the lines of `.settings/project/landing.toml`; `rust/gate/crates/land_run`, `land_hand_in`, `land_filing` and the gate's own
`karo-gate cohort` ask them. Paths are under `src/`.

| file | look here when |
|---|---|
| `lib.rs` | the verbs, and `agent-copies` (the lane's tier asks it, `../agent_sync` answers) |
| `cohort.rs`, `cohort/` | `karo-gate cohort`: the check of the 48-seed landing cohort, which nothing rolls or owes while the `port` switch is at `rust-only` (`make cohort` is `rust/phases/`'s); the failures already known, the seed report, the room table |
| `claims.rs` | the claims a landing or a hand-in owes, files, carries or waits on: the verbs `claims-*`, `open-claims`, `follow-ups` |
| `own_tree.rs` | a pages tree told from every other, and whether `make file-pages` may file it now: the verb `own-tree` |
| `rolls.rs` | the money `backfill.md` that a filing rolls over: the verbs `roll-over`, `roll-over-alone` |
| `work_budget_view.rs` | the work budget's standing, under `make open-features` and after an engine landing |

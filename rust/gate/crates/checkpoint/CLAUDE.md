# `checkpoint` - the hourly checkpoint, and the clock of a feature's own time

Built on [`reviews`](../reviews/CLAUDE.md), whose readers `lib.rs` takes in by a glob, so `super::reply` may be that crate's. It builds on no
code of the project it works on.

| open (under `src/`) | when |
|---|---|
| `checkpoint.rs` | `make step-back`, its switch, and what it holds: `make tick`, `make done`, an agent's dispatch |
| `feature_clock.rs` | which feature is worked on, when its work began or it was last reopened; `<git dir>/feature-clock.json` |
| `readings.rs` | what is asked by command, the reviews the project owes among it (`reviews-owed` in `.settings/project/commands.toml`) |

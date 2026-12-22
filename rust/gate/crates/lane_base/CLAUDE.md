# `rust/gate/crates/lane_base/` - what every lane crate reads

It starts, gates and lands nothing, and names no other lane crate.

What each crate builds on is in `rust/gate/CLAUDE.md`. How a module works, and why, is its head comment: a new module gets one row here, of one
line, and its account goes there.

| crate | look here when | builds on |
|---|---|---|
| `lane_base` | the lane's log, its locks, a red's attribution, a ruling read | `Cargo.toml` |
|  | `log.rs`: the log `l7r-lane/lane.jsonl` and the repairs open; the states of a hand-in and a batch are the guard's `rust/guard/shared/lane` (`lane_log`) |  |
|  | `lines.rs`, `tier.rs`: the names and counts on a batch's lines, and on the correctness tier's |  |
|  | `repairs.rs`: an entry of `l7r-lane/repairs.jsonl`, field by field |  |
|  | `attribute.rs`: a red charged to the wrong change, or to none - every kind of red unit and which change it names |  |
|  | `attribute/words.rs`: a first-pass row's own words; `preflight.rs` a red of `make quick`; `phases.rs` a phase no unit names; `findings.rs` a shell check's finding |  |
|  | `attribute/cases.rs`: the failing cases of a red; `another.rs` whether a bisection's part is red in a test the whole passes |  |
|  | `bisect.rs`: the search by prefix both tiers use; `place.rs` the trees an attempt's events name |  |
|  | `tripwire.rs`: one task red a second time, held for the round arbiter; `ruling.rs` its ruling read; `ask.rs` the ask, and a `make` run for the lane |  |
|  | `locks.rs`, `check_lock.rs`, `probe.rs`: whether a runner lives, and the waits' knobs; `tree_lock.rs` who may use the lane's tree; `supervised.rs` a supervisor's lock and lines |  |
|  | `hold.rs`, `waiting.rs`, `batch_ref.rs`: a standing hold, what waits for each stage, a batch's fix-up ref |  |
|  | `l7r_base`'s `arena.rs`: the runner's memory bounded, and a waiting tool's given back; `clone_of.rs`, `git.rs`, `gate.rs` the repository and the program one runs in |  |

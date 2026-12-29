# `rust/gate/crates/lane_tier/` - promotion, `staging` to `develop`

The correctness tier: a snapshot of `staging` checked, and `develop` moved to it. Read `snapshot.rs`'s head comment first, and for a red
`snapshot/red.rs`'s. The status line calls this stage promotion.

| crate | look here when | builds on |
|---|---|---|
| `lane_tier` | `develop` does not move, or a change was ejected at promotion | `Cargo.toml` |
|  | `snapshot.rs`: the step, from the snapshot to the move; `snapshot/first.rs` a blocking hand-in put first; `rest.rs` a poll skipped where nothing moved |  |
|  | `snapshot/order.rs`: which checks go first, and which can compile; `early.rs` a quick one's failure told, asked of `develop`, and the run it ends; `questions.rs` what the runner asks before any check |  |
|  | `snapshot/waits.rs`: a snapshot cut short of a hand-in built on an ejected change; `unreverted.rs` short of a red change that could not be reverted |  |
|  | `snapshot/carry.rs`, `tier_carry.rs`: a cut carried on past that point, by itself or by `make tier-carry` |  |
|  | `develop_fix.rs`: `make develop-fix`, a fix of what stops promotion put onto `develop` at once; `develop_fix/stopped.rs`: what the log must show first; `snapshot/skipped.rs`: the check it skipped, run after |  |
|  | `mend.rs`: `make promotion-mend`, a mend of a red promotion answered for and owed until a batch passes with it |  |
|  | `snapshot/again.rs`: a test that failed and passed when run again alone, filed as a task; `git_tests.rs` a crate with too many tests on the real git, filed; `ruled.rs` what a check found that holds nobody, filed; `asked.rs` a test that failed twice, asked of `develop` in a second tree while the run goes on, and once more of the batch |  |
|  | `snapshot/untested.rs`: a batch promoted with its Rust tests not run, owed to the session and tested by the next |  |
|  | `snapshot/reverts.rs`: a snapshot refused because it undoes what `develop` holds; `closes.rs` because it closes a feature that owes its report |  |
|  | `snapshot/promoted.rs`, `kept.rs`: the line a move writes, and a green that could not be moved to; `direct.rs` a blocking task put straight onto `main` |  |
|  | `snapshot/review.rs`: the tier review, where `review-tier` is `staged-to-develop` |  |
|  | `snapshot/red.rs`: a red, in the order it is judged; `red/bisect.rs` the search, `red/known.rs` the prefixes it need not run, `red/named.rs` the hook suites it runs by name, `red/bisect/base.rs` `develop` run before the first change is charged, `placed.rs` before one the record places is, `ahead.rs` the prefix before that one |  |
|  | `snapshot/red/fixed.rs`, `stray.rs`, `stuck.rs`: a search that ends early - mended on `staging`, red in another case, stopped on a change it cannot eject; `unnamed.rs` the session told at once; `shut_in.rs` told of a red no later snapshot ends, with the command that does |  |
|  | `snapshot/red/on_top.rs`, `stands.rs`, `hand_ins.rs`: a red a repair already answers, the repair it joins, and a red behind a red merge of main |  |
|  | `snapshot/red/tip.rs`: a repair's red tests run on `staging`'s tip before its builder is started, the repair closed where they pass; the whole red asked there beside a search, by its failed tests in the second tree (`red/tip/question.rs`), which ends where it passes; `snapshot/mended.rs` no snapshot cut between that red and its mend |  |
|  | `tiers.rs`: `make tiers`; `tiers/off_staging.rs` the settings that differ from `staging`'s; the knobs are read in the guard's `karo_lane::tiers` |  |

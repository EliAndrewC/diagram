# `rust/gate/crates/pace/` - the look at finished tasks, by which a slowdown of the builders is caught

`make pace KEEP=1`, run by the lane's runner every four hours (`lane_dispatch`'s `dispatch/run/pace.rs`): what the tasks finished since the last look took
beyond what each one's change needed, by the logs they left. It builds nothing. Paths are under `src/`.

| file | look here when |
|---|---|
| `pace.rs` | a look from its start to its row; `make pace-report` |
| `pace/figures.rs` | what a figure counts, and how a compiled crate is told as needed or not |
| `pace/limits.rs` | the limits' file, `.settings/pace.json` |
| `pace/settings.rs` | whose limits and list of steps a look holds to: those of `develop` where it is kept, else of its caller's tree |
| `pace/finished.rs` | which tasks finished, their turns, and the commit and files of each |
| `pace/changed.rs` | the lines that given tasks changed, by commit, for `make busy-spend` |
| `pace/minutes.rs` | a task's minutes at work by the size of its change, and when its test lines count in that size |
| `pace/held_off.rs` | the minutes a task was rightly put aside, left out of those between two builders |
| `pace/small.rs` | what the builds of a change of 1 to 10 code lines compiled, by why |
| `pace/starts.rs` | `make test-starts`: the git starts and the seconds of the two crates that S2301 mended |
| `pace/crates.rs` | which crate a file is in, and which crates stand on which; `make crate-users` |
| `pace/lines.rs` | the build lines of the event logs |
| `pace/turns.rs` | the session's turns an hour, right and needless |
| `pace/mends.rs` | whether a closed speed task lowered the figure it named, and when that is judged |
| `pace/promotion.rs` | promotion's two figures, each a change's: compiling, and the wait from `staging` to `develop`; the finished tasks landed an hour |
| `pace/stood.rs` | how long `develop` took no code while a change waited, the snapshots red by kind, and the rules' findings filed |
| `pace/refused.rs` | the steps that their reader refused and that still run, and those a day after the verdict |
| `pace/new_ties.rs` | the factory's new ties to the project it works on, on `develop`, each with its commit, filed as one task (F532) |
| `pace/walk.rs` | every step of the median task beside what the step should take |
| `pace/page.rs` | the page that the look's reader judges by |
| `pace/answers.rs` | the reader's answers taken, and a figure without one filed |

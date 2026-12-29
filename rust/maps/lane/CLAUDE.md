# `rust/maps/lane` - what the map project runs beside the lane's builders

The program `karo-maps-lane`, started by the lines of `.settings/project/lane.toml`: the lane's runner asks `sweep`, its watchdog `idle`
(`rust/gate/crates/lane_dispatch/src/project_work.rs`). Paths are under `src/`.

| file | look here when |
|---|---|
| `places.rs` | the research a free place would take: a pages tree's unfiled work, then the open tasks |
| `places/start.rs` | a research session started, its end read, work given up after its tries |
| `idle.rs` | the watchdog's line of a research place empty with work waiting |

The page sessions themselves (`make page-session`) are `rust/gate/crates/pages`'.

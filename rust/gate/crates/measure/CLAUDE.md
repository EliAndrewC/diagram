# `rust/gate/crates/measure/` - `karo-gate measure <name>`

`measure.rs`'s `cli` is the dispatch of every report, and re-exports the modules of six crates split from it: `measure_where` (a feature's time, the event lines), `measure_time` (tasks' time), `measure_usage` (tokens), `measure_sampler` (memory and load), `measure_session` (sessions, hooks, reviews) and `measure_lane` (the lane, the pool, builds). `trials` holds the trials of the review agents and what subagents cost; `ratchet` is `tree`'s. Look there for a report not in this table. A name that is none of theirs is the project's own report, started by its list (`.settings/project/measures.toml`).
Paths are under `src/`.

| file | look here when |
|---|---|
| `measure/audit.rs`, `audit/` | `make audit`: gate runs and bypasses, guard firings, claims |
| `measure/gatecost.rs`, `runstats.rs`, `push_check_times.rs` | what a target, a failing gate or the push's checks cost |
| `measure/bug_origins.rs`, `bug_origins/` | `make bug-origins`: which commit brought each bug mended; `fixes.rs` the window's mends, `blame.rs` who wrote their lines, `read.rs` the small model's read |
| `measure/builders_table.rs`, `builders_table/` | `make builders-table`: a task's time, tokens and size beside its compiles; `compiled.rs` reads the compile lines and which crates were expected |
| `measure/tier_findings.rs` | `make tier-findings` |
| `measure/docs_audit.rs` | `make docs-audit`: which `docs/` paths anything still names |
| `measure/spec.rs`, `spec/` | `measure spec <feature> <name>`: the tools' past features' measurements that still run |
| `preflight.rs` | `karo-gate preflight`, the gate's first phase |

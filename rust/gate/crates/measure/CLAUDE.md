# `rust/gate/crates/measure/` - the `measure` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `measure` | `l7r-gate measure figures`, `gatecost`, `runstats`, `guard-log` ... (T75); its time half (`task_time`, `where_time`, `sampler` ...) is `measure_time`, re-exported (477 T703); | core, tree, cohort, trials, reviews, pool, measure_time |
|  | `measure work-budget-review` (`work_budget_review.rs`, the push's ratchet on the work budget, T224: it counts through `l7r-gate.sh rust hamlet` - `HAMLET_BIN`/`HAMLET_DEV` run `l7r-mode-a`'s counting build - and keeps each count by `tree`'s `delta::worktree_key` of what it reads); the measure chain, `measure feature-report` (`feature_report.rs`, its `sources.rs` and `tables.rs`), `where-time` (`where_time.rs`), `event-log` (`event_log.rs`; `event_log/refile.rs`, `make events-refile [DRY=1]`, the writer's filing run backwards over a clone's logs, 451 T26), over `events.rs` and `task_phases.rs` and the guard's one event-log reader (T119); |  |
|  | `measure docs-audit` (`docs_audit.rs`, `make docs-audit`, 484 T30: the per-file docs audit, one keep / delete verdict a `docs/` path or unit by its live citations - code, the Makefile, agents, reviewed docs, open task lines - every key found in one Aho-Corasick pass over the tracked files; 484 T29's `t29-audit.sh` promoted, its `Binary file` citer fixed) |  |
|  | `measure audit runs|guards|claims` (`audit.rs`, three of `make audit`'s sections, T121; `audit/held.rs`, the plan gate's escapes counted by what each record's `held` list says, never by its reason, 451 T270, and a tick's escapes by the task its record names, 474 T12); |  |
|  | `measure spec <feature> <name>` (`spec.rs`: the past features' measurement scripts that still ran, one command each, which their recorded `command`s name - `spec/inventory.rs` 238 and 242, `spec/hamlets.rs` 261, `spec/runs.rs` 239, 430 and 432, T139; `spec/counts.rs` 374 and 449, the inline one-liners rewritten, T248); and `preflight`, the gate's first phase and its tree check (T071) |  |

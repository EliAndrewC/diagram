# `rust/gate/crates/trials/` - trials of the review agents, and the work budget's tools

Each is `measure <name>`, dispatched by the `measure` crate, but where the table says otherwise.
Paths are under `src/`.

| file | look here when |
|---|---|
| `measure/model_trial.rs`, `model_trial/` | `model-trial`: a check run again on another model against known findings |
| `measure/subagent_cache.rs`, `popup_rounds.rs`, `depiction_replay.rs` | what subagents write to the prompt cache; a pop-up's rounds; how many edits owed `modal-depiction` |
| `measure/how_sure.rs`, `how_sure/` | `make how-sure`: two periods or two lists of figures compared, and how sure the difference is; the arithmetic is `sums.rs`, the scatter of earlier hours `known.rs`, the hand-ins it reads `pool.rs` |
| `measure/tasks_landed.rs` | `make tasks-landed`: the figures most settings are judged by, and the two that must not get worse, over one window |
| `measure/setting_trials.rs`, `setting_trials/` | `make trials` and what stands behind it: a set opens a trial (`opened.rs`), the look judges it (`look.rs`), a sheet is read (`sheet.rs`), the trials' log is kept (`record.rs`); `make settled`: which answers still stand (`settled.rs`), by the figures they rest on (`conditions.rs`) |
| `record/agent_census.rs` | `record agent-census`: what each check agent has cost |
| `measure/work_budget.rs` | `make work-budget`: the hamlet's stages counted |
| `measure/work_budget_bundle.rs`, `work_budget_bundle/` | `l7r-gate work-budget-bundle`: what the `work-budget` agent reads; a derivation's refusals are `derivation.rs` |
| `measure/budget_change.rs`, `budget_change/` | `l7r-gate budget-change`, behind `make budget-set` and its kin: the one writer of `rust/gate/crates/trials/work-budget.json`; its rules are `rules.rs` |

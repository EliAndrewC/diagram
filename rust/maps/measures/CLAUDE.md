# `rust/maps/measures/` - the map project's own measurements

The program `karo-maps-measures`. `karo-gate measure <name>` starts a report by its line in `.settings/project/measures.toml`; a new one gets its
name in `REPORTS` and `cli` of `src/lib.rs`, and that line. The recipes of `scripts/make/budgets.mk` run `work-budget-bundle` and
`budget-change` by `karo-gate.sh project rust/maps/measures`. Paths are under `src/measure/`.

| file | look here when |
|---|---|
| `work_budget.rs` | `make work-budget`: the hamlet's stages counted |
| `work_budget_review.rs` | `make work-budget-review`, the push's ratchet on counted work |
| `work_budget_bundle.rs`, `work_budget_bundle/` | what the `work-budget` agent reads; a derivation's refusals are `derivation.rs` |
| `budget_change.rs`, `budget_change/` | `make budget-set` and its kin: the one writer of `rust/gate/crates/trials/work-budget.json`; its rules are `rules.rs` |
| `maps_moved.rs` | whether a change moved a map's drawing |
| `fresh_tally.rs` | `make fresh-tally`: failures on seeds nobody had used |
| `popup_rounds.rs`, `depiction_replay.rs` | a pop-up's rounds; how many edits owed `modal-depiction` |
| `spec.rs`, `spec/` | `measure spec <feature> <name>`: the maps' past features' measurements that still run |

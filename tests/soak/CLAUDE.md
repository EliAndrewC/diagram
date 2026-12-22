# `tests/soak/` - the tier above the gate, empty today

The place for tests that roll more maps than full coverage needs: the same generator over many seeds, larger maps, cost and
termination under load (`docs/guidance/engine/test-cost.md`). Nothing runs it.

- A test belongs here if removing it changes no coverage. One that reaches a line nothing else reaches belongs in its crate.
- A soak never catches what only an eye does (GM 2026-09-05): *"many of the failure cases on random seeds are things like a village lane
  meeting the criteria but then looking wrong"*. That is the GM's, or the `settlement-review` agent's.
- The first test to come back is a Rust test with a make target of its own, which fails when it finds no test to run.

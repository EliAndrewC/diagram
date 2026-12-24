- The closed features the check asks (closed by `l7r-gate open-features --each-state`, not named in
  `scripts/gates/closed-before-375.txt`) and which of them have no `report.md`; the carried keys and which stand; the firings of
  `closing-owes` and `close-ok` in `make guard-log`. The commands are in a run's commands.txt.
- The bounds: the states are the measured tree's, so a closing that has not reached that tree is missed. A `closing-owes` row of a
  test's fixture reads as a real refusal does, so the refusals are an upper bound. The tick's and `make gm-reviewed`'s refusals
  are in no log.

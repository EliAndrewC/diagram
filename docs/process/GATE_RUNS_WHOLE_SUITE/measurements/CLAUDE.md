- The guard log (`make guard-log GUARD=gate SINCE=<YYYY-MM-DD> FULL=1`), one row a firing: `count.sh <since> <until, left out>` in
  the latest run's directory counts the rows by event and rule. `rewrote` is `quick_folded`, `escaped/gate-ok` and
  `blocked/GATE_OK-no-reason` are `reasoned_escape`.
- An escape counts as the guard's own only where `GATE_OK` stands in its command as a whole word; one read from a longer token is
  counted apart.
- Its limits: a command `unsure_left_alone` lets through writes no row, nor does a subset run before the gate, so
  `unsure_left_alone` is not measured, and `whole_before_gate` is counted from the transcripts instead
  (`2026-12-25/s1334-subset-before-gate/` here). The tasks are those the subjects of `develop`'s commits name in the window.

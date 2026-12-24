## Asked for, or held by a tool (2026-08-24)

- **Weighed**: the pair asked for in the project's written rules alone, against a phase of the full gate that refuses without it.
- **Taken**: `both_bookends`, held by `make perf-gate`. The GM's question that day is kept in commit 083fa70193, in the Makefile's
  comment; no feature, task or ruling entry records it.
- **Rejected**: asking alone. Feature 126 shipped without its second measurement, and the report of the pair passed whatever it showed.
- **Reopens**: nothing now; the entry of 2026-11-07 ended it.

## A slowdown stops refusing, a missing measurement does not (2026-10-11, 375 amendment 5)

- **Weighed**: a refusal made steadier (a noise floor, CPU time in place of wall time, fewer sizes measured), against the comparison
  made a flag and the pair still required.
- **Taken**: the second (375 FR-023): `both_bookends` stood, and how much slower the pair showed a change to be refused nothing. The
  GM's words are in `specs/375-enforced-wave-process/request.md`: every measurement is kept, so that a slowdown can be traced
  later to when it began.
- **Rejected**: the refusal on a slowdown, steadier or not. On a machine shared with other sessions ordinary load crossed its line,
  and sessions measured again to prove it was load.
- **Reopens**: nothing now; the entry of 2026-11-07 ended it.

## Retired with the Python engine (2026-11-07, 444 T39)

- **Weighed**: a pair of the kind `make perf-gate` read, against the work budget's counters (feature 443).
- **Taken**: `both_bookends` retired with no successor. The call to the deleted `make perf-gate` stayed in `make done FULL=1`, where
  it ran nothing and passed, until 449 T218 removed it. The texts that still say the pair is taken are filed as 524 T21.
- **Rejected**: the pair kept for the Rust engine: the budgets and the push's review of them replaced it (449 T228).
- **Reopens**: a slowdown that lands with its counted work unchanged, so that only a timing from before would have shown it.
- **Measurements**: the first count
  - `2026-12-24T14-39-15Z`: 0 calls or rules of `perf-gate` in the Makefile, and 4 lines there and in the process pages still say the pair is taken

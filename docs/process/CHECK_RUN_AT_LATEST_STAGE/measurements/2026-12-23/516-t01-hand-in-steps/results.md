# Where a hand-in's time went, before it stopped checking and building (516 T01)

`steps.sh 2026-12-20T00 2026-12-24T00`, run 2026-12-23 about 11:20 ET: the `hand-in` Phase lines of `l7r-events/`, whole in `steps.txt`.

| step | times | red | median s | 90th percentile s | minutes in all |
|---|---|---|---|---|---|
| the wait in line, before the base is read (`base:turn`) | 143 | 0 | 584.6 | 3,600.5 | 3,390 |
| the same before the swap (`swap:turn`) | 19 | 0 | 163.0 | 654.8 | 77 |
| the first pass, the five delta checks in it | 796 | 104 | 52.8 | 245.0 | 1,371 |
| the crates two changes meet in, compiled (`compile`) | 33 | 0 | 134.1 | 588.1 | 178 |
| a lost swap carried (`carry`) | 670 | 52 | 3.0 | 9.6 | 53 |

- The compile where two changes meet found nothing in its 33 runs. What it could find, promotion's own build of each changed crate finds.
- The five checks one by one in tree b6 with nothing changed, by hand the same day, the machine busy: md-size 0.5 s, audit-register
  1.8 s, spec-lint 0.4 s, comment-form 0.4 s, process-idents 46 s on a cold disk and 17 s again. `make builder-checks` asked three of
  them already, process-idents among them. It takes on md-size, 0.5 s, and the lists written before process-idents, 2.9 s; audit-register
  stays at the landing tier.

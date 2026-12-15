# Citation trial 2 of 5: NO_POLLING (485 T33, 2026-12-15)

<!-- PROCESS: NONE -->

The second citation trial, run under the procedure as trial 1's lessons amended it (485 T32). Read from the builder's report
(`.git/l7r-reports/485-T33.md`), the close-out's agent replies and the tree.

## Minutes

| part | wall clock | how measured |
|---|---|---|
| the builder: sites listed, cited, refs regenerated, checks | about 16 min (08:34Z to 08:50Z) | its report |
| the close-out: process-format x3, two fix rounds and a ruled edit, one arbiter ask, the quiz | about 30 min (08:51Z to about 09:20Z) | the session's dispatch and reply times |
| total | about 46 min (trial 1: about 59) | |

Of the builder's minutes: reading and searching about 6, edits about 2, `make quick` about 4.5, builder-checks about 4.

## Tokens

| dispatch | tokens |
|---|---|
| the builder (runner `claude -p`) | not measured (the runner's log prints no total) |
| process-format runs 1, 2, 3 | 81.9k, 73.8k, 80.0k |
| fix rounds 1, 2 and the ruled edit | 122.1k, 73.5k, not yet read |
| round arbiter (ask:np-format-run3) | 24.7k |
| quiz reader and grader | 28.8k, 17.7k |
| close-out total | about 500k (trial 1: about 649k) |

## Sites

- Found: 26 sites of the decision's 11 rules; 25 cited by this run, 1 already cited (`wait_for.rs` `POLL_S`). 43 comment lines:
  `no_poll_hooks.rs` 16, `shared/src/wait.rs` 17, `pace.rs` 2, `waiter.rs` 1, `tree/src/lock.rs` 2, `pages/src/runner.rs` 2,
  the root CLAUDE.md, `iteration-loop.md`, the Makefile's `wait-for`. `refs.json`: 3 citations before, 33 after.
- Left uncited: 0.
- Missed: none found by the close-out's checks; the new citations' `process-drift` is still unreached (485 T28), so unverified.

## Duplicates

1: `WAIT_BOUNDED_BY_PRODUCER`'s decision restates five of this decision's rules (`busy_waits`, `patterns_bracketed`,
`make_waits_scoped`, `escape_still_corrects`, `file_waits`); its 7 sites cite both, `NO_POLLING` first as the owner since 483
T33's split; the dedupe is filed (485 T35). This is the cross-decision duplication the GM foresaw (2026-12-13).

## The close-out's format review

process-format found 15, then 8, then 6 BROKEN: converging, where trial 1 went 7, 7, 13. Run 1's were in the decision's
existing text (a knob's value unstated, three changes with no history entry, tested behaviors the card did not state);
the fix rounds, briefed with trial 1's rule (the shortest fix, a pointer to another decision's owner, "unexplained" where no
source gives a reason), kept the card at 1,958 to 1,954 bytes. The arbiter ruled the last six one-line fixes made with no
fourth run (ask:np-format-run3). The quiz: 11 right, 0 cannot tell, 0 confidently wrong.

## Procedure changes

Shown needed by the builder, filed: 485 T37 and T38 (three cases); the hand-in refused before the close-out met again (485 T27,
open). Trial 1's three lessons (485 T32) were in force and held: the fix rounds added no other decision's behavior.

## For the GM's review

The citation step stays cheap (16 min, down from 26). The close-out is still the cost (about 30 min, about 500k tokens), almost
all of it process-format re-reviewing the decision's earlier conversion, not the citations. The runs now converge. The one
remaining lever is 485 T32 (b), running process-format before the citation step, which this trial did not do (T32 was not
yet on develop when T33's tree was cut).

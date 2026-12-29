# A moved verb of the gate, asked of its lists by `check make-lists`: past commits put to it (532 T88, 2026-12-29)

`past.py <repository> <l7r-gate-checks> <scratch> 2026-12-26` puts each commit of any branch that moved a file `scripts/make/*.mk` to the
built check, as its builder would have been: 170 commits, 75 asked, 95 from before `make-forms.json` stood and so not asked. 6 of the 75
moved a verb.

- **For the verbs**: caught 1 of 1, stopped 0 of 74. It refuses `307213b85b` (532 T77, put out as r765), for `dispatch-dropped` on neither
  list, and passes the same work once mended, `7ab6723978`.
- **For a make file's target**, asked since S862: `6f7476c72e`, a commit that kept unfinished work, whose target `split-names` had no row of the
  index. The fault is a true one.
- **What it cannot show**: one fault is few. The launcher's list had none in these commits; `a_moved_verb_is_handed_by_the_launcher_to_its_own_program`
  shows that one.
- **What r765 cost**: check-4780 ran 10.4 minutes to its red, and the next snapshot, check-4781, began 6 minutes after (`l7r-lane/lane.jsonl`).
- **The step's cost before this**: 0.06 s a run over 88 runs on 2026-12-29 (`make builder-steps-cost`).

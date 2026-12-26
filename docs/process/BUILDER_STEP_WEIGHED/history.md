## 2026-12-23: a list of every builder's steps, judged by another and read by the day (516 T08)

- **Weighed**: the checklists that stood, which ask a task about its approach and none about a builder's time; a new question on one of
  them; or a list of the steps themselves, compared with what the tree runs. Where to ask it: in the builder, at the hand-in, at
  promotion or at validation. Who answers: the author, or another reader.
- **Weighed**: two cases of a step's cost nobody had weighed. The line hand-ins wait in: 501 T91's audit entry stated
  "three flock processes and one more commit a hand-in" and named no waiting, and its waits summed to about 55 hours in a day (RN-242's case, `docs/process/reviewer-notes/part-20.md`).
  Lint: taken out by the GM's ruling in 462's `request.md` (2026-11-28), put back by 464 T123 on 2026-11-30, and taken out again by
  464 T153 (RN-063's case, `docs/process/reviewer-notes/part-10.md`).
- **Taken**: `row_judged`, `taken_out_stays_out`, `asked_at_promotion` and `day_told`, as the task line has them from the GM's message of
  2026-12-23 (516 `request.md`, RN-242). Why at promotion is in why.md's `asked_at_promotion`.
- **Rejected**: a question alone, since the notes that said the same of coverage and of checks moved earlier (RN-210, RN-213) stood
  uncovered: no check asked their questions when the next steps were added. The check in a builder or its hand-in: it would be a
  step of the kind it weighs. Steps standing when the list was made judged one by one first: that would hold the list back, and the
  day's telling names the worst of them.
- **Reopens**: a step met in the builders that neither the check nor the day's telling named.
- **Measurements**:
  - `2026-12-23T15-55-40Z`: every step's minutes on 2026-12-22, the day most rows state, and on the part of 2026-12-23 then gone: the
    line hand-ins wait in had taken more than half of all their time that day.
  - `2026-12-23T17-39-32Z`: 2026-12-22 again, with the calls builders made of the other commands they are told to run: 13 took over
    5 minutes, `make rust-test` 1,046 and `make task-add` 729.

## 2026-12-23: minutes waited on and minutes beside the work are kept apart (516 T08)

- **Weighed**: one figure of minutes for every step, or the waited and the parallel apart.
- **Taken**: `waits_apart`, and `day_told` naming the kind of each step it tells of, from the GM's message of the same day (516's request,
  RN-243).
- **Rejected**: leaving parallel steps out of the day's telling: their memory is a cost the task line has read back, and processor
  time one RN-243 has a parallel step judged on. Taking a step for parallel because it was built to run so: most plan reviews were
  dispatched with nothing left to do beside them.
- **Reopens**: a ruling of the GM's, or a day's figures that show a parallel step slowing the builders by its load.

## 2026-12-26: asked first at promotion, not last (525 T02)

- **Weighed**: the check left after the others, or placed by `GATE_PREFLIGHT_FIRST.promotion_cheap_first`.
- **Taken**: placed so, which puts it before anything compiles. `asked_at_promotion` stands: it is promotion's and no builder's.
- **Rejected**: last, where it stood to use the program the checks had built: it runs on `develop`'s kept tools since a209f79190.
- **Reopens**: the check needing a program that only the batch's own build gives.

## 2026-12-26: a file moved with its text is the same step (503 T58, repair r730)

- **Weighed**: the promotion that moves the builders' files building its own program for this check; every moved file's row judged
  again; or a file known by its name, whatever folder holds it.
- **Taken**: the last, in `row_judged`. A move adds nothing a builder pays for.
- **Rejected**: a build of the promotion's own: promotion runs `develop`'s kept tools on the GM's word of 2026-12-24 (a209f79190). Eight
  rows judged again for a changed path: the reader would weigh rules that did not change.
- **Reopens**: two files that builders read needing one name in two folders, which is refused.

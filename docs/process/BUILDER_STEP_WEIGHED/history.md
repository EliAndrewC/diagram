## 2026-12-23: a list of every builder's steps, judged by another and read by the day (516 T08)

- **Weighed**: the checklists that stood, which ask a task about its approach and none about a builder's time; a new question on one of
  them; or a list of the steps themselves, compared with what the tree runs. Where to ask it: in the builder, at the hand-in, at
  promotion or at validation. Who answers: the author, or another reader.
- **Taken**: `row_judged`, `taken_out_stays_out`, `asked_at_promotion` and `day_told`, as the task line has them from the GM's message of
  2026-12-23 (516 `request.md`, RN-242). At promotion, because a step reaches the other builders when `develop` moves.
- **Rejected**: a question alone, since the notes that said the same of coverage and of checks moved earlier (RN-210, RN-213) were read by
  no one when the next steps were added. The check in a builder or its hand-in: it would be a step of the kind it weighs. Steps standing
  when the list was made judged one by one first: that would hold the list back, and the day's telling names the worst of them.
- **Reopens**: a step met in the builders that neither the check nor the day's telling named.
- **Measurements**:
  - `2026-12-23T15-55-40Z`: every step's minutes on 2026-12-22, the day most rows state, and on the part of 2026-12-23 then gone: the
    line hand-ins wait in had taken more than half of all their time that day.
  - `2026-12-23T17-39-32Z`: 2026-12-22 again, with the calls builders made of the other commands they are told to run: 13 took over 5 minutes,
    `make rust-test` 1,046 and `make task-add` 729.
  - The list met 516 T01's and T21's changes of the recipe and the hand-in before it landed: it named two steps with no row and rows of
    steps that had gone, and showed that a step asked through a shell function was not read, which it now is.

## 2026-12-23: minutes waited on and minutes beside the work are kept apart (516 T08)

- **Weighed**: one figure of minutes for every step, or the waited and the parallel apart.
- **Taken**: `waits_apart`, and `day_told` naming the kind of each step it tells of, from the GM's message of the same day (516's request,
  RN-243).
- **Rejected**: leaving parallel steps out of the day's telling: their memory and processor time are a cost the task line has read back
  too. Taking a step for parallel because it was built to run so: most plan reviews were dispatched with nothing left to do beside them.
- **Reopens**: a ruling of the GM's, or a day's figures that show a parallel step slowing the builders by its load.

## 2026-12-23: a conflict with staging is asked before a builder compiles

- **Weighed**: the GM's words of 2026-12-23: "anytime we are about to kick off a compile in a builder ... that is the point at which we
  should check for a merge conflict, because if we already know that there will be a merge conflict, then we will want to resolve it. ...
  if you're in the builder, then the act of doing that will check for a conflict with staging and then bail immediately with an error
  message directing you what to do next. ... go ahead and do it". Which commands refuse and which only tell.
- **Taken**: a step of `make builder-checks`, `scripts/gates/meets-staging.sh`, its row in the list for `row_judged`, asked only where the
  run would compile (`CRATE=` given, code changed): the reader refused it on the other runs, which it spares no compile. It asks the
  hand-in's own question by the hand-in's own rules, so it refuses nothing the hand-in would take; a question that cannot be asked stops
  nothing; `STAGING_CONFLICT_OK="<reason>"` goes on. `ONTO_STAGING=1`, the command it names, no longer asks a green of a resolution.
- **Rejected**: a refusal in `make rust-test` and `make crate-checks`: a builder in the middle of its work would resolve one busy file
  several times. They print one line. Merging `staging` into the tree unasked: the builder would not know its tree had moved.
- **Reopens**: a hand-in that passed where this refused, or `STAGING_CONFLICT_OK` taken in more than 5 of the last 50 landed tasks (a GUESS).
- **Measurements**: of 74 hand-ins from 19:58Z on 2026-12-23 to 00:23Z, 18 were refused for a conflict, in 13 of 40 tasks; 7 of those
  compiled and tested again (the coordinating session's count).

## 2026-12-24: every compile of a builder's refuses it, and the answer comes in time

- **Weighed**: the GM's words of 2026-12-24: "the fix was to make it so that prior to running any compilation within a builder, we would
  immediately check whether or not there would be a merge conflict with ... the staging branch, so that we would not waste time compiling
  something that we would definitely need to recompile anyway".
- **Taken**: `make rust-test` and `make crate-checks` refuse as `make builder-checks` does, with the same escape; the
  entry above had rejected that. A tree that is resolving a conflict is told of the next one in one line and compiles, so that the
  resolution can be tested; `make builder-checks` refuses there as well. Only the paths both sides changed are read.
- **Taken**: the same day, an ask not answered within its limit refuses too, saying what the time went to, for the coordinating session
  to mend. The limit is not raised.
- **Rejected**: the one line in place of the refusal: 784 of the day's 785 runs of `make rust-test` cut their output or sent it to a file.
- **Reopens**: what reopens the entry above.
- **Measurements**: of 118 asks replayed against `staging`, 49 conflicted in code when they were asked; of the 69 that did not, 15 did within 10
  minutes and 42 within 30. An ask that met a conflict in a plan took 2 s where the machine let it, and a median of 7 s at a load of 100 on
  22 cores, where 2 of 19 passed the limit: a refusal there would have stopped sound work. With each thing read once
  (the same evening), 24 whole asks over 8 held trees at a load of 45 to 71: median 1.3 s, longest 5.4 s, from an unoptimized build; the 24
  asked in turn of the build before it: 1.6 s and 5.3 s.
  Later 1 of 40 passed the limit at a load of 47: work that edited `research/source-attempts.jsonl`, 19 MB, whose union merge stops nothing.
  With such a file left unread, 40 asks over 9 held trees at a load of 50 to 56: median 1.3 s, longest 3.4 s.

## 2026-12-24: a retired decision keeps its rules as decided (523 T15)

- **Weighed**: the command these rules held is gone. Either the card says only that the decision is retired, or it keeps each rule as it
  was decided, under the word that nothing fires.
- **Taken**: the second: `quick_first`, `same_two_engines` and `never_on_a_time` say what a new comparison command would have to answer.
  The one page that still instructs the first is cited to it, and its rewrite is filed as 524 T20.
- **Rejected**: the bare notice, which would lose the old decision's refusal, its key and its escape.
- **Reopens**: a command that times two engines against each other is built.
- **Measurements**:
  - `results/2026-12-24T14-35-43Z/` - what still names the command: no make target, no code, three documents, and no firing in the guard
    log as kept. The retirement holds.

## 2026-11-19: retired with the Python engine (444 T39, 449 T223)

- **Weighed**: the comparison ran the Python engine, deleted by 444 T39 on 2026-11-07 (commit ea5638968e). Its name stayed in the
  Makefile as a target that ran nothing and passed; 449 T223 weighed, for each such name, wiring it to a tool that does the job now or
  removing it.
- **Taken**: removed: the names whose job left with the Python engine went, with what called them. Nothing replaces this decision.
- **Rejected**: leaving the name, which told its caller a check had passed when none had run.
- **Reopens**: a command that times two engines against each other is built.

## 2026-10-27: one run a version in every form (436 amendment 1)

- **Weighed**: the quick form ran each engine 6 times and the wider forms 3 times. Either the repeats stay, to read small changes, or each
  engine runs once.
- **Taken**: once in every form, repeats a setting for rare use (the GM's words, 436 `spec.md`, Amendment 1). `quick_first` did not change:
  a quick run is one by its seed and size, not its repeats.
- **Rejected**: the repeats as the default: a change of 1 to 3% is not worth the longer runs.
- **Reopens**: a change too small for one run to show must be read as a matter of course.

## 2026-10-27: the quick comparison comes first, enforced (436 T01)

- **Weighed**: the command always ran the full sweep. Either a quick form is offered and advised, or the wider forms are also refused until
  it has run (the GM's words, 436 `request.md`). And how a form is told: by which variable is set, or by the count compared.
- **Taken**: refused, as `quick_first`, with the pair known as `same_two_engines` says (436 D5, D6) and no exit on a timing, as
  `never_on_a_time` says (436 FR-007).
- **Rejected**: the quick form offered and only advised (436 `request.md`): a session left to choose may pay for the wide run first.
  Telling the form by which variable is set: `HOUSEHOLDS=20,40` read as quick and skipped the refusal (436 `spec.md`, Review history,
  round 1).
- **Reopens**: the wider run is cheap enough that the quick one saves nothing.

## Where the code and the text disagreed at the close-out (523 T15, drift run 1)

- **Weighed**: the page brought to the text, against the text to the page, for what process-drift found. `The questions (answer each in the task's plan, in a sentence or two)` in `performance-checklist.md` (524 T20): lines 57-61 give the retired rule as live: they tell the reader to run `make perf-ab A=<parent>`, `AA=1` and `FULL=1`, and say a wider run with no quick one "is refused", but the command is deleted and nothing refuses.
- **Taken**: the text stands, decided before the conversion ("Retired: `make perf-ab` and `perf_ab.py` were deleted with the Python engine"), and the page is to follow: question 5 of `performance-checklist.md` is rewritten for the Rust stages and its citation of this decision taken out, filed as 524 T20.
- **Rejected**: the text brought to the code: it would accept what the faults do: a [perf] task's author is sent to a command that no longer exists and relies on a refusal that never fires, so a wide comparison made another way goes ahead with no quick one first.
- **Reopens**: a `make perf-ab` target is found still working on the current engine, timing two commits and refusing a many-seed or `FULL=1` run that has no one-seed record of the pair (524 T20).

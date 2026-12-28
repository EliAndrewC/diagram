A step is added to every builder only when its cost has been weighed by someone other than its author

A step is what every builder runs, waits for or is told to read: `make builder-checks`, `make builder-done`, the brief, the files of
`docs/instructions/builder/`. Each has a row in `rust/gate/crates/checks/builder-steps.json`.

- `row_judged`: a step with no row is refused, and so is a row added, or asking more minutes, in a day or a run, more commands or more bytes than it did, until the
  `builder-step-check` agent has adopted the answers it holds; while that agent is at work it passes, by `reader_asked_as_it_lands`. An answer changed afterward asks again. A file grown more than
  `GROWN` bytes past what its row states is refused until the row states them. A file is known by its own name, so one moved to
  another folder with its text is the same step, whichever folder its row names; a second file of the same name is refused.
  A file the brief points a builder to is a step whether or not it names a command: a document the brief names, or a file it writes for
  the builder. It stands with its size in `points_to` of the brief's row, and is refused where it is missing there, or grown past it by
  `GROWN` bytes, a written one by `ASKED` letters of its source's words. A document that only a task's procedure names is not one.
- `worth_weighed`: a program weighs such a row before any reader does. `faults` says what one counted fault is, how many came in how many days, whether the step
  caught them or they came without it or despite it, the minutes one costs a builder where the step is not there, and the file of the repository that holds both numbers. Under `FEW` faults, faults that came despite the step, a number its
  file lacks, or no more minutes saved a day than builders wait on the step, and it is refused with no reader asked; a page's minutes are no fewer
  than its bytes take to read. The reader is given the row's words in its prompt and answers two questions of fact alone: is each thing counted the
  fault, and is the step none that is `out`. Its instructions change only with the recorded cases run again
  (`measurements/2026-12-28/s2625-steady-verdict/`), each step judged the same in every run.
- `reader_notes_filed`: the reader also notes of a page each rule the same builder is told twice and each passage that is for few, and of a command a step that does
  the same. A note moves no verdict; those of a step it adopts are filed as one task. Both answers are settled before it opens a file for them.
- `should_stated`: a new row, or one brought back, also says what one run should take in processor seconds (`should`), the parts that adds up from
  (`should_sum`, each with its size, within `OFF`) and what it takes (`takes`); at `TIMES` times the sum or more, `task` names an open task that goes on. A row that lacks one is
  refused, and a `should` raised wants the reader's verdict again. A row that stood before is asked only once one of the four moves on it,
  and a page builders read never.
- `taken_out_stays_out`: a step whose row says `out` may not run again, nor its row be dropped or reopened, without the GM's words, dated,
  in the row's `returned`. A step run by a knob that is off by default does not count as running.
- `asked_at_promotion`: the list is compared with the tree at each promotion of `staging` to `develop`, never in a builder but for the note of `own_page_told`. One
  finding is red there and ejects the change that added the step: one the GM had taken out (`taken_out_stays_out`). Whatever else this
  card refuses, a step its reader refused too, stops nobody: it is filed, one task a step, first in the queue, and `develop` moves (`RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed`). A list or a tree that
  cannot be read is red too.
- `reader_asked_as_it_lands`: the lane's runner starts one `builder-step-check` agent on the rows of `staging` that want a verdict, at each poll
  and before each promotion. A row whose reader is at work, or adopted it since, turns no promotion red and is only noted. One
  that its reader refused, that `TRIES` readers ended on with no verdict, or that nobody was asked of is filed as a task, first in the queue, once `develop` holds it.
- `verdict_files_itself`: `make builder-step-judged` puts the verdict on `staging`'s row in a commit of its own, and no answers of a fix by
  hand are asked for it. A verdict on answers changed since is refused. A row not yet on `staging` takes it in the tree that holds the row.
- `refused_taken_out_next`: a refusal filed by `make builder-step-judged` puts the task its row names at the head of the priority's list, behind the
  names the GM called a priority that head it and the removals whose refused rows take more minutes a day. A row that names no open task is said, and the
  same command asked again places the one named since. `make pace` counts the refused steps that still run, their minutes a day and since when; one
  that runs on a day after its verdict is past the limit.
- `own_page_told`: a change that itself asks more of builders than the rows say is told so in its builder's tree, by the size check, which
  runs there already: a page taken past its row by its bytes, with how much to cut, or by a command it names; a new page
  with no row; a step of the two commands with no row; a command the brief names, or a file it points to, that its row lacks; a refused row made to ask more; a row whose own figures refuse it. It is a note: nothing turns red and no verdict is waited
  for. What another change added is not told, nor a row that waits for its reader's verdict.
- `waits_apart`: each row says whether the builder waits on the step (`blocking`), works beside it (`parallel`, with what in the
  logs shows it) or that nobody measured which (`not measured`). A row that says none of the three, or `parallel` with nothing
  shown, is refused: with no logs to show, its author writes `not measured`. Time is a reason against a step only where the builder
  waits; the two are never summed.
- `day_told`: once a day what a run of each step took, in minutes and memory, is set against what its row states a run (`minutes_day` and
  `gb_min_day` over `runs_day`, which a logged row must give), and the coordinating session is told of each past `PAST` times either, where
  the day's runs together are over by more than `OVER_MIN` minutes or `OVER_GB_MIN` gigabyte-minutes, with whether the step is waited on or
  parallel. A step no dearer a run that ran more often, over its day by `OFTEN_MIN` minutes, is told once, and again only at `PAST` times
  that. So is each step in the log that no row names, every day; a command its row calls one of its `readings`, which few builders run, is
  not. What the machine slept of a step is left out. A call
  is a command's only as far as that command ran, by the lines its run wrote, and a run followed over several calls counts once. A refused step's memory is held against `gb_min_measured` where its row has it. The session makes each one cheap, moves
  it to promotion or validation, or takes it out; one with no row that is to stay gets a row, judged as `row_judged` asks.

**Escape**: none; a step that must go in at once goes in with its row judged.

**Instead**: ask the fault at promotion or validation, once for all. The questions are `docs/process/builder-step-checklist.md`'s.

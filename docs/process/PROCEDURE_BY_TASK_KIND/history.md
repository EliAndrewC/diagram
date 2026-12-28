## Each kind of task may have its own procedure (2026-12-12, 485 request.md, 485 T02, 485 T03)

- **Weighed**: one opening and one close for every task, or a procedure for each kind; whether the kind of change a task already carries
  could say which; and whether a kind may drop the plan review. For `one_procedure_a_brief`, `opening_check_first` and
  `one_decision_in_scope`, 485's spec and plan and 485 T03's plan section record the choice and no alternative to it.
- **Rejected**: one procedure for every task: in the measured conversion of 483 T33, three plan reviews with their `make decide`, claims
  triage and hand-in took 6.6 of 50.5 minutes, on a kind of task with a validation of its own (485's spec).
- **Rejected**: the kind of change as the procedure's name: the GM agreed that the two are not one to one, and wanted procedures grouped
  under the kinds of change (485 request.md, 2026-12-12).
- **Rejected**: a kind dropping the plan review with nothing named in its place: it would be judged by nobody (485's spec, US1
  scenario 4).
- **Taken**: `own_procedure_named`, `close_out_replaces_review`, `one_procedure_a_brief`, `opening_check_first` and
  `one_decision_in_scope`, for `why.md`'s reasons; the conversion is the first kind. Answers RN-189 with `own_procedure_named`.
  Answers RN-189 with `close_out_replaces_review`.
- **Reopens**: more than 5% of the last 50 tasks closed by a procedure mended later for a fault a plan review reads for (a GUESS).

## A fix-up is not checked (2026-12-12, 485 T03)

- **Weighed**: a batch's fix-up whose tasks run procedures: their opening checks run on it, or only a line naming each procedure.
- **Rejected**: the checks: a fix-up mends the batch's reds in files its tasks already changed and declares no scope of its own, and
  refusing it would stall the batch (485 T03's plan section, after its review's second round).
- **Taken**: the line alone, in `opening_check_first`, for every procedure.
- **Reopens**: a fix-up that carried a task past its procedure's scope (no source names a trigger).

## The conversion's records, not its feature's files (2026-12-12, 485 T10)

- **Weighed**: any file of the conversion's feature let into its scope, or only the records written for it.
- **Rejected**: any file: the first check passed the feature's own spec as part of a conversion.
- **Taken**: the records alone, in `one_decision_in_scope`, from the one list the close-out reads too.
- **Reopens**: a conversion refused for a file a `make` target wrote for it.

## The filing answers for the line (2026-12-13, 485 T17, 485 T18)

- **Weighed**: a conversion's line and queue entry left for the brief to refuse, or held and written at the filing.
- **Rejected**: left to the brief: the first conversion filed so, 483 T59, was refused twice, for its bare ident and then for want of a
  queue entry's files.
- **Taken**: `ident_held_at_filing` and `queued_at_filing`, the entry then listing the files that cite the ident too.
- **Reopens**: a conversion's first brief refused for its line.

## A repair is not checked again (2026-12-16, 485 T155)

- **Weighed**: the conversion's opening check run on every brief of the task, or on its first alone.
- **Rejected**: on every brief: a repair of 485 T136 was refused for two files whose citations 485 T136 had itself moved or removed.
- **Taken**: the first brief's alone, in `opening_check_first`.
- **Reopens**: a repair that carried a conversion past its scope and was found only at the close-out.

## The scope read at the brief (2026-12-18, 490 T72)

- **Weighed**: a conversion's scope taken from the list its queue entry was given at filing, or read from what cites the ident when the
  brief is asked for; and what a listed path outside the scope means.
- **Rejected**: the filed list: two conversion trials had a first brief refused over a path gone stale.
- **Rejected**: every path outside the scope let through: a task declaring files past one decision is still refused (485's spec, FR-006).
- **Taken**: the scope read then, in `one_decision_in_scope`, and the directory alone listed, in `queued_at_filing`.
- **Reopens**: a conversion refused for a path that had been in its scope, or let through with one that never was.

## An ident of its own (2026-12-25, 528 T35)

- **Weighed**: which decision owns the procedures: `PLAN_REVIEWED_BEFORE_TICK`, `BUILDER_BRIEF_FROM_TOOLING`,
  `DECISION_FILES_HELD_TO_FORMAT`, or an ident of its own.
- **Rejected**: `PLAN_REVIEWED_BEFORE_TICK`, the nearest: it says what holds a tick and takes a close-out's record in the review's place,
  but not which tasks have a procedure or what one must hold, and either changes without the other.
- **Rejected**: `BUILDER_BRIEF_FROM_TOOLING`: the brief carries a procedure as it carries every other line, and the filing, the queue and
  `make quick` read it too.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it is about one kind's product. Its `format_before_citations`, asked in the same opening
  check, stays its own.
- **Taken**: this ident, each rule as the code has it; no behavior changed, and the repair of a close-out that `why.md` says the code
  refuses is filed as 528 T105. How a conversion's close-out is run, and that it and the
  applying of a verdict are work of their own, is left to the decision 528's group `CLOSE_OUT_RUN_BY_SCRIPT` makes.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-09-02Z/` - 113 conversions and 73 close-outs tagged, and no task of any other
    procedure; opening checks refused 3 tasks' briefs, none since 2026-12-18.
- **Reopens**: a rule of the procedures found in the code that this card does not hold.

## A conversion's file in place of its queue entry (2026-12-25, 498 T36)

- **Weighed**: the queue entry written still for a conversion filed as a line, or no such entry.
- **Rejected**: the entry: no task is filed as a line any more, and a task's file says in `touches` what its entry said (498 T36's plan
  section).
- **Taken**: `queued_at_filing`, by the file alone.
- **Reopens**: a conversion offered beside a task that changes the same directory.

## No scope from a queue entry (2026-12-26, S1872)

- **Weighed**: a conversion's scope widened by the paths its queue entry listed, against the scope read from its ident alone.
- **Rejected**: the entry's paths: the filing writes none since 498 T36, and no code reads a `queue.txt` any more.
- **Taken**: `one_decision_in_scope`: the ident's directory, the files citing it, their tests and the
  conversion's own records.
- **Reopens**: a conversion refused for a file it must change that none of these reaches.

## A standalone task's file is a feature conversion's record too (2026-12-28, S2052)

- **Weighed**: whose conversion may write a standalone task's file: a standalone conversion alone, as S1505 left it, or a feature's too.
- **Rejected**: a standalone one's alone: since S21 the refusal to file in a full or closed feature prints the command that files the
  finding as a standalone task, and the hand-in then refused the file that command wrote.
- **Rejected**: only a file the conversion itself adds: the scope is told by path alone, and a standalone conversion's is not held to it.
- **Taken**: `one_decision_in_scope`, its words unchanged: the file of any standalone task, open or closed, and nothing else in their home.
- **Reopens**: a feature's conversion that changed a standalone task it neither filed nor finished.

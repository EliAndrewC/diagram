## Nothing compiles in a light tree (2026-12-19, 497 T07, 497 T09)

- **Weighed**: the GM's proposal of builders set aside that cannot compile (497 T07; `specs/497-lane-builder-followups-6/request.md`), and
  what holds such a builder to it: the guard on its commands alone, or the compiling steps and the tool wrappers refusing too.
- **Taken**: `nothing_compiles_there`, in all three layers, the light count kept at none until they stood.
- **Rejected**: an escape from the guard, since the other layers would refuse the command all the same.
- **Reopens**: a build found run in a light tree.

## Code goes back to a Rust builder with its work (2026-12-19, 497 T09)

- **Weighed**: what becomes of a light task that turns out to need code, and how its work is kept.
- **Taken**: `code_turned_back`, the work at a ref of its own and a line of the pool's log making the task a Rust builder's.
- **Rejected**: the work kept as a done commit: the queue reads one as built and would not offer the task again.
- **Reopens**: over 5 of the last 50 tasks handed a light tree turned back (a GUESS).

## A conversion files the code work it exposes (2026-12-19, 497 T09)

- **Weighed**: the GM's question, whether a conversion should do the code work it exposes or file it as tasks that are no document's
  (497 T09; `specs/497-lane-builder-followups-6/request.md`).
- **Taken**: filed, the answer the session gave him, as the conversion procedure's opening check already had it:
  `conversion_not_turned_back`.
- **Rejected**: the conversion turned back as any other task is: the fault is a task of its own.
- **Reopens**: the GM's word.

## A stopped hand-in's work is read from HEAD (2026-12-20, 497 T85)

- **Weighed**: the work read from the tree's recorded start always, or from HEAD while a hand-in stands stopped.
- **Taken**: HEAD, in `code_turned_back`, one reading for the hand-in and `make builder-checks`.
- **Rejected**: the recorded start: a stopped hand-in has moved the tree onto `staging`, whose own code then read as the builder's.
- **Reopens**: a light tree refused for code it did not change.

## A guard's suite runs on the kept guard (2026-12-21, 500 T09, 500 T18)

- **Weighed**: `make guard-messages` skipped in a light tree, or its suite run on develop's kept guard.
- **Taken**: the kept guard, the GM's ruling (500 T18), in `nothing_compiles_there`.
- **Rejected**: the suite as it stood, which found no guard, failed 119 of 128 cases and started a build there; and skipping it (500 T09),
  which only noticed the case.
- **Reopens**: a light tree's suite judges a guard whose code the tree changed.

## A document is told by its place, not its name (2026-12-23, 497 T73, 500 T35)

- **Weighed**: a list of the data files that count as documents, against every data file under `docs/` or `specs/`.
- **Taken**: the place, in `code_turned_back`.
- **Rejected**: the list. A light task of documents alone was turned back on four records its own closing steps had written (497 T73), and
  each new record was code until a builder met it (500 T35).
- **Reopens**: a crate compiles in a file of `docs/` or `specs/`.

## An ident of its own (2026-12-25, 528 T49)

- **Weighed**: `MEASURED_MAX_BUILDERS`, `BUILDER_TREES_FROM_POOL`, `WHO_MAY_WRITE_WHERE`, or an ident for what a light tree may do.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it says how many light builders there are and which tasks are theirs; another count would not
  mean weighing again what their trees may do.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it says how a tree is made, handed out and dropped, for a light tree as for any.
- **Rejected**: `WHO_MAY_WRITE_WHERE`: its guard carries the refusal, but it holds a builder to its tree, whatever it runs there.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-18-00Z/` - 19 of 502 tasks handed a light tree turned back; 26 builds refused there, 12 of them a
    path through the folder `rustc` read as the compiler (filed as 527 T72).
- **Reopens**: a rule of what a light tree may run or hand in found in the code that this card does not hold.

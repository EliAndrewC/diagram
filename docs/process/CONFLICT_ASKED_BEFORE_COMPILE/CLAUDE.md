A builder's work that conflicts with `staging`, or gets no answer whether it does, is refused before it compiles

- `conflict_refused`: `make rust-test`, `make crate-checks`, and `make builder-checks` where it would compile (`CRATE=` given, code
  changed), stop before compiling where the work would conflict with `staging`'s tip in a file of code (`documents_told` has the rest). Instead: the `make builder-done ... ONTO_STAGING=1`
  the refusal prints, the conflicts resolved, then the same make again.
- `documents_told`: a conflict in documents alone, by the paths a hand-in asks no compile for (`docs/` but its settings, `specs/`, the logs, any
  `.md`), is told in one line and refuses nothing; the hand-in stops on it, and it is resolved there. One file of code among them refuses.
- `hand_in_question`: what is asked is what the hand-in would stop on: the tree's whole work, uncommitted edits and new files with it, by
  the hand-in's own merge rules. A conflict those rules resolve is none. Nothing in the tree moves.
- `handed_in_trees_asked`: only a tree a builder holds and hands in onto `staging` is asked. A tree no task holds, a batch's
  fix-up and an integrate repair are not.
- `resolution_tested`: a tree already resolving a conflict is told of a new one in one line by `make rust-test` and `make crate-checks`,
  which go on. `make builder-checks` refuses there too. A tree is resolving from the stop of its `make builder-done`, `ONTO_STAGING=1` or
  not, until a later run of it ends: the conflicts resolved, or even staged, do not end it.
- `silence_refused`: no answer in `LIMIT`, 10 s (a GUESS), refuses all three makes, in a tree already resolving a conflict too, saying what
  the time went to. Instead: the
  builder reports those lines, and the coordinating session mends what is slow. The limit is not raised.
- `unaskable_goes_on`: where the question cannot be asked at all (git fails, no build of the tool stands, or one too old to know the
  question), one line says so and the make goes on.

**Escape**: `STAGING_CONFLICT_OK="<reason>"` on the make, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks, for a compile
wanted before the conflict is resolved or the check mended. It passes `conflict_refused` and `silence_refused`, and is logged.

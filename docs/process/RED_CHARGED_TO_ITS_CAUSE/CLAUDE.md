A red puts out the changes that caused it and no others, and nothing where the cause is elsewhere or already mended

Promotion checks a snapshot of `staging` before `develop` moves to it; validation checks a batch before `main` does. Either may search a red
set by running prefixes of it.

- `develop_asked_first`: before promotion puts out a change that its record names, or that the search met with no green run before it, the
  red is run on `develop`. A red there is owed as one repair of `develop`. Validation asks `origin/main` the same of a crate's or a hook
  suite's red.
- `asked_afresh`: a run that asks whether a red is there without the changes charged stands on no kept green.
- `absence_not_charged`: a prefix that lacks a revert, a repair or a `[blocking]` fix of the set runs with it applied. A red owed to what the
  prefix lacks charges no change; where no run tells which change brought it, it is filed as the hand-ins' and none is put out.
- `cured_red_passed_over`: a prefix red only in tests that the whole set passes is no hit, and the search goes on. A build, a lint or a red
  whose output names no case still is.
- `moving_suite_red_run_again`: where a prefix fails other cases of a hook suite than the snapshot did, promotion stops searching and runs the
  red checks once more on the snapshot. It is held if a case fails twice or anything else is red, else promoted.
- `known_red_charged_once`: a case that a red change still on `staging` already failed is charged to no other change while its repair is open.
- `failing_line_names_change`: a refusal naming a failing line blames the change that last wrote that file, never one holding a document it
  cites; no change, where a commit outside the batch wrote it last.
- `refused_changes_ejected_together`: every change that validation's refusals name is put out in the one attempt, and what is left is asked
  the same checks again, but for the review gate, until they name none.
- `mended_red_ends_search`: promotion's search ends, with nothing put out, once `staging` holds a hand-in naming the red or passes the red's
  own tests. The next snapshot reaches past the mend and judges it.
- `mended_red_starts_no_builder`: before a red costs a builder, its tests are run on `staging`'s tip; where they pass, the repair is closed or
  never filed. A change its revert took out is not asked. A red an open or just handed-in repair answers joins that one.
- `hand_eject_on_ruling_alone`: `make lane-eject` puts one change out of an open batch only where a round arbiter's ruling names the batch and
  asks that task ejected. It is refused otherwise, with no escape: ask for the ruling with `make arbiter-ask`.

Work built on an ejected change is `DEPENDENT_WAITS_FOR_REPAIR`'s; a refusal naming no change, `FOREIGN_RED_EJECTS_NOTHING`'s; a red
naming no unit, `RED_BATCH_SEARCH.unnamed_red_not_split`'s.

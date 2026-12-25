A change put out by mistake costs a revert, a repair and a builder with nothing to mend, while the real fault stays and reddens the next set.
What a check prints says where it is red, and the record says who edited the file; neither says who broke it.

- `develop_asked_first`: taking changes out of `staging` cannot cure a red `develop` has. The search takes `develop` as green without
  running it, so a red of `develop`'s own would fall on the first change of the set. A search that ran a green prefix has its evidence and
  asks nothing.
  - Validation asks only what a run over a few crates or suites answers. A lint, a coverage gap or a review's finding stays the change's; the
    question costs one short run, where asking those would cost a whole gate.
  - A `[blocking]` fix that waits past the snapshot's end is the sign that `develop` is red, so `develop` is asked before anything is placed.
- `asked_afresh`: a kept green is keyed by the files a test is built from and says nothing of the machine. A test that reads the machine can be
  red now while its green, hours old, stands. The search's own prefixes keep theirs: they rest on a `develop` just asked afresh.
- `absence_not_charged`: a prefix is a state nobody handed in. Without what it was written on, a sound change is red for that alone.
  - A fix that does not apply to a prefix is left out of it. One built on a change the prefix lacks may be red itself, so the prefix is run
    again without it.
  - Where both runs are red, each change up to the fix's base is taken out in turn, and the one whose absence helps is charged.
- `cured_red_passed_over`: the search asks whether the set's red is in the prefix, not whether the prefix is green. A change whose fault a later
  one mends would else end it, and could not be put out either. The rule stops where the output names no failing case, since such a red may
  hide the set's own behind it.
- `moving_suite_red_run_again`: a red that moves from case to case blames no change; the suite is reading something of its surroundings. Hook
  suites alone are read so, because their failing cases are listed whole in their output. A snapshot held stays so until `staging` moves.
- `known_red_charged_once`: a red change whose revert could not be made is red in every set through it. The failing case is compared and not the
  suite, since one suite may hold another change's red too. Where the repair is in and the case still fails, the repair is what is put out.
- `failing_line_names_change`: a message cites the rule it applies beside the line that breaks it, and whoever last edited the cited document
  is not at fault.
- `refused_changes_ejected_together`: taking a change out can bring to light a refusal it hid, and each one met by a fresh attempt costs that
  attempt's minutes. The review gate is left to the next attempt: it was slow under load and had not refused after an ejection.
- `mended_red_ends_search`: a search can run for hours over a red already repaired, and put out the change its fix stands on. A fix filed by hand
  names nothing, so the tests are run too, once for each tip that touched the red's crates or suites.
  - A check under way is not stopped, since it would outlive a stop of the lane in a process group of its own.
  - A hand-in that names the red and does not mend it costs one more snapshot, a price accepted.
- `mended_red_starts_no_builder`: `staging` moves on while a set is checked. The re-run costs less than the builder that would find nothing.
  - A reverted change's tests pass because it is gone, so closing its repair would lose the work.
  - A red merge of `main` is not asked either: its repair is filed once only, and a red that came back would have none.
  - Validation re-runs a red only where one step over a few crates answers all of it.
- `hand_eject_on_ruling_alone`: a batch can stop on a refusal that names no change while the cure is to take one out. A ruling lists the changes
  it keeps as well, so the task must follow a word for ejecting, in one clause. The runner makes the ejection, under its own locks.

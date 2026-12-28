A change put out by mistake costs a revert, a repair and a builder with nothing to mend, while the real fault stays and reddens the next set.
What a check prints says where it is red, and the record says who edited the file; neither says who broke it.

- `develop_asked_first`: taking changes out of `staging` cannot cure a red `develop` has. The search takes `develop` as green without
  running it, so a red of `develop`'s own would fall on the first change of the set. A search that ran a green prefix has its evidence and
  asks nothing.
  - Validation asks only what a run of the red's own crates or hook suites answers, however many they are. A lint, a coverage gap or a
    review's finding stays the change's; the question costs one short run, where asking those would cost a whole gate.
  - A `[blocking]` fix that waits past the snapshot's end is the sign that `develop` is red, so `develop` is asked before anything is placed.
- `prefix_before_asked`: an earlier change can alter a check's rule, or code a crate is built on, and the red then lands on whoever edited
  the file or the crate next. `develop` is green there, so asking it says nothing. The run costs one crate's tests or the red checks, against
  an ejection, a repair and a second red snapshot.
  - The set's first change is not asked, since `develop` stands just before it.
  - A later change can break a crate it never touches, through code the crate is built on. `develop` and the state before the placed change are
    green then, just as they are for a red of the change's own. Only a run that ends with the change tells the two apart. The set's last
    change has none after it, and is not asked.
  - Validation asks a check's finding or a coverage gap by a whole gate, having no shorter run for one, and by one gate more where the finding
    is asked at the change too. It pays that here and not for `origin/main`, since the changes before are untested together while `main`
    passed its gate.
  - A refusal's row is asked by the first pass alone, or by `make quick` for a file's size, and only where the row names a file that stood before
    the change: nothing earlier can have brought a row on a file the change made.
- `asked_afresh`: a kept green is keyed by the files a test is built from and says nothing of the machine. A test that reads the machine can be
  red now while its green, hours old, stands. The search's own prefixes keep theirs: they rest on a `develop` just asked afresh.
- `absence_not_charged`: a prefix is a state nobody handed in. Without what it was written on, a sound change is red for that alone.
  - A fix that does not apply to a prefix is left out of it. One built on a change the prefix lacks may be red itself, so the prefix is run
    again without it.
  - Where both runs are red, each change up to the fix's base is taken out in turn, and the one whose absence helps is charged.
  - No run tells where two changes bring one red, or where the change to take out is one that the fix or a later change needs.
- `cured_red_passed_over`: the search asks whether the set's red is in the prefix, not whether the prefix is green. A change whose fault a
  later one mends would else end it, and could not be put out either. The rule stops at a build, a lint or a red whose output names no
  failing case, since such a red may hide the set's own behind it.
- `moving_suite_red_run_again`: a red that moves from case to case blames no change; the suite is reading something of its surroundings. Hook
  suites alone are read so, because their failing cases are listed whole in their output. A snapshot held stays so until `staging` moves.
- `known_red_charged_once`: a red change whose revert could not be made is red in every set through it. What is compared is the failing
  case. A snapshot that holds the change with no repair puts nothing out for that case, and its other reds are charged as ever. The wait
  ends with the repair on `staging`. Where the case still fails with it, the search is run, and puts out the repair or a later change
  that broke the case again.
- `failing_line_names_change`: a message cites the rule it applies beside the line that breaks it, and whoever last edited the cited document
  is not at fault. Where a commit outside the batch wrote the file last, no change of the batch is blamed.
- `refused_changes_ejected_together`: taking a change out can bring to light a refusal it hid, and each one met by a fresh attempt costs that
  attempt's minutes. The review gate is left to the next attempt because it is the slowest of the first pass's gates, and asking it would
  lengthen every asking.
- `mended_red_ends_search`: a search can run for hours over a red already repaired, and put out the change its fix stands on. A fix filed by hand
  names nothing, so the tests are run too, once for each tip that touched the red's crates or suites.
  - A check under way is not stopped, since it would outlive a stop of the lane in a process group of its own.
  - The next snapshot reaches past the mend and judges it. A hand-in that names the red and does not mend it costs that one more snapshot, a
    price accepted.
- `mend_tried_before_ejection`: taking a change out takes out what was built on it, its mend too. The search asks for the whole red's mend, and
  a set may be red for two changes with one of them mended. A red that no short run answers is asked by its whole check: one more
  prefix's time, against a repair.
- `mended_red_starts_no_builder`: `staging` moves on while a set is checked. The re-run costs less than the builder that would find nothing.
  - A change its revert took out is not asked: its tests pass because it is gone, so closing its repair would lose the work.
  - A red merge of `main` is not asked either: its repair is filed once only, and a red that came back would have none.
  - Validation re-runs a red only where one step (lint, format, tests or coverage) run over the red's own crates, however many, answers all
    of it. A build, a hook suite's red or a review's finding goes on as it stands, because no such run answers it.
  - A red that an open repair answers, or one handed in since the snapshot was cut, joins that repair: a second builder would do the same
    work.
- `develop_red_promoted`: such a batch makes `develop` no worse, and what waits behind it is good work.
  - A build that fails hides what else would fail, so neither side's failures are then known whole.
  - What a test said is compared too, since a list may have grown by a file of the batch's.
- `hand_eject_on_ruling_alone`: a batch can stop on a refusal that names no change while the cure is to take one out. The task must follow a word
  for ejecting in the ruling, in one clause. The runner makes the ejection, under its own locks.
  - Validation's runner alone reads the request, so a snapshot of promotion's is refused. Why promotion was given no such command is
    unexplained: no source weighs it.

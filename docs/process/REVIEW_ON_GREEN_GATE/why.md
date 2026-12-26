A gate that goes red under a running review makes the review worthless: its verdict is about content that has to change. A review
costs minutes, and reading the gate costs seconds.

- `green_first`: a red gate is found before the agent starts, never while it runs. The price is that the review's minutes come after the
  gate's and not beside them. The rule covers the five checks that read a drawn map or sheet, since those are what the gate judges;
  another agent whose prompt only mentions one of them is not held.
- `snapshot_judged`: a working tree is moved by every edit made in it, while a snapshot's gate changes only with its own commit. It reads
  `green` only for the engine key the snapshot was taken at, and `red` where its run ended with no result or left no record. A unit with
  no snapshot has only the tree's stamp to be judged by.
  - A fault of the code: the review of a unit with no snapshot is recorded at an engine key the tree keeps until a `.py` file is newer,
    and the engine has none left, so that key can be an old one. The gate's color is asked afresh and is not touched by it.
- `one_sided_escape`: for a review that rightly goes alone, such as one started beside a gate that is still running when the wait is not
  worth it. The dispatch still counts as a review: its content is recorded and its round counted.
  - The reason is read only in quotes, `PAIR_OK="<why>"`: in free prose nothing says where it begins and ends. It is asked only where the
    gate is not green, since a green gate leaves nothing to escape.
- `red_refused`: a verdict on a red gate is voided by `red_voids`, so a review let through there is spent for nothing. The refusal stops
  at `red`: a running gate may still go green, so there `PAIR_OK` holds. Without `PAIR_OK` a red gate is refused by `green_first`.
  - `GATE_RED_OK` is for a reading that goes into a research file, say, and not into a verdict; `red_voids` still applies to it. The
    floor of two words and eight characters is `GUARD_ESCAPE_STATES_REASON`'s, a ruling, not measured.
- `fallback_told`: with no tree of the session's found, the guard judges the tree the shell stands in, and the note tells the reader whose
  content the refusal is about. The note is added to a refusal alone, because a dispatch that passes says nothing today and was to stay
  silent.
- `unbuilt_passes`: a hook compiles nothing and waits for no build. A few unasked dispatches in a new container were ruled acceptable.
  `red_refused` and the prerequisites pass there too; the reviewer's own reading, under `reviewer_rereads`, is what is left.
- `findings_answered`: a fix reasoned from a model and sent out unmeasured cost a full round. A notice board had been cleared of the
  grove by the clumps' bases, while the drawn crowns reached a median 16.3 ft further, and one stood over the board. Remembering to
  measure had failed, so the dispatch asks for the record. It asks only that one exists: whether the record read the thing the
  finding is about, and not a stand-in for it, is the reviewer's to judge. `answers` ties a record to its round, so an old one does
  not answer a new finding with the same id.
- `map_current`: a reviewer handed an old or partial drawing judges something nobody will ship. A snapshot was drawn current at its
  own commit, so asking the working tree about it would only let someone else's edit refuse it.
  A unit's slug that is not owed now is refused because it most often hides a stale map: a generated compound the generation cache does
  not serve has no legend, so the elements new to it owe nothing until it is redrawn. Why a prompt that names no unit answers for every
  owed one is unexplained: no source gives a reason.
- `figures_recorded`: a guessed number in a prompt is taken by the reviewer as a fact. It is the weakest of the three, since a prompt
  passes it by leaving the figure out, which is why `findings_answered` reads no prompt. A figure in backticks is only named, and is
  skipped. A quoted value may differ from its record by 0.051 or 0.5%, whichever is more, so that a rounded one passes: a GUESS.
- `prereq_escape`: for a map reviewed on purpose as it is. It stands apart from `PAIR_OK` because a gate not yet green says nothing of
  whether the findings were answered. The floor on its reason is `red_refused`'s.
- `gate_as_typed`: what a change owes is asked at the landing or the feature's hour, so the gate has nothing to ask. A dry run, or a
  command that only mentions `make done`, is no gate. A turn's end is still held for a dispatch a guard refused and nobody answered:
  `REVIEW_OWED_ON_OCCASION.dispatch_answered`.
  - A fault of the text: `make verify`'s first line and the engine guide's page on the loop (since gone) still said neither the gate nor the review runs
    alone.
- `verify_prepares`: with the snapshot taken as the gate starts, the dispatch can follow the green at once. The commit holds only
  the files the named tasks' lines claim, and those given in `FILES=`, so nobody else's edit is judged. One review tree is kept, and
  resetting it would move what its reviewers are reading. `REVIEW_TREE_OK="<why>"` resets it all the same: for units whose verdicts
  are no longer wanted. Its reason owes two words and eight characters, `GUARD_ESCAPE_STATES_REASON.reason_floor`'s, which covers a
  `make` variable too.
  - A fault of the code: `scripts/gates/review-tree.sh` asks two words of that reason and not the eight characters.
- `reviewer_rereads`: the gate can change between the dispatch and the verdict, and a dispatch let through by an escape was not on a
  green gate at all. The second reading comes right before the verdict because an earlier one leaves that gap open.
  - `PAIR_OK` and `GATE_RED_OK` pass the guard's refusal of the dispatch and nothing more: none of the five agent files makes an
    exception for either. A review sent beside a running gate goes on only if the gate reads `green` by the reviewer's first
    command. The guard offers `GATE_RED_OK` for a read with no verdict wanted, yet on a gate still red the reviewer stops before
    reading. What that escape is then good for is unexplained: no source says.
- `red_voids`: it holds where the reviewer forgets. It stops at `red`: by `reviewer_rereads` no PASS or NEEDS-WORK is to be written
  beside a running gate, but `make review-verdict` records one as given, and no source says why. The findings of the verdict before
  are carried into the voided one, so none is lost.
  - A `SCOPE=change` verdict is written into the record of the full verdict it answers and replaces nothing there, so on a red gate
    that full verdict stays, for the sheet as it was before the edit. Why the change-scoped one is kept as given, and not
    turned to NOT-REVIEWABLE as a full one is, is unexplained: no source gives a reason.
- `state_named`: the reading looks for a live run when there is no green stamp. A look that failed leaves the state unknown, and unknown
  is neither red nor running.

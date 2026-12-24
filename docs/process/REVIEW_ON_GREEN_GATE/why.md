A gate that goes red under a running review makes the review worthless: its verdict is about content that has to change. About 36
review runs ended NOT-REVIEWABLE before the gate was asked first. A review costs minutes, and reading the gate costs seconds.

- `green_first`: a red gate is found before the agent starts, never while it runs. The price is that the review's minutes come after the
  gate's and not beside them. The rule covers the five checks that read a drawn map or sheet, since those are what the gate judges;
  another agent whose prompt only mentions one of them is not held.
- `snapshot_judged`: a working tree is moved by every edit made in it. With several builders in one tree, one bundle's gate went red or
  reported a moved tree four times on other builders' half-done edits, and seven of its ten finished verdicts were voided. A
  snapshot's gate changes only with its own commit. It reads `green` only for the engine key the snapshot was taken at, and `red`
  where its run ended with no result or left no record. A unit with no snapshot has only the tree's stamp to be judged by.
  - A fault of the code: the review of a unit with no snapshot is recorded at an engine key the tree keeps until a `.py` file is newer,
    and the engine has none left, so that key can be an old one. The gate's color is asked afresh and is not touched by it.
- `one_sided_escape`: for a review that rightly goes alone, such as one started beside a gate that is still running when the wait is not
  worth it. The dispatch still counts as a review: its content is recorded and its round counted.
  - A fault of the code: the token passes with no reason, or merely mentioned, and the log keeps fixed words in place of one. The reason
    is owed all the same, as `GUARD_ESCAPE_STATES_REASON` has it for every guard.
- `red_refused`: two building reviews of 687 s and 558 s went out under `PAIR_OK` on a red gate, and both verdicts were thrown away. The
  refusal stops at `red`: a running gate may still go green, so there `PAIR_OK` holds. Without `PAIR_OK` a red gate is refused by
  `green_first`.
  - `GATE_RED_OK` is for a reading that goes into a research file, say, and not into a verdict; `red_voids` still applies to it. The
    floor of two words and eight characters is `GUARD_ESCAPE_STATES_REASON`'s, a ruling, not measured.
- `fallback_told`: a guard that cannot find the session's tree must not refuse everything, so it judges the tree the shell stands in. When
  that is main's, the verdict is about content the session never touched, and it would read as one about its own work. The note is
  added to a refusal alone, because a dispatch that passes says nothing today and was to stay silent.
- `unbuilt_passes`: a hook compiles nothing and waits for no build. A few unasked dispatches in a new container were ruled acceptable.
  `red_refused` and the prerequisites pass there too; the reviewer's own reading, under `reviewer_rereads`, is what is left.
- `findings_answered`: a fix reasoned from a model and sent out unmeasured cost a full round. A notice board had been cleared of the
  grove by the clumps' bases, while the drawn crowns reached a median 16.3 ft further, and one stood over the board. Remembering to
  measure had failed, so the dispatch asks for the record. It asks only that one exists: whether the record read the thing the
  finding is about, and not a stand-in for it, is the reviewer's to judge. `answers` ties a record to its round, so an old one does
  not answer a new finding with the same id.
- `map_current`: a reviewer handed an old or partial drawing judges something nobody will ship. A snapshot was drawn current at its
  own commit, so asking the working tree about it would only let someone else's edit refuse it.
- `figures_recorded`: a guessed number in a prompt is taken by the reviewer as a fact. It is the weakest of the three, since a prompt
  passes it by leaving the figure out, which is why `findings_answered` reads no prompt. A figure in backticks is only named, and is
  skipped. A quoted value may differ from its record by 0.051 or 0.5%, whichever is more, so that a rounded one passes: a GUESS.
- `prereq_escape`: for a map reviewed on purpose as it is. It stands apart from `PAIR_OK` because a gate not yet green says nothing of
  whether the findings were answered. The floor on its reason is `red_refused`'s.
- `gate_as_typed`: a gate is run many times before there is anything to land, and what a change owes is measured against main, which
  matters only at the landing or the feature's hour. A dry run, or a command that only mentions `make done`, is no gate. A turn's end
  is still held for a dispatch a guard refused and nobody answered: `REVIEW_OWED_ON_OCCASION.dispatch_answered`.
  - A fault of the text: `make verify`'s first line and `docs/guidance/engine/loop.md` still say neither the gate nor the review runs
    alone.
- `verify_prepares`: a review once sat 17 minutes on a change's critical path because it was dispatched from memory after the gate
  returned. With the snapshot taken as the gate starts, the dispatch can follow the green at once. The commit
  holds only the files the named tasks' lines claim, and those given in `FILES=`, so nobody else's edit is judged. One review tree is
  kept, so a second `make verify` is refused while the last one's gate runs or its units wait for verdicts; `REVIEW_TREE_OK="<why>"`,
  two words or more, resets it all the same: for units whose verdicts are no longer wanted.
- `reviewer_rereads`: the gate can change between the dispatch and the verdict, and a dispatch let through by an escape was not on a
  green gate at all. The second reading comes right before the verdict because an earlier one leaves that gap open.
- `red_voids`: it holds where the reviewer forgets. It stops at `red`: a verdict written beside a running gate is recorded as given, and
  no source says why. The findings of the verdict before are carried into the voided one, so none is lost.
- `state_named`: the reading looks for a live run when there is no green stamp. When that look itself failed it was read as red, without
  a word, and hid a broken probe for a day. Unknown is neither red nor running.

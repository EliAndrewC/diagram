A red batch is searched only where a change can be the cause, and the end is read on the change that laid the red

Validation (`develop` to `main`) and promotion (`staging` to `develop`) each split a red batch no record places on a change, and run its
parts until one change is left. These rules say what is split, where, and which change the end is read on.

- `unnamed_red_not_split`: a red of validation whose output names no unit (cargo could not load the workspace, a preflight refused) is not
  split. A snapshot batch files one repair of `develop` on the whole candidate and ends, nothing ejected, and no snapshot batch forms until
  that repair is on `develop`. A batch carried straight to `main` ends too: every change that ran is ejected, into one repair for each
  feature. A split under way ends so as well.
- `cut_at_chain_ends`: validation's search ends no part inside a repair's chain: the repair, the changes it repairs, their reverts, and each
  later commit, no merge, that rewrites a line the repair wrote. The whole batch is always a part.
- `chain_red_read_on_repair`: where the first red part of validation's search added a whole chain, one change of it is ejected: of those the
  red's units name, or of all where they name none, the earliest repair, else the last change.
- `red_suite_run_on_prefix`: where promotion's snapshot is red in a guard's suite, each part it runs through `make hooks-changed` runs that
  suite by name, its hook changed there or not. A change the record charges with the suite is not ejected for it where the suite is red just
  before the change.
- `red_stands_where_crates_unmoved`: a part of promotion's search is red without a run where it differs from a part already red, or from the
  snapshot, in nothing that one's failing crates rest on: their own files and those of the crates they are built from, the workspace's
  manifests, and what their tests declare they read or compile in. Only where failing Rust tests are all that run was red in.

Nothing is refused, so there is no escape.

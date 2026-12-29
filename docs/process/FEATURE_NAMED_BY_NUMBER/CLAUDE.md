A feature or a task is referred to by its number, never by its path, so that it can stand in the folder of its state

- `number_not_path`: in a text or in code a feature, a task or a file in a feature is written `F498`, `F498.T06`, `S123` or
  `F498/spec.md`. The push's `spec-paths` check refuses each new reference by path, a pattern that stands for any feature among them, and
  gives the words to write in its place. One fix-up of the batch mends it; no builder's own check asks it.
- `whole_id_read`: a pattern under `rust/` that reads a feature's task takes `F498.T14` as it does `498 T14`. The landing's `check
  tree-scans` (its `task-readers`) refuses one that knows the spaced form alone and gives the fragment to write; one fix-up mends it.
  The marks our own tools write are left, each line named with its reason in `task_readers.rs`. A reader that uses no pattern is not seen.
- `left_as_written`: historical records, review records, the GM's words and other quotations, a test's made-up files and the lookup's own
  code keep the paths they have. Records are `.tooling/logs/`, `docs/generated/`, a decision's `history.md`, any saved measurement, any
  `fixtures/` and `research/source-attempts.jsonl`; of a feature, its request, `plan-review`, `gm-review` and `arbiter` files. So does
  what stood before the check, and a line only moved or edited around its path.
- `one_lookup`: every tool finds a feature or a task by its number through one lookup, in the open folder or the closed one alone. A
  directory of `specs/` itself is no feature; an old path is taken by the number in it. A number found twice or nowhere is said, never a first match taken. Of two
  features with one number, each is written by its folder's name, `196-warm-and-cold-ratchets`, which the check passes. By hand:
  `scripts/gates/karo-gate.sh find F498/spec.md`.
- `folder_follows_state`: a feature or a task stands under `open/` or `closed/` by its state, and the change that closes
  or reopens it moves it: the hand-in, the filing, the tick and the eject each do, with no step for anyone.
- `wrong_folder_refused`: `open-features --check`, at the push, refuses a feature or a task in the wrong folder for its state, over the
  whole tree. Instead: `make open-features SETTLE=1`, the moves committed with the work; of one in both folders, keep the copy with the
  later work.

No escape: a path that must stay is one `left_as_written` names, a quotation in its quotation marks.

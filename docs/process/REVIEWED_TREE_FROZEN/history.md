## 2026-10-26: an engine edit waits for the running reviews (429 T01, 429 D167)

- **Weighed**: features 261 and 317 had edited engine code under running reviews, 317 by a docstring alone, and every review still
  running came back NOT-REVIEWABLE. The rule stood in a memory only; the GM asked that tooling hold such rules and approved this
  guard among four (429's request).
- **Taken**: a refusal before the edit, naming the reviews that hold it (`engine_edit_waits`), over every unfinished map review,
  stalled or not (`review_unfinished`, `stalled_stopped_first`).
- **Rejected**: passing over a review unmoved for the stall bound (429's spec review, round 1): a slow review looks the same, and
  `TaskStop` already gives the way through.
- **Rejected**: an age bound of two days on a review (429's plan review): the requirement has none.
- **Rejected**: the stall script's `pending` test for "unfinished" (429 research R2): it reads a review in the middle of a tool call
  as finished.
- **Reopens**: a review recorded NOT-REVIEWABLE because the engine moved in the tree it read.

## 2026-10-27: a docstring or comment edit let through (commit 8b45aa4214)

- **Weighed**: the engine key a review is recorded against left a Python file's docstrings and comments out, so such an edit could
  not void a verdict. The GM ruled that day that docstring edits may be made during a run; the commit alone records his words.
- **Taken**: an edit of docstrings and comments alone passed a running review, but for the interactive page's classes, whose
  docstrings are the pop-ups' text. Withdrawn on 2026-11-22, below.
- **Reopens**: nothing; it was withdrawn.

## 2026-11-05: a roll freezes its tree too (commit be92ce3312, in feature 444)

- **Weighed**: a crate edit landed while the Rust gate rolled. The extension rebuilds when its sources move, so the rolls still to
  come would have run another engine, and the gate was stopped and run again.
- **Taken**: a roll holds the tree that is its working directory (`roll_freezes_tree`), and no other tree.
- **Reopens**: a roll that ran on two engines because of an edit made under it.

## 2026-11-22: the docstring exception withdrawn (449 T247)

- **Weighed**: the exception rested on an engine key that read a Python file without its docstrings. The last such file outside the
  specs was deleted, with the code that read them so, and the exception had no subject left. A comment edit of a Rust file had always
  waited.
- **Taken**: every edit of an engine path waits, a comment's too (`engine_edit_waits`).
- **Reopens**: in the span of the last 50 landed tasks, more than 1 comment-only engine edit refused under a review reading its
  tree, each taken as a task of its own: over 2% of those tasks, a bound from above (a GUESS).

## 2026-11-23: a review holds only the tree it reads (451 T175)

- **Weighed**: since 451 T164 a review reads a worktree of its own at a commit, yet the guard still held every tree. A builder was
  refused every edit under `rust/` by another bundle's reviews.
- **Taken**: the tree is read from the review's dispatch prompt, and only an edit inside it is held (`own_tree_alone`). A prompt with
  no usable tree keeps the wider hold, and `roll_freezes_tree` is unchanged (its reason in `why.md`).
- **Reopens**: a review that names its tree and yet reads another.
- **Measurements**:
  - 20 refusals on 2026-11-23, 18 of them while every live review read its own tree (451 T175's plan section).

## 2026-12-01: a tree whose `.git` leads nowhere is no worktree (463 T017, commit 9a0f6c6737)

- **Weighed**: the guard took any tree with a `.git` for a worktree. The guards were moving to the one resolver of the repository's
  layout, which finds no common git directory from a `.git` file that names none.
- **Taken**: such a tree counts as no tree, so its review holds every tree (`own_tree_alone`). The tree must still have a `.git` of
  its own, so a stray directory inside a repository is no worktree. The commit alone records both reasons and this one changed
  answer; 463 T017's line says the guards answer as before.
- **Reopens**: a review's real worktree read as none.

## 2026-12-24: the roll rule kept where the code sees no roll (524 T49)

- **Weighed**: the guard finds a roll by the names of three Python programs that are gone, so `roll_freezes_tree` never fires. The
  card could state what the code does, or what was decided.
- **Taken**: the card states the decision and `why.md` names the fault. The code's repair is filed as 511 T87 and 526 T18, one fault
  that one repair settles.
- **Rejected**: dropping the rule, since no ruling withdrew it, and an edit made mid-roll changes the engine under the maps still to
  come.
- **Reopens**: 511 T87 finding that a roll can no longer be harmed by an edit.
- **Measurements**:
  - `measurements/results/2026-12-24T16-42-43Z/`: no refusal in the guard log's reach, and no map review dispatched in the transcripts kept.

## 2026-12-25: the guard finds the rolls that run today (526 T18, with 511 T87)

- **Weighed**: the three names the guard looked for were Python programs, deleted with that engine, so `roll_freezes_tree` held
  nothing. A roll is now a command of `l7r-gate` or the hamlet driver, and a run such as `make work-budget` asks the launcher once a
  count, which builds the engine anew where its sources moved: an edit between two counts is still the 2026-11-05 harm.
- **Taken**: a roll is known by the program that runs and its first words, over the same three kinds (`roll_freezes_tree`).
- **Rejected**: the old search for a name anywhere in a command line, since a command that only names a roll would hold the tree.
- **Reopens**: a roll of the three kinds that the guard did not see.

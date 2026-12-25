The harness moves a builder's long call to the background and stops it 10 minutes later. A check that had waited for a build slot was lost
with its call and paid the queue again, so the check no longer runs inside the call.

- **`run_followed_not_restarted`**: no longer time limit could be asked for, so the run had to stand apart from the call.
  - The lane's and the tiers' runs have no such limit and are left as they were. `lint-fix` writes, so an earlier run of it cannot stand for
    a second. The other targets were each added when a cut call was seen to lose one: `decide`, `plan-delta` and `process-refs` do little
    themselves, but build the tree's gate first. `make guard-messages` loses its build the same way and is not yet held; a task is filed.
  - A goal beside one of these may write, so `make` runs the two itself, held to the call.
  - Crates are sorted because each step runs every crate it is given, so the answer does not hang on their order.
  - `timeout 170` ends the call before the harness moves it, at 180 s, so the harness never stops one.
  - A check in a script file (`bash <file>`) is held as well: the guard reads the file.
- **`unread_edit_stops_no_run`**: a builder writes its plan section while its check runs, and that edit had started the check over.
  - The line falls at what a check builds from. A file that cannot be placed is code, and so is all of `rust/` where the check names no
    crate, so a doubt costs a run and never an old answer.
  - Some of a check does read these files, so a green alone could be old. Asked once more, `make`'s kept greens answer all but what reads
    the moved file. A red is kept by nothing, and its reader has an edit to make first, so it is not run again.
- **`ended_on_moved_code_alone`**: a run on code since changed answers nobody and holds a build slot.
  - Two checks were ended with their files unchanged, one about an hour in. A git call that fails on a busy machine prints nothing, which
    had read as changed code; that this is what ended the first is inferred, not proved. Two more were ended because git spelled object
    names a digit longer while the repository was repacked.
  - The code is read a second time, after 2 s, before a run is ended: a rewrite of the check's own may be under way. Why 2 s is
    unexplained, no source giving a reason. `WATCH`, 30 s, is a GUESS, never measured.
  - Where the check's own rewrite could not read the code, nothing ends the run and nothing takes its answer: the ask that follows it asks
    once more at its end.
  - A clippy pass vouches for its own crate's sources alone, from the time it has its build slot. An edit made while a pass waited had been
    taken for the pass's own, and the builder was given the old red for mended code.
  - Where the code has moved and another call still follows the run, that run is left, and the new ask is `make`'s own, held to its call.
- **`hand_in_followed`**: a hand-in can outlast its call as a check does; one was cut twice and ended at its third run.
  - It moves the tree itself, so a rule that stopped it on moved code would stop it half way.
  - A refusal is often answered outside the tree, so the same words must run again, and no output answers for a later ask but an end nobody
    read.
  - Two at once would apply the work twice over one tree. The other goal of one `make` may write, so the two cannot be followed as one.
  - It is known by its own words, not by a key: its apply can lay another version of the script in the tree, whose key is built otherwise.
    A cut one is never told how to stop it, since half way it leaves a tree to resume.
  - Its recipe puts itself under the script, so a hand-in run from a script file is held too. The checks' recipes do not: the lane and the
    tiers run them and must always run.
- **`resumed_builder_told`**: a task's third builder ran the second's green check whole again, 130 minutes, not knowing of it.
  - Only a check since the task took the tree is named: the tree keeps the last task's outputs too. An edit of a crate the check did not
    read counts as moved here, since nothing has checked it.
  - Work left open is read from the last builder's final message, then its report, then a handoff left behind: a builder had been told to
    hand in over work its predecessor had said was unfinished.
  - A red names its output, to be read first. A brief the session makes by hand has no such line, since the brief's block is near its size
    cap.

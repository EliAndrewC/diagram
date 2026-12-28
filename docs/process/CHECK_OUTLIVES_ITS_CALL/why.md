The harness moves a builder's long call to the background and stops it 10 minutes later. A check that had waited for a build slot was lost
with its call and paid the queue again, so the check no longer runs inside the call.

- **`run_followed_not_restarted`**: a run that goes on without its call keeps the slot it waited for, and the next ask reads its answer.
  - It holds a pool builder's calls alone, being built into the guard that already kept those calls' output. No source
    says why a session's own call, or another agent's outside the pool, is left out.
  - The lane's and the tiers' runs have no such limit and are left as they were. `lint-fix` writes, so an earlier run of it cannot stand for
    a second. The other targets were each added when a cut call was seen to lose one: `decide`, `plan-delta` and `process-refs` do little
    themselves, but build the tree's gate first. `make guard-messages SUITE=` waits for a
    compiler place with its suite's build. Its output is not kept: its answer hangs on the tree's store of messages, which the key does
    not hold.
  - A goal beside one of these may write, so `make` runs the two itself, held to the call.
  - Crates are sorted because each step runs every crate it is given, so the answer does not hang on their order.
  - `timeout 170` ends the call before the harness moves it, at 180 s, so the harness never stops one.
  - A check in a script file (`bash <file>`) is held as well: the guard reads the file, and the scripts it runs.
- **`unread_edit_stops_no_run`**: a builder writes its plan section and notes while its check runs, and such an edit cannot change what
  the check builds.
  - The line falls at what a check builds from. A file that cannot be placed is code, and so is all of `rust/` where the check names no
    crate, so a doubt costs a run and never an old answer.
  - A merge base moves when `develop` takes in a commit the tree stands on, with no file of the tree changed, so it stops no run. The checks
    read the tree's change from it, so a green is asked once more for it too.
  - Some of a check does read these files, so a green alone could be old. Asked once more, `make`'s kept greens answer all but what reads
    the moved file. A red is kept by nothing, and its reader has an edit to make first, so it is not run again.
- **`ended_on_moved_code_alone`**: a run on code since changed answers nobody and holds a build slot.
  - A git call that fails on a busy machine prints nothing, which would read as changed code. So would the longer
    object names git spells while the repository is repacked.
  - The code is read a second time, after 2 s, before a run is ended: a rewrite of the check's own may be under way. Why 2 s is
    unexplained, no source giving a reason. `WATCH`, 30 s, is a GUESS, never measured.
  - Where the check's own rewrite could not read the code, nothing ends the run and nothing takes its answer: the ask that follows it asks
    once more at its end.
  - A clippy pass vouches for its own crate's sources alone, from the time it has its build slot: an edit made while it waits is the
    builder's. An edit of those sources while the pass compiles is taken as the pass's, since the steps after it read the file as it then
    stands.
  - Where the code has moved and another call still follows the run, that run is left, and the new ask is `make`'s own, held to its call.
- **`hand_in_followed`**: a hand-in can outlast its call as a check does.
  - It moves the tree itself, so a rule that stopped it on moved code would stop it half way.
  - A refusal is often answered outside the tree, so the same words must run again, and no output answers for a later ask but an end nobody
    read.
  - Two at once would apply the work twice over one tree. The other goal of one `make` may write, so the two cannot be followed as one.
  - It is known by its own words, not by a key: its apply can lay another version of the script in the tree, whose key is built otherwise.
    A cut one is never told how to stop it, since half way it leaves a tree to resume.
  - Its recipe puts itself under the script, so a hand-in run from a script file is held too.
- **`long_make_foreground`**: a background call gives the builder its turn back at once, and in a headless run is stopped at 10 minutes. In
  the foreground the turn is held while it waits. The call is rewritten and not refused, since the right one differs in two fields and a
  refusal would cost a turn. `lint-fix` writes, so it runs inside its call and is still lost with it.
- **`resumed_builder_told`**: a resumed builder does not know which check the last one left green, and would run it whole again.
  - `builder-checks` and `crate-checks` answer for the whole first tier. `rust-test` is a part of it, and `decide`, `plan-delta` and
    `process-refs` test no code, so after a green of theirs the check the hand-in asks is still to run.
  - Only a check since the task took the tree is named: the tree keeps the last task's outputs too. An edit of a crate the check did not
    read counts as moved here, since nothing has checked it.
  - Work left open is read from the last builder's final message, then its report, then a handoff left behind: a green check says
    nothing of work not yet done.
  - A red names its output, to be read first. A brief the session makes by hand has no such line.

A dead runner lands and promotes nothing. Without a supervisor it came back only at the next hand-in or when the session noticed, while
finished work waited.

- `restarted_with_work_waiting`: each runner has a parent of its own because each stops by its own idle clock: were the two to watch each
  other, one could have stopped by design when the other died.
  - The 30 s (`LANE_DEAD_GRACE_S`) is there because `make lane-stop NOW=1` kills first and writes its `stop` line after: judged at once,
    a stop would read as a death. The setting `restart-s`, 300 s, a GUESS, is the longest a restart may take. The wait is the shorter of
    the two, so moving `restart-s` changes nothing until it is under 30 s.
  - The pool's builders count as promotion's work because every free tree waits on that runner while it is dead.
  - A restart that cannot be spawned is tried again after the same wait and counts toward the cap: just after a death for lack of
    memory, the spawn may fail as well.
- `designed_end_stands`: a hold is not asked of promotion's runner, because a lane hold does not stop it. The end of a hold starts
  validation's runner again where work waits.
- `refused_batch_is_no_work`: a runner started on such a batch stops on it at once, so it would go through its restarts to the cap and
  wake the session for nothing. The batch waits for the session to eject, end or start it by hand.
- `restarts_capped`: a runner that dies on every start would otherwise be restarted forever.
  - The count is read from the lane's log, so a new supervisor counts the old one's restarts. A runner started by hand or by a hand-in
    within the same hour therefore gets no restart of its own: its next death writes another `gave-up` line.
  - The two runners are counted apart. A restart by `unsupervised_promotion_restarted` is not counted.
- `unsupervised_promotion_restarted`: a supervisor can be killed with its runner. Validation's runner looks before each of its steps, so
  it does this only while it runs itself, and only where hand-ins go to `staging`.
  - An error waits longer than a kill so that one every step meets costs a start each 120 s and not one each look. A restart does not run
    the same red snapshot again: it waits for `staging` to move.
  - Memory is asked because the lack of it may be what killed the runner. The supervisor does not ask it; no source gives a reason for
    the difference.
  - Nothing does the same for validation's runner: with its supervisor gone it waits for the next hand-in or `make lane-start`, and the
    session's wait says that it is dead.
- `left_attempt_ended_from_its_log`: a kill leaves the gate running to its end, but the line that ends the attempt was the dead runner's
  to write. Without it the batch reads as waiting for its fix-up while that fix-up waits for the gate, so neither moves.
  - The log is enough: the fix-up answers the attempt whatever else the gate shows, so its reds are all the end needs.
  - With no end in the log it waits only while a gate still holds the lane's tree. After that the gate died too, and the attempt ends as
    one that showed no end.
  - A batch with no fix-up asked for is not stuck: it reads as still in its gate, which a restarted runner runs again anyway.

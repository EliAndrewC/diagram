A dead runner lands and promotes nothing. Without a supervisor it came back only at the next hand-in or when the session noticed, while
finished work waited.

- `restarted_with_work_waiting`: each runner has a parent of its own, which watches it whether or not the other runner has stopped
  by its own idle clock.
  - The 30 s (`LANE_DEAD_GRACE_S`) is there because `make lane-stop NOW=1` kills first and writes its `stop` line after: judged at once,
    a stop would read as a death. The setting `restart-s`, 300 s, a GUESS, is the longest a restart may take. The wait is the shorter of
    the two, so moving `restart-s` changes nothing until it is under 30 s.
  - The pool's builders count as promotion's work because promotion's runner is what starts them.
  - A restart that cannot be spawned is tried again after the same wait and counts toward the cap: just after a death for lack of
    memory, the spawn may fail as well.
- `designed_end_stands`: 486 D9 counts as ends by design a `stop` line written by `make lane-stop` or at the idle limit, and a lock
  that another runner holds; it gives no reason beyond the design. A hold is not asked of promotion's runner, because a lane hold
  does not stop it. The end of a hold starts validation's runner again where work waits.
- `refused_batch_is_no_work`: a runner started on such a batch stops on it at once, so it would go through its restarts to the cap and
  wake the session for nothing. The batch waits for the session to eject, end or start it by hand.
- `restarts_capped`: a runner that keeps dying needs something mended, so the session is woken for it, once.
  - The count is read from the lane's log, so a new supervisor counts the old one's restarts. A runner started by hand or by a hand-in
    within the same hour therefore gets no restart of its own: its next death writes another `gave-up` line.
  - The two runners are counted apart, and a restart by `unsupervised_promotion_restarted` is not counted: a supervisor counts only
    the restarts it or an earlier supervisor of the same runner wrote. No source gives a reason for either.
- `unsupervised_promotion_restarted`: a supervisor can be killed with its runner. Validation's runner looks before each of its steps, so
  it does this only while it runs itself, and only where hand-ins go to `staging`.
  - An error may recur at every step, so its wait bounds the starts to one each 120 s. A restart does not run the same red snapshot
    again: it waits for `staging` to move.
  - Memory is asked because the lack of it may be what killed the runner. The share is `REFUSE_FRAC`, and what is kept for each
    runner is 0.97 GB (`RESERVE_BYTES`, measured) less what it holds already, both in `rust/gate/crates/memory/src/memuse.rs`, which
    gives their basis. At a cap of 10 GiB with both runners idle the line stands at 5.19 GiB. With no memory reading the restart
    goes ahead. The supervisor asks no memory; no source gives a reason for the difference.
  - Nothing does the same for validation's runner. 486 D9 accepts a runner whose supervisor was killed as an exception to the
    restart, and no source gives a reason for covering promotion's alone. With its supervisor gone validation's runner waits for the
    next hand-in or `make lane-start`, and the session's wait says that it is dead.
- `left_attempt_ended_from_its_log`: a kill leaves the gate running to its end, but the line that ends the attempt was the dead runner's
  to write. Without it the batch reads as waiting for its fix-up while that fix-up waits for the gate, so neither moves.
  - The log is enough: the fix-up answers the attempt whatever else the gate shows, so its reds are all the end needs.
  - With no end in the log it waits only while a gate still holds the lane's tree. After that the gate died too, and the attempt ends as
    one that showed no end.
  - A batch with no fix-up asked for is not stuck: it reads as still in its gate, and a restarted runner runs it again as the
    batch's next attempt.

A lane runner that dies with work waiting is started again without the session, until it has died too often

The two runners are validation's, which lands batches on `main`, and promotion's, which moves `staging` to `develop`. Each runs under a
supervisor, a process of its own that does this.

- `restarted_with_work_waiting`: a runner that was killed or stopped on an error is judged 30 s (a GUESS) after its end and started
  again where work waits. Validation's work is an open batch, a hand-in not landed or `develop` ahead of `main`; promotion's is a change
  on `staging` not promoted, or the pool's builders where it starts them. With no work the supervisor ends, and the next hand-in starts
  the runner.
- `designed_end_stands`: a runner ended by `make lane-stop` or by being idle is not started again, nor one another runner has replaced,
  nor validation's under a lane hold.
- `refused_batch_is_no_work`: an open batch is not work waiting where the runner stopped it for 6 red attempts or for 90 minutes
  after the first began (both a GUESS, `ROUND_ARBITER_RULES_AT_TRIPWIRE.batch_bar_tripped`), or because its next attempt would
  repeat a refused one.
- `restarts_capped`: a runner started again 3 times (a GUESS) within an hour (a GUESS) is not started again at its next death. Its
  supervisor writes one `gave-up` line, which wakes the session once, and ends.
- `unsupervised_promotion_restarted`: where promotion's supervisor is gone too, validation's runner starts promotion's, 30 s (a
  GUESS) after a kill or 120 s (a GUESS) after an error, once memory in use is at or under 70% (a GUESS) of the containers' cap less
  what is kept for the two runners. After a `gave-up` it does not.
- `left_attempt_ended_from_its_log`: where validation's runner was killed while its gate ran on, and that gate had already asked for
  a fix-up, the next runner waits for the gate's end and ends the attempt from the attempt's own log: red, green or no end shown.

Nothing is refused, so there is no escape. After a `gave-up`: mend what the line names, then `make lane-start`. `make lane` shows each
supervisor and its last restart. The bounds are the settings `restart-max`, `restart-window-s` and `restart-s`.

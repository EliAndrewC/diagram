A spec review's later round reads the diff since the last

The guard `review-round-hooks` acts on every dispatch of `spec-fidelity` or its twin `spec-fidelity-verify`.

- `later_round_rewritten`: a spec review of a feature with a snapshot has its prompt rewritten. The round's number, the previous verdict
  and the diff of the feature directory since the last dispatch go before the session's prompt, which follows unchanged.
- `changes_read_alone`: the reviewer rules on each earlier item, reads the changed passages in full, greps the feature directory for the
  ids and terms they name and reads the hits alone. Given no diff, it asks for one.
- `mode_told_apart`: a plan review and an exception check pass with no snapshot and their prompt as written, to `spec-fidelity`: one
  sent to the twin is sent there instead, with a message. `MODE 2` or `MODE 3` anywhere means a
  spec review; else the prompt's own line opening `MODE` decides, then `MODE 4`, `PLAN REVIEW`, `MODE 1` or `EXCEPTION CHECK`.
- `routed_to_verify`: a rewritten round goes to `spec-fidelity-verify`, whichever of the two was dispatched.
- `verdict_recovered`: the previous verdict is verbatim from a reviewer's own transcript, else the last Review history entry, marked as
  the session's summary.
- `snapshot_base`: the first dispatch takes a snapshot silently, and each later one replaces it. For a spec with a recorded round and
  no snapshot, the dispatch passes as written and takes the snapshot, with a message, once, that such a round goes to the twin with the
  earlier items and only the changed passages.
- `unheld_named`: a changed file the snapshot does not hold, being of another kind or over the size, is named by its path after the
  diff, as new, changed or removed. Where the snapshot has no record of such files, each is named as not known to have changed.
- `spent_when_sent`: the round and the snapshot are written only when no guard refuses the dispatch.
- `pass_restarted`: after a FAITHFUL, a closing ruling of the round arbiter, or the session's close that such a ruling backs, the next
  dispatch is round 1 of a new pass. A first reading returned NOT-REVIEWABLE is read whole again.
- `full_read_escapes`: `REVIEW_ROUND_OK="<reason>"` in the prompt passes the dispatch as written, for a deliberate full reading. With no
  reason it is refused. It opens the rewrite alone: the round is counted, searched for old values and held at the round cap as any
  later round is.

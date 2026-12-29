A hold is placed for work by hand on the lane, and while it stands no hand-in is served. Whoever placed it has moved on to that work,
so the failure is a hold outliving it: hand-ins queue under it, and nothing on the lane looks wrong. The rules put the hold in front of
the one session that can lift it, at the moments it reads, and no more often than it changes.

- **`runner_held`: a hand-in starts the runner, so only a hold every runner reads keeps the lane quiet.** Each hand-in from the
  staged base starts a runner, and on 2026-11-28 a stop by hand was undone that way three times under one hand landing, a batch
  landing under the hand landing's gate and refusing its push. So the hold is read at each start, at each runner's coming up and
  at each tick between batches, and asks the stop itself: a stop request names one pid and the next runner drops it. The start is
  asked again after its build, which takes minutes, so a hold placed meanwhile gets no runner. The batch in flight finishes, as a
  plain stop leaves it; the correctness tier's runner is not the lane's and runs on. At the `staged` base it takes up a new build of
  `develop` under the hold too: that build is made in the tools' store, never in the lane's tree, so it disturbs no landing by hand, and
  a hold of days would else leave it promoting and starting builders on the tools of the day it began.
- **`wind_down_parks`: a wind-down wants quiet, which a finished batch does not give.** A batch finishing under a hold goes on
  dispatching builders and compiling the workspace, as it did under a filesystem cutover on 2026-12-17, about 10 minutes after the
  hold. A hold for a landing by hand waits only for the tree, so it still lets the batch finish; under the pool's pause the run is
  stopped, so any hold winds down.
- **`release_starts_runner`: the hand-ins queued under a hold started nothing.** Without a start at the release they lie unserved
  until the next hand-in, and the lane's wait reads the unserved hand-ins as a dead runner 30 seconds on.
- **`hand_landing_holds`: a landing by hand needs the lane quiet for its whole run, and a hold placed by hand can be forgotten
  either way.** Placed and lifted by the landing itself, neither the placing nor the lifting is a step to forget. A hold standing
  before it was placed on purpose by someone else, who lifts it. A landing ended by its stop exits without reaching its end, so the
  stop lifts the hold once that landing has ended, and only one a hand landing of its own tree placed.
- **`unparsed_is_hold`: the hold is the safer reading.** A damaged file read as free would start a runner under the landing it was
  placed for; read as a hold it costs at most a reminder, and `make lane-release` removes it either way.
- **`named_at_prompt`: the prompt is where the model reads it.** The line
  is keyed on the hold's time, holder and reason, not on its age or its count of hand-ins, which move without anything to decide. A
  compaction forgets what was said, so the line is said again to a context that lacks it. A subagent places and lifts no hold of the
  session's, and its prompt is not the session's.
- **`stale_bound`: 30 minutes is one gate run, and only waiting work is delayed.** A landing by hand runs the gate once, and the lane's own gate
  attempts ran 0.3 to 28.5 minutes on 2026-11-28, so a hold past 30 with work behind it is more likely forgotten than in use. The figure
  itself is a GUESS, a knob to move. A hold nothing waits under delays no one, so this bound leaves it alone. Under the pool's pause the
  run is stopped, and waiting hand-ins are no news.
- **`standing_bound`: two hours is well past a gate run, so a hold that old is more likely forgotten even with nothing waiting.** The figure is a
  GUESS, sized from the same attempts. It is read under a pause as well; why the pause silences the one bound and not the other is
  unexplained, the source stating it and giving no reason.
- **`reminded_once`: a hold is a stop someone chose, and the guard cannot tell one in use from one forgotten.** It asks once, by holding the Stop,
  because a block reaches the model. The hold's placing time is recorded in `karo-lane/deliberate-reminded.json` of
  the git common directory, so a hold released and placed again is asked of afresh. Where that record cannot be written the
  reminder is said all the same, so a fault there repeats it and never loses it. A hold file that does not parse is a hold with no readable
  time: it counts as past the bound, which costs one reminder, where the other reading would let it stand unasked.
  A subagent's Stop is not the coordinator's turn, so it reads no hold. After its one reminder a hold left standing is said
  again only to a compacted context, by `named_at_prompt`.

What none of them sees: a coordinator that takes no turn. Waking it is `COORDINATOR_KEPT_AWAKE.lane_wait_running`'s.

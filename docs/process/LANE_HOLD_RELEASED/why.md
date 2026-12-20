A hold is placed for work by hand on the lane, and while it stands no hand-in is served. Whoever placed it has moved on to that work,
so the failure is a hold outliving it: hand-ins queue under it, and nothing on the lane looks wrong. The rules put the hold in front of
the one session that can lift it, at the moments it reads, and no more often than it changes.

- **`named_at_prompt`: the prompt is where the model reads it.** A hook's plain output at a passing Stop is not read by the model. The line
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
  because a block is read where a printed line is not. The hold's placing time is recorded in `l7r-lane/deliberate-reminded.json` of
  the git common directory, so a hold released and placed again is asked of afresh. Where that record cannot be written the
  reminder is said all the same, so a fault there repeats it and never loses it. A hold file that does not parse is a hold with no readable
  time: it counts as past the bound, which costs one reminder, where the other reading would let it stand unasked.
  A subagent's Stop is not the coordinator's turn, so it reads no hold.

What none of them sees: a coordinator that takes no turn. Waking it is `COORDINATOR_KEPT_AWAKE.lane_wait_running`'s. After its one reminder a
hold left standing is said again only to a compacted context.

A change the claims gate would refuse, with no wait to cure it, is stopped before a gate is spent on it

- `stopped_before_gate`: `make land` asks the claims gate in its first pass, before its own gate runs. A refusal no waiting can
  end is a stop there, said with the pass's other refusals: nothing gated, ticked or pushed.
- `introduced_stops`: a finding the landing's delta introduced, where the claims gate refuses it, is such a refusal, whatever
  check is in flight.
- `owed_unchecked_stops`: so is a claim owed a check while no claims check is in flight.
- `unported_stops`: so is a claim whose `.py` unit was deleted with nothing in the port map accounting for it: a port, a
  retirement or a rebuild.
- `in_flight_waits`: an owed claim waits beside the gate while any claims check is in flight. In flight is a bundle marked within
  1,200 s and not yet recorded; after the gate the landing asks again every 15 s until the claims gate passes and the tree
  holds no uncommitted change, then goes on; at 1,200 s without both it stops.
- `wait_ends_at_once`: a refusal no waiting can end that is met in that wait ends it then.
- `stop_names_cure`: each such stop names the claims and the commands that cure them, and never reads as a wait run out.
- `owing_change_held_out`: before its gate, the lane's batch for main holds out each change that bears on an owed claim no check
  in flight is judging, and lands the rest. The change waits on `develop` for a batch after its claims round is recorded.
- `staged_hand_in_told`: with `hand-in-base` at `staged`, a hand-in asks no claims gate. One that owes a check is taken, its
  builder told in a notice, and the session told at once by an `owed` line in the lane's log.
- `hand_in_asks_too`: with `hand-in-base` at any other setting, a hand-in asks the landing's first pass. Of the claims it answers for
  (`RESEARCH_CLAIMS_CHECKED.hand_in_own_claims`), an owed one with a
  check in flight is left to the landing; any other claims refusal
  stops the hand-in.

No rule here has an escape of its own. Where one stops a command, do what the stop names, then run the same command again. A change
held out is named, with the commands of its claims round, by an `owed` line in the lane's log: the session runs that round and
records it, and a later batch takes the change with nothing handed in again.

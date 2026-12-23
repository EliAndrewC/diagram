The landing stops at once on a claims refusal no wait can cure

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
- `hand_in_asks_too`: `make builder-done` asks the same first pass. An owed claim with a check in flight is left to the landing;
  an introduced or unported finding stops the hand-in, and so does any refusal with no owed line beside it; another kind printed
  beside an owed claim in flight is left to the landing with it (the reason is not recorded).

No rule here has an escape of its own. Instead: do what the stop names, then run the same command again.

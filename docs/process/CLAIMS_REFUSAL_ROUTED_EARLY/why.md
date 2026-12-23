A landing's gate takes many minutes, and a claims refusal that only an edit, a ruling or a check nobody has started can answer
stands just as firm after it. The landing knows this from the claims gate's own lines, in seconds, so it is told before the gate
is paid for.

- **`stopped_before_gate`**: what is saved is a whole gate, about 19 minutes as observed when the rule was set, spent on a
  landing whose claim had no check dispatched. The rule covers every refusal no waiting can end, not only the three kinds the next rules name. The code falls
  short of that: a claim written in a wrong form, and any open finding refused with the claims switch at `clean`, are read as ones a
  wait may answer, so the gate and the wait are both spent on them. That is a fault of the code, filed for it.
- **`introduced_stops`**: the finding is the result of a check already made, so no other check changes it; it takes an edit, or the
  round arbiter's accept, which the next landing reads. Whether the claims gate refuses an introduced finding at all, or only
  prints it, is that gate's and its switch's (`docs/process/RESEARCH_CLAIMS_CHECKED/`); one it only prints stops nothing here. A
  finding the gate calls pre-existing is not the delta's and is never counted.
- **`owed_unchecked_stops`**: with no check running, nothing is coming. Its cure is `make claims-triage` or `make claims-bundle
  OWED=1`, the agent dispatched on the bundle, and its reply recorded by `make claims-triaged` or `make claims-checked`.
- **`unported_stops`**: a check judges a claim on a unit that exists, so none can answer for a deleted one. Its cure is the unit's
  port named in `docs/settings/claims-ports.json`, or its `Research:` line carried onto the port, then `make claims-rekey`.
- **`in_flight_waits`**: the check and the gate can run side by side, so an owed claim being checked costs the landing nothing until
  the gate ends. In flight is seen from a mark, not guessed from the claim being owed: `make claims-bundle` and `make claims-triage`
  write it, and recording the reply clears it. The mark lives in the git common directory, so a check started from any worktree
  counts. The 1,200 s wait (`CLAIMS_WAIT_S`) and the 15 s between asks (`CLAIMS_POLL_S`) are GUESSes, no source giving a reason for
  either. A mark's 1,200 s life (`MAX_AGE_S`) is the wait's own length, since past it the landing would have stopped waiting. The
  code falls short here too: any claims check in flight makes an owed claim wait, though that check may not judge the claim, which
  the decision's "may still answer" leaves out. It is the same filed fault.
- **`wait_ends_at_once`**: a check that comes back during the wait can turn an owed claim into a finding, and the last check in
  flight can end with a claim still owed. Neither is worth the rest of the 1,200 s. A finding the landing files itself, a carry or
  a known drift, is filed and the gate asked again; it ends nothing.
- **`stop_names_cure`**: a stop made at once but printed as "did not finish in 20 min" reads as a 20-minute wait, so "did not
  finish" is said only of a wait that ran out.
- **`hand_in_asks_too`**: the builder can answer for the claims its work left owed or wrongly written before the work reaches a
  landing. A check already in flight is left to the landing because the landing is what waits; a hand-in does not.

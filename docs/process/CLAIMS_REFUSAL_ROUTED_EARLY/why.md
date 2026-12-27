A landing's gate takes many minutes, and a claims refusal that only an edit, a ruling or a check nobody has started can answer
stands just as firm after it. The landing knows this from the claims gate's own lines, in seconds, so it is told before the gate
is paid for.

- **`stopped_before_gate`**: what is saved is a whole gate, about 19 minutes as observed when the rule was set, spent on a landing whose
  claim had no check dispatched. The rule covers every refusal no waiting can end, not only the three kinds the next rules name. The code
  falls short of that: a claim written in a wrong form, and any open finding the delta did not introduce, refused with the claims switch
  at `clean`, are read as ones a wait may answer, so the gate and the wait are both spent on them. The shortfall is known and left as it
  is: no landing has met it.
- **`introduced_stops`**: the finding is the result of a check already made, so no other check changes it; it takes an edit, or the round
  arbiter's accept, which the next landing reads. The claims gate refuses an introduced finding with its switch at `clean` and only prints
  it at `report` (`docs/process/RESEARCH_CLAIMS_CHECKED/`); one it only prints stops nothing here. A finding the gate calls pre-existing
  is not the delta's and is never counted.
- **`owed_unchecked_stops`**: with no check running, nothing is coming. Its cure is `make claims-triage` or `make claims-bundle
  OWED=1`, the agent dispatched on the bundle, and its reply recorded by `make claims-triaged` or `make claims-checked`.
- **`unported_stops`**: a check judges a claim on a unit that exists, so none can answer for a deleted one. Where the unit
  was ported, its cure is the port named under `ports` in `docs/settings/claims-ports.json`, or its `Research:` line carried onto
  the port, then `make claims-rekey`. A unit deleted with no port stops the landing too, until that map accounts for it. A unit
  deleted because the research overruled its rule is named under `retired`, with the key of the claims round's DRIFTED or
  MISLABELED finding against it. A file deleted after a phase task rebuilt its job from a derivation is named under `rebuilt`, and
  its old claims go only once nothing under the new code's paths is owed a check. `make claims-rekey` then drops the rows. A claim
  the map cannot account for is a new ask, `make arbiter-ask`, never a hand rewrite. The claims gate asks this of `.py` units
  alone, the units the ruling (Q10) names, so a claim on a deleted Rust unit is not stopped by this rule.
- **`in_flight_waits`**: the check and the gate can run side by side, so an owed claim being checked costs the landing nothing until
  the gate ends. The wait after the gate is for a clean tree too, whether or not a claim is owed: the claims round is recorded and
  committed in the landing's tree beside the gate, and the push refuses uncommitted work. In flight is seen from a mark: `make claims-bundle` and `make claims-triage` write it, and recording the reply clears it. The mark lives in the git common directory, so a check started from any worktree
  counts. The 1,200 s wait (`CLAIMS_WAIT_S`) and the 15 s between asks (`CLAIMS_POLL_S`) are GUESSes, no source giving a reason for
  either. A mark's 1,200 s life (`MAX_AGE_S`) is the wait's own length, since past it the landing would have stopped waiting. The
  check is not matched to the claim: any claims check in flight makes an owed claim wait, though that check may not judge the claim.
  The plan that set the rule decided it so, and it records no reason for not matching the two.
- **`wait_ends_at_once`**: a check that comes back during the wait can turn an owed claim into a finding, and the last check in
  flight can end with a claim still owed. Neither is worth the rest of the 1,200 s. A finding the landing files itself, a carry or
  a known drift, is filed and the gate asked again; it ends nothing.
- **`stop_names_cure`**: a stop made at once but printed as "did not finish in 20 min" reads as a 20-minute wait, so "did not
  finish" is said only of a wait that ran out.
- **`owing_change_held_out`**: the landing's refusal would come within an attempt, and an attempt lost is lost for every change in
  the batch, not only the one that owes. A claim bears on a change by its unit's file or by a question page its check reads and the
  change edited. A claim being judged holds nothing: the landing waits for that check, and holding the change out would hold the one
  the round is answering. Here, unlike in `in_flight_waits`, the check is matched to the claim, by the keys its bundle names: the
  landing would wait for an unrelated check to its end and find this claim still owed. A bundle whose keys cannot be read covers no claim, since holding a
  change costs one batch's wait at most and letting it through costs the attempt. Where the owed claims themselves cannot be read
  nothing is held, and the claims gate still refuses behind it.
- **`staged_hand_in_told`**: by the GM's ruling the claims gate belongs to the promotion to main, not to the builder. The round is
  the session's to run, so the builder is told and never refused. The session is told by the lane's log and not by the builder's report
  alone, where an owed claim could be put off until it stopped a whole batch. Where the line cannot be written, the notice asks the
  builder to name the claims in the report.
- **`hand_in_asks_too`**: the builder can answer for the claims its work left owed or wrongly written before the work reaches a
  landing. A check already in flight is left to the landing because the landing is what waits; a hand-in does not. The code falls
  short of the rule: a claim written in a wrong form, printed beside an owed claim with a check in flight, is left to the landing
  with it, unsaid. That is part of the same known shortfall.

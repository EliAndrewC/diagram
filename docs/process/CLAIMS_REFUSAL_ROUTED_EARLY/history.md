## 2026-10-21: the claims round runs beside the gate

- **Weighed**: a claims round run in series before `make land` could start, 1.5 min on 405 T13's landing, against one run while the
  gate runs (405 T50).
- **Taken**: `in_flight_waits`: the first pass sets the claims refusal aside, and the landing asks the claims gate again after its
  gate, every 15 s for up to 20 min (405's plan D23, which gives no reason for either figure).
- **Reopens**: 1 or more of the last 50 landed tasks stopped by the wait run out on a claim whose check came back later (a GUESS).

## 2026-10-26: the wait ends when nothing can arrive

- **Weighed**: what the wait may wait for (426 T01). The landing took an owed claim to mean a check was running, and 417 T50's
  landing waited its full 20 minutes twice with no claims check in flight (426 `research.md` R1).
- **Taken**: `introduced_stops`, `owed_unchecked_stops` and `wait_ends_at_once`, with `in_flight_waits` read from a mark the claims
  commands write and clear (426's plan D1). A mark counts for 1,200 s (`MAX_AGE_S`; its reason in `why.md`).
- **Rejected**: inferring that a check is in flight from a claim being owed. It is what waited twice for nothing.
- **Reopens**: 1 or more of the last 50 landed tasks stopped as unchecked while its check was in fact running (a GUESS).

## 2026-10-26: a known drift is recorded, not ruled on

- **Weighed**: whether a drift already filed on an open task still stops a landing (430 T06), as 426's plan D1 had it stop until
  the round arbiter accepted it.
- **Taken**: the landing records it for the GM's review and asks the gate again, so it ends no wait (`wait_ends_at_once`).
- **Rejected**: an arbiter round for each such drift (430's FR-006 and SC-005). It cost a round per landing that touched the drifted
  code (417 T45 and T50), on a departure whose claim already names the open task carrying its fix. The GM approved the trade in
  fidelity with 430's seven proposals, made to cut the landing's cost (`specs/430-faster-landings/request.md`, item 6).
- **Reopens**: 1 or more of the last 50 landed tasks that landed on a known drift the GM's review then refused (a GUESS).

## 2026-10-27: the stop comes before the gate

- **Weighed**: where the stop is made (440 T01, the first of five improvements the GM approved, `specs/440-iteration-tooling-five/request.md`).
  Since 426 T01 it was made only once the gate had run: feature 438's landing ran its whole gate, about 19 min, and then refused on a
  claim never dispatched. 427 T12's landing had printed the wait's words for a refusal made at once.
- **Taken**: `stopped_before_gate`: the first pass sorts the claims refusal, a stop where no wait can end it, else left to the wait.
- **Taken**: `stop_names_cure`: the two stops are worded apart (its reason in `why.md`).
- **Rejected**: keeping the stop after the gate, as 426's first user story placed it, for the 19 minutes above.
- **Reopens**: 1 or more of the last 50 landed tasks whose landing ran its gate and then stopped on a claims refusal that stood
  before it (a GUESS).

## 2026-10-28: an introduced finding stops only where the claims gate refuses it

- **Weighed**: the claims switch (445 T02), which at `report` makes introduced, carried and known findings warnings and at `clean`
  refuses every open finding.
- **Taken**: this decision's reading was left as it was (445's FR-002), so `introduced_stops` holds where the gate refuses the
  finding, at `clean`, and a warning stops nothing.
- **Reopens**: the switch thrown to `clean`, where an open finding the delta did not introduce is refused and waited on: a
  shortfall of the code, left unrepaired (502 T85, withdrawn).

## 2026-11-17: a claim on a deleted unit

- **Weighed**: a stop for a claim keyed to a unit a port deleted and nothing carried, against leaving it to the wait as an owed one
  (449 T166; the arbiter's ruling `ask:449-phase4-slices`, Q10, by which the landing of the cut that deletes the units lands no claim
  still keyed to one). The rule extends this to every landing.
- **Taken**: `unported_stops`, whatever check is in flight (its reason in `why.md`).
- **Reopens**: 1 or more of the last 50 landed tasks stopped on such a claim that a check in flight then answered (a GUESS).

## 2026-11-18: a retired unit's claim goes

- **Weighed**: what lets a claim go when its `.py` unit was deleted, not ported, because the research overruled its rule (449 T184;
  the arbiter's rulings `ask:449-T184-elongated-retired` and `ask:449-T184-elongated-retired-2`). The stop knew only a port, so it
  refused T184's removal of such a rule.
- **Taken**: `unported_stops` lets the claim go where the unit is gone and the port map names it under `retired`, with the research
  page that overrules it and the key of the claims round's finding against the rule. That finding has the claim's own label and reads
  DRIFTED or MISLABELED at the merge base.
- **Rejected**: a port to a unit that does not keep the rule, a hand rewrite, which Q10 forbids, and an ask for every retirement: the
  finding and the page are the evidence such an ask would read, and the gate can check both.
- **Rejected**: the verdict read off the retired unit's own row, as the first ruling had it. That row read IN-STEP for T184's unit,
  and the finding stood on another unit's claim of the same label.
- **Reopens**: a retirement whose finding reads any other verdict, which is a new ask.

## 2026-11-19: a rebuilt file's claims go

- **Weighed**: what lets the claims go when a phase task deleted a `.py` file after rebuilding its job from a derivation judged SOUND,
  blind to the old code (449 T152; the arbiter's ruling `ask:449-T152-rebuilt-claims`). 128 claims sat on the units T152 deleted. No new
  unit carries the old text, and no research overruled the rules, so neither a port nor a retirement fits.
- **Taken**: `unported_stops` lets them go where the port map names the file under `rebuilt`, tied to its task's `old-code:` and
  `derivation:` lines, the file is gone, and nothing under the new code's paths is owed a check. A unit with its own port or
  retirement is handled there.
- **Rejected**: a hand rewrite or a fake port, and matching each old claim to the new code, which would carry the old code's mistakes
  into the new. The new code's own `Research:` lines, each checked fresh, are the bar.
- **Reopens**: a claim on a deleted unit that no port, retirement or rebuild accounts for, which is a new ask.

## 2026-11-27: the hand-in asks it too

- **Weighed**: which of the first pass's refusals a builder can answer at the hand-in, and which are the lane's (461 T06; 461's plan
  D4).
- **Taken**: `hand_in_asks_too`: an owed claim with no check in flight is the hand-in's refusal, one with a check in flight is the
  landing's to wait on, and any other claims refusal is the builder's.
- **Taken**: of the owed claims, only those the hand-in answers for (461 T40, the same day), for the reason
  `RESEARCH_CLAIMS_CHECKED.hand_in_own_claims` has.
- **Rejected**: the whole first pass unchanged in the builder's tree. It refuses there for reasons no builder can cure (461's plan D4).
- **Reopens**: 1 or more of the last 50 landed tasks stopped at the landing on a claims refusal the hand-in let through (a GUESS).

## 2026-12-07: the decision gets its own directory

- **Weighed**: one row of the guard table that held three of feature 440's changes: this stop, the quick check judged net of the
  host's load, and the stale-terms search sparing a rewritten line (481 T12, moving the row verbatim into each decision's file).
- **Taken**: the two others are no rule of this decision. Each is stated as its own decision's:
  `docs/process/TARGET_TIME_RATCHETED/` for the load, `docs/process/STALE_TERMS_SEARCHED/` for the rewritten line.
- **Reopens**: either of those two decisions retired, or found not to state its rule.

## 2026-12-22: the rules named, and a refusal the code still waits on

- **Weighed**: whether the card states what the code does, or what was decided, where the two differ (502 T76). The code sorts three
  kinds of refusal as beyond waiting; the decision is about any. At the hand-in it also leaves to the landing a refusal of
  any other kind than those three, printed beside an owed claim with a check in flight.
- **Taken**: `stopped_before_gate` and `hand_in_asks_too` as decided, the code's faults filed as 502 T85.
- **Taken**: `in_flight_waits` as 426's plan D1 decided it: the landing waits "only while a live marker exists", whichever claim that
  check judges. The code does this.
- **Rejected**: narrowing `stopped_before_gate` to the code. No source chose the three-kind limit, and 426's plan D1 stops at once on
  "anything else only an edit or a ruling cures".
- **Rejected**: the old text's "may still answer" read as a check that judges the claim itself. The old text's own stop is "an owed
  claim with no check in flight".
- **Reopens**: more than 5 of the last 50 landed tasks stopped before the gate on an owed claim (a GUESS), which would ask for the
  check to be dispatched earlier.
- **Measurements**:
  - `measurements/results/2026-12-22T23-50-00Z/`: of 5,397 attempt logs of 2026-12-02 to 2026-12-22, 31 were stopped on an owed
    claim with no check in flight, all 31 before the landing's gate; 5 of them hold gate steps the lane ran after that refusal. The
    26 with a run row took 1.5 min at the median, 18.1 at most, the lane's own steps included. None was stopped after the gate on a
    refusal no wait can cure. One wait ran out, on an uncommitted file and no claim (`lane-348-1.log`).

## Where the code and the text disagreed at the close-out (502 T76, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `Land.wait_for_claims` in `claims_wait.rs` (502 T85): the wait ends early only when `claims_cure` returns text, and it returns "" for any refusal that is not `introduced:`, `unported:` or `owed (`. `claims_route` in `claims_wait.rs` (502 T85): `if cure.is_empty() { (true, ..) }` defers every refusal `claims_cure` does not know, even with no check in flight, as why.md itself admits.
- **Taken**: the text stands, decided before the conversion ("the landing stops at once on a claims refusal no wait can cure"; "sends a claims refusal that no waiting can end ... to its stops, so the gate is not paid for a landing that cannot finish"), and the code's shortfall is left as it is: 502 T85, filed for it, was withdrawn on 2026-12-23, no landing having met it.
- **Rejected**: the text brought to the code: it would accept what the faults do: the landing sits up to 20 min on a refusal only an edit cures, then says "did not finish"; the landing pays its whole gate and up to 20 min of waiting before it refuses on something it had read in its first pass.
- **Reopens**: a wrongly written claim first met in the after-gate wait is cleared by a commit made during that same wait, and the landing goes on to push (502 T85); a landing whose first pass met a malformed claim or a `clean`-switch finding has it answered while its gate runs, and lands on that same run (502 T85).

## 2026-11-29: a hand-in onto `staging` asks no claims gate

- **Weighed**: which of the first pass's checks a builder's hand-in onto `staging` keeps, and which wait for the promotion to main
  (462 T592; the GM's ruling of 2026-11-29 in `specs/462-efficiency-backlog/request.md`, on the hand-in's checks).
- **Taken**: the claims gate is asked at the promotion alone. `hand_in_asks_too` holds from then on only where `hand-in-base` is not
  `staged`; `staged` has been the recorded setting since 2026-11-29.
- **Rejected**: the claims gate kept at the builder's stage, each check skipped where the delta could not fail it, as 462 T592 was
  first filed. The ruling puts the claims gate outside the builder's stage whatever it costs there.
- **Reopens**: `hand-in-base` set to anything but `staged`.

## 2026-12-20: an owed claim is told at the hand-in and held out before the gate

- **Weighed**: where a claim that a hand-in leaves owed is met (497 T59). 496 T12's was named only in its builder's report, and the first
  attempt of batch lane-621 met it at the claims gate after 14.3 minutes, with 11 changes in it.
- **Taken**: `staged_hand_in_told`'s notice and `owed` line, and `owing_change_held_out` (their reasons in `why.md`). One reading of the
  owed claims took 1.65 s warm and 5.16 s cold, measured 2026-12-20 by 497 T59.
- **Rejected**: any check in flight sparing every owed claim, as `in_flight_waits` has it: the attempt is then spent on a claim that
  check does not judge.
- **Rejected**: an unreadable bundle taken to cover every claim: one such bundle would switch off every hold.
- **Reopens**: 1 or more of the last 50 landed tasks whose batch lost an attempt to a claim that stood owed when the batch formed (a
  GUESS).

## 2026-12-25: the two rules placed here

- **Weighed**: this ident, `RESEARCH_CLAIMS_CHECKED` and an ident of its own for the lane's hold and the staged hand-in (528 T61).
- **Taken**: this ident: both rules apply its own, that no gate is spent on a claims refusal it cannot cure, at two other moments. The
  summary is widened to cover the lane's batch.
- **Rejected**: `RESEARCH_CLAIMS_CHECKED`: it says what is owed and refused, and neither rule changes that. Its `hand_in_own_claims` now
  says at which setting a hand-in asks.
- **Rejected**: one rule for the hand-in at every setting: the code does two different things, and each has its own reason.
- **Reopens**: the hold or the notice changed for a reason that is not the cost of a gate.
- **Measurements**:
  - `measurements/results/2026-12-25T07-38-00Z/`: the lane's log holds 6 hand-ins told as owing, on 41 claims in all, from 2026-12-22
    to 2026-12-23, and no batch has held a change out for an owed claim. The 31 attempts stopped on an owed claim are the 31 of the
    run before, among 5,818 logs.

## 2026-12-27: no claim is left on a Python unit

- **Weighed**: a further attempt after 503 T103, not enough because a deletion alone could not mend the answer that `claims rekey` ended in:
  whether `unported_stops` still guards anything (503 T71). It read `.py` units alone. The last of those is deleted, no key of the
  claims index names one, and the claims gate reads none at the merge base.
- **Taken**: the rule goes, with the port map (`claims-ports.json`) and the code that carried a claim from a Python unit to its Rust one. The
  index's rows that still say `ported` each owe their full check as before (`owed_one`, `claims/index.rs`).
- **Rejected**: keeping the map for a port to come: its `ports`, `retired` and `rebuilt` took `.py` units alone, and no Python is left to port.
- **Reopens**: 1 or more claims lost because their unit was deleted or rewritten in another language (a GUESS).

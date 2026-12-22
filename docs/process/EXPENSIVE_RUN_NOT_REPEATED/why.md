A full gate takes minutes, and a session asks it questions a check of seconds answers: which lines no test reaches, whether one
more small fix held. One feature ran its full suite 20 times at 2.5 to 4 minutes each, about an hour, nearly all of it finding
again a list of uncovered lines it already had. The guard that asks for batched lookups never holds a long command, so nothing
stood in the way. Two habits waste a gate, and each has its rule: the same run with nothing changed (`streak_refused_once`), and a
gate after every small change (`green_gate_cadence`).

- **`full_gate_calls`**: the cheap checks are free because they are the loop the guard sends a session to. The gate is read from what
  the command runs, since a comment naming `make done` and `make done-precheck` had been taken for it. Three limits: the streak goes by
  the words `done FULL=1` outside quotes and heredocs, so `make -n done FULL=1` counts as a run and `make FULL=1 done` does
  not; the guard reads only a session's own command, so a gate started inside `make land` or the lane is never held. The
  streak and the once for each green gate are kept for each session, so another session starts its own. No source gives a reason
  for any of the three. The rule says what is held and refuses nothing itself.
- **`streak_refused_once`**: only the `FULL=1` form counts, the one that runs every crate afresh. The plain gate is left to
  `green_gate_cadence`. `MEASURE_BUDGET`, how many runs a streak is allowed, is 1 by the GM's ruling and can be set in the
  environment, so it can be moved on evidence. The refusal empties the count, so the same command again runs and is a first
  run: a guard that kept refusing could leave a session stuck. It names `make static` because a session measuring again is
  usually asking which lines a test reaches, which `make quick` cannot answer.
- **`first_run_reminded`**: a refusal costs a whole model turn; a notice on a call that runs costs none. So the lesson comes
  before the refusal. It gives the recorded median time of such a run, or no figure where the record has none, and comes once a
  streak because a repeated reminder is skimmed. It refuses nothing, so it needs no escape.
- **`streak_reset`**: these are the changes that make the last figures stale. A test edit is left out on purpose: writing one test
  and measuring again is the loop being stopped. The engine edit is known by a `.py` path, which was the engine when the rule was
  written; the engine is Rust now, so today only a commit, a refusal or an escape restarts the streak. The commit is looked for in
  the rest of the call's input too, so `git commit` in a call's description also restarts it; that reading was kept when the
  guard was ported because a narrower one would refuse more. A command holding `git commit` is judged no further, so a gate chained
  after one runs. No source gives a reason for that. The rule refuses nothing and has no escape.
- **`green_gate_cadence`**: a session that gates after each small wave commits each time, so the streak never reaches two. Edits and
  commits therefore do not lift this one. The 3 hours is a GUESS: its source gives a batch as four or five waves and no figure in
  hours. A gate past that age runs. The refusal comes once for each green gate in a session, and the same command again goes
  through. Where it stops: the last gate is read from the run records every tree of the repository writes to one place, so a green
  gate in another tree holds this one; and a record reading `already-verified`, a verdict reused without a run, is not green, so
  one written after a green gate lifts the hold. No source gives a reason for either.
- **`red_rerun_free`**: a gate after a red one checks the fix, which is the work asked for. A gate stopped at preflight writes no run
  record, so `make done` leaves the file `gate-preflight-red` in the tree's own git directory, and one newer than the last green gate
  counts as red. One older changes nothing. It concerns the cadence alone: a second `make done FULL=1` in a row after a
  red one is refused, and passes on the same command again or under `reasoned_escape`. No source gives a reason for that difference.
- **`reasoned_escape`**: some repeats are worth their time and only the session knows which: the one gate that closes a batch, a
  timing a record must hold, a before and after pair, a gate owed after a landing merged another session's edits. It also restarts
  the streak. What counts as a use of the word, and how long a reason must be, are `docs/process/GUARD_ESCAPE_STATES_REASON/`'s.

A run of minutes whose answer is already known is not made again: by a session at its gate, by a builder at a slow check, or by the lane
at a batch it has refused. A builder's kept output and a batch's unmoved content hold the answer whole.

A session's gate needs more, since it is asked questions a check of seconds answers: which lines no test reaches, whether one more
small fix held. A session re-runs the gate to find again a list of uncovered lines it already had. Two habits waste a gate, and each
has its rule: the same run with nothing changed (`streak_refused_once`), and a gate after every small change (`green_gate_cadence`).

- **`full_gate_calls`**: the cheap checks are free because they are the loop the guard sends a session to. `make static` is not of that
  loop, since it runs every crate's checks. The gate is read from what
  the command runs, so text that only names it is not held. The guard reads only a session's own command, so a gate started
  inside `make land` or the lane is never held; no source gives a reason for that. Each call
  of a command is read by its own words, so `FULL=1` counts wherever it stands in the call, and a dry run frees itself alone, not
  the gate beside it. The rule says what is held and refuses nothing itself.
- **`streak_refused_once`**: only the `FULL=1` form counts, the one that runs every crate afresh. The plain gate is left to
  `green_gate_cadence`. `MEASURE_BUDGET`, how many runs a streak is allowed, is 1 by the GM's ruling and can be set in the
  environment, so it can be moved on evidence. The refusal empties the count, so the same command again runs and is a first
  run: a guard that kept refusing could leave a session stuck. It names a coverage command because a session measuring again is
  usually asking which lines a test reaches, and `make crate-checks` answers that for the crates changed. The code falls short: its two
  messages name `make static`, as a check never blocked, a fault. The streak is kept for each session, so another session starts its
  own. No source gives a reason for that. A guard log that cannot be written does not take the guard down: the first run still goes
  through and the second is still refused, only their entries lost.
- **`first_run_reminded`**: the first run is the one place the session can be told to batch before the second is refused. It gives
  the recorded median time of such a run, or no figure where the record has none, and comes once a streak because a repeated
  reminder is skimmed. It refuses nothing, so it needs no escape.
- **`streak_reset`**: these are the changes that make the last figures stale. A test edit is left out on purpose: writing one test
  and measuring again is the loop being stopped. An engine edit is one of a `.rs` file
  or a `Cargo.toml` under `rust/`, by the Edit tools or from the shell, test code (`tests.rs`, a `tests/` directory) left out: the
  gate measures every crate there, so an edit of any makes the figures stale. A refusal or an escape restarts it too. The commit is looked for in
  the rest of the call's input too, so `git commit` in a call's description also restarts it. A command holding `git commit` is
  judged no further, so a gate chained after one runs. No source gives a reason for that. The rule refuses nothing and has no
  escape.
- **`green_gate_cadence`**: a session that gates after each small wave commits each time, so the streak never reaches two. Edits and
  commits therefore do not lift this one. The 3 hours is a GUESS: its source gives a batch as four or five waves and no figure in hours. A
  gate past that age runs. This rule is judged before `streak_refused_once`, and its refusal leaves the streak's count as it was, so one
  refusal does not spend both: a second `make done FULL=1` in a row, within the 3 hours of a green first one, is refused here, refused by
  `streak_refused_once` when given again, and runs the third time. The one refusal is kept for each session, so another session starts its
  own; no source gives a reason for that. The gate that counts is this tree's own, this tree being the one the command gates (`cd <tree>
  && make done`, `make -C <tree> done`). Every tree of the repository writes its run records to one place, so each names its tree. A
  record that names none, as the older ones do, counts for no tree, and a command that does not tell its tree (`make -C $X done`) is held
  for no gate. A record reading `already-verified` is a verdict reused without a run: it neither lifts the hold nor starts it again.
- **`red_rerun_free`**: a gate after a red one checks the fix, which is the work asked for. A gate stopped at preflight writes no run
  record, so `make done` leaves the file `gate-preflight-red` in the gated tree's own git directory, and one newer than the last green
  gate counts as red. One older changes nothing. The code falls short: a gate stopped by the bypass audit or the run-plausible check
  leaves neither, so its re-run can be refused once on an older green gate, a fault. The rule concerns the cadence alone: a second `make done
  FULL=1` in a row after a red one is refused, and passes on the same command again or under `reasoned_escape`. No source gives a reason
  for that difference.
- **`reasoned_escape`**: some repeats are worth their time and only the session knows which. It also restarts the streak. What
  counts as a use of the word, and how long a reason must be, are `docs/process/GUARD_ESCAPE_STATES_REASON/`'s.
- **`every_run_recorded`**: a refusal acts on one session at one moment, and cannot say whether full gates are being kept for finished
  work. The record can. No source gives a reason for recording `make quick` beside it, or for leaving the other checks out. A gate stopped
  at preflight writes none, and what it leaves instead is under `red_rerun_free`.
- **`last_output_answers`**: a builder that piped a check through a filter wants another line of it, and a whole run costs minutes.
  - It covers the checks a builder runs in its own tree, and the two plan asks and `process-refs`, which first build the tree's tool. The
    gates of the lane and the tiers and the main session's checks always run; the source asks for that and gives no reason.
  - The answer holds only for what the run read: the same words (the order of the crates aside), environment settings, code and
    documents. A check that formats the code is kept for the code it left. A run that was killed, or whose tree something else moved, is
    not kept, since what its output describes is unknown.
  - The builder is told that nothing ran and where the output is, because its own filter may hide that.
  - A flaky test is the escape's case, a repeat on the same code that can end otherwise. `FRESH=1`, and one of these beside another `make`
    target, always run too: the first asks for a new run by name, and the second may write.
  - Past `KEEP`, 20, the oldest output goes. No source gives a reason for the figure. A hand-in's output is kept for no later ask, since it
    moves the tree. A check still going is `CHECK_OUTLIVES_ITS_CALL`'s.
- **`red_output_given_whole`**: a kept output spares the run and not the asking, which is a call and a turn of the builder for what the
  stand-in already held. The GM asked for the whole output with a word on what was done. The guard compares the output with what the call
  gave the builder, line by line, so one that it has whole is not given twice.
  - A green is not handed over: a builder that filtered it has its answer.
  - A call cut, or moved to the background, before its check ended has met no red yet. The next ask, which follows the run or is given its
    kept output, is handed it.
  - `MOST` stands under the 10,000 characters past which the harness shows only a preview of a hook's text. The longest red kept in the trees
    that day was 8,934 bytes. Past it both ends are given, since a `tail` hides the top and a `head` the bottom.
- **`refused_batch_not_rerun`**: a runner started again takes up its open batch, so without this each restart runs the same red gate to
  the same refusal. The content is the whole tree under test: the changes, main, the tools built from it and any fix-up. With all of that
  unmoved it would end the same.
  - Only a refusal that stops the batch counts. A red whose search for its change is still going on runs on.
  - Some refusals come after green gates and ask the session for something the tree does not show. There a runner started by hand is
    the sign that it was answered, and a restart by the supervisor is not.
  - Content that cannot be read holds nothing. That the supervisor starts no runner for such a batch is `DEAD_RUNNER_RESTARTS_ITSELF`'s.

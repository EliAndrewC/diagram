# GUARD_FIRINGS_LOGGED: every acting branch of a guard records what it did, naming its rule

## The decision

Every branch of a guard that acts - a block, a rewrite, a reminder, an escape - writes an entry to the guard log naming the guard and the RULE that acted, so what a guard costs is a total that `make audit` prints, never an impression. The unit a later tuning acts on is the rule. The GM asked it on 2026-08-30, when answering how often a guard fired took a replay of the session transcripts. The record of his words: `specs/162-guard-block-economics/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| what a guard actually COSTS is a total, not an impression (GM 2026-08-30: *"I notice I've been seeing a lot of this in the output of my claude code sessions over time"*): EVERY acting branch of every guard - block, rewrite, reminder, escape - records to `~/.claude/guard-log/`, one file per entry, and the entry names the RULE (`no-poll` distinguishes busy-wait from disguised-sleep, `clone-sync` its five refusals, `make-only` its five verdicts), because the unit a future improvement acts on is a rule, not a script. `make audit` prints the census with the escape rate. `idle-tests` is deliberately out of class (it refuses a session nothing - it is a runner, and keeps the run records store's `idle-log/`) | [`scripts/hooks/lib/guardlog.sh`](../../../scripts/hooks/lib/guardlog.sh) + [`l7r-gate measure gatecost`](../../../scripts/gates/l7r-gate.sh); every guard's own suite, plus `tests/tooling/test_guard_firing_log.py`, which drives each guard with a REAL payload and asserts the `(event, rule)` on the entry that lands (a grep proves a call site exists, not that it fires), and `tests/tooling/test_guard_message_durations.py`, which fails the gate if any guard message states how long a command takes |

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `TOLD_ENOUGH` (gate `measure/src/measure/audit/fixtures.rs`) | 20 rows | GUESS (451 T480) | the told rows a rate is given over |

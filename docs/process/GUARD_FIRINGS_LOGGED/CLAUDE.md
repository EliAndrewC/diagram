Every acting branch of a guard records what it did, naming its rule, so what a guard costs is a total

- `act_logged`: every branch of every guard that blocks, rewrites, reminds or lets a call through on an escape writes an entry
  to the guard log, `~/.claude/guard-log/`. A pass is logged too where the guard's own code names it with a rule. A
  test drives each guard with a real payload and asserts the event and rule of the entry that lands.
- `rule_named`: the entry names the guard and the rule that acted, not the guard alone. An entry given no rule fails the test that
  writes it; outside a test it is kept, its rule `no-rule`.
- `one_file_each`: an entry is a file of its own, by `LOG_ENTRY_IN_ITS_OWN_FILE.one_file_an_entry`.
- `log_on_host`: the log is one for the whole host, outside every tree and not versioned.
- `audit_fields`: an entry holds the time, the session's id and name, the directory, the tool, the whole command or path, and what
  the guard decided on where the guard gives it.
- `failure_swallowed`: an entry that cannot be written never changes the guard's answer.
- `census_rates`: `make audit` prints each guard's entries by event and by its four commonest rules, with its escape rate;
  `make guard-log` lists them.
- `fixtures_left_out`: the census leaves out the rows tests wrote, and says how many.
- `told_rate`: where some rows cannot be told from a test's, the rate is `unknown`, with a rate over the rows that can be told once
  there are 20 (`TOLD_ENOUGH`, a GUESS).
- `suites_log_apart`: a guard's tests write to a log of their own, never the live one.
- `runner_exempt`: `idle-tests` writes no entry; it keeps its own record.
- `no_typed_duration`: no guard message, Makefile prompt or message of the project's own tools states how long a command takes from
  memory: it asks the run log, or says nothing. `make guard-messages` and `make static` refuse a figure said as a run's cost.

**Escapes**: none; a message refused for a typed run time is reworded.

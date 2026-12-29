The session transcripts do not give how often a guard fires, or how often its escape is taken, without a replay of them all. The
escape rate is what the guards are tuned on: a refusal escaped more often than obeyed costs a round trip and prevents nothing.

- `act_logged`: an escape is a branch like the others, and the one that matters most, since without it there is no rate. It
  covers every guard, found by what a branch does. A pass is logged too, as `permitted` or `passed`, where the guard's own code
  names it with a rule, and counts in no escape rate: a builder writing its handoff past the context cap, or the coordinator's
  repair of a merge conflict. Each guard's code says which passes those are, and no one line holds for all: the coordinator
  guard logs neither a small edit of a doc that it lets through nor a command that none of its rules holds. No source gives a
  reason for where the line falls. A new acting branch calls `karo_os::log::fire`, or `guard_log` from a shell. Where no guard
  binary was ever built, the shell writes the one entry `failed-open` without one: it is the only record that the guards did not
  run. The test drives the guard because a search of its code shows that a call to the log is there, not that it is reached.
  Every guard has a row in that one suite, `tests/hooks/test-guard-log.sh`, because the guards' own suites assert their entries or
  not as each was written: the `checks` guard logged its escapes and not its refusals for a month, and none of them said so.
  A guard with no row there is refused. The rows cover each guard and not each branch: another branch is its guard's own suite's to
  test, and where that suite does not, a branch that logs nothing passes unseen.
- `rule_named`: several guards enforce more than one thing, and a guard's count cannot say which rule carries the cost; a rule is
  what a later change acts on. An entry with none is kept outside a test, because a lost one would hide that the guard acted, and is
  not given its event's name, which reads as a rule. A rule that is given but bears its event's name, as `failed-open` does, passes.
- `one_file_each`: this log is outside git and meets no merge; what it shares with the pointed-to rule's logs is several sessions
  writing at once. Two entries in one microsecond are both kept, the later at the next free microsecond.
- `log_on_host`: a guard fires for commands that name no tree, and one place holds them all. The host packs each day before today into
  `archive/` and deletes what is older than 30 days, so a question about an older time has no answer here; no source gives a reason
  for the 30.
- `audit_fields`: whether a refused command could have been rewritten safely is seen only from the whole command and where it ran. The
  session's name is found when the guard fires, because the transcripts a later search would read are deleted after 30 days. `detail`
  alone is cut, at 200 characters, for the readers that came before; no source gives a reason for the 200. An entry written outside a
  hook has an empty directory. Written from a shell, it takes the session that the environment names, and `unknown` where that names
  none; written by one of the project's Rust commands, it says `unknown` always.
- `failure_swallowed`: the entry is a record of the guard's work and no part of it, so a full or unwritable log loses the entry and
  the guard answers as it would have.
- `census_rates`: the rate is the escapes over the escapes and blocks together, so a guard that does neither has none. The census and
  the listing read today's entries and the archives together, so a rate covers at most the 30 days the host keeps. The rules are
  printed only for a guard whose rules say more than its events, and only its four commonest: the census does not say that any were
  left out, and no source gives a reason for the four. `make guard-log GUARD=<name> SINCE=<day> EVENT=<event> FULL=1` shows the
  entries themselves, for a look at single cases. `EVENT` takes `blocked`, `rewrote`, `escaped`, `reminded` or `passed` and refuses
  any other, so an entry of another event, as `permitted` or `failed-open`, is listed only without `EVENT`.
- `fixtures_left_out`: tests of three crates once wrote to the live log, and with their rows the plan gate's rate read 48% where
  it was 69%. No field marks such a row, so it is told by its content, or by the time of a test run. Four guards' rows are
  filtered: a `checks` row of the rule `check-closed` whose detail is exactly "nothing to close here"; a `plan-gate` or a
  `task-add` row whose detail names a feature with no `specs/` directory in the reading tree (none is left out where the tree
  has no `specs/` at all, so that a run outside the repository does not drop every plan-gate row that names a feature); and a
  `sync-with-main` row of the rule `closing-owes` written during a test run of the cohort crate, before 2026-11-27T06:41 UTC,
  since when those tests write none. Every other row is counted, because the reading of the log on 2026-11-27 found no other
  class of test row; the builder-stop tests' rows, found since, are counted too. A real row can match, as one naming a feature
  the reading tree does not have yet, which is why the line names each feature left out with its count. The rows are left in
  the log.
- `told_rate`: it is for one guard, `sync-with-main`, whose old test rows are a real refusal's byte for byte. Old means a
  `closing-owes` row from before the event logs' first `Phase` line, 2026-11-20T11:57:18Z: no record of a test run exists to set it
  against. A later row can be told, and the rate is given over those. Below 20 rows one row moves the rate by five points or more, so
  until then the line says how many are missing.
- `refusals_budgeted`: the GM: "no hook should be erroring this much", and a failed hook "should be the safety net that fires only
  occasionally", even where it is right to block (RN-091). In the seven days to 2026-12-26, 19 guards of 49 were over the budget, with
  15,048 of the 15,492 refusals. The 10 is question 5's of `hooks.md`, a GUESS there too. The count alone switches nothing off, since a
  guard that refuses often may be all that keeps work from being lost; what it shows is that something sends sessions into it. One guard at
  a time, since 19 tasks at once would crowd out other work. Its limit: the count grows with the number of builders at work.
- `suites_log_apart`: a census its own tests write to answers nothing, and that had happened. A suite sets `GUARD_LOG_DIR` to a
  directory of its own; a Rust test's process is given one by `karo_os::log::dir`, whether or not the test asks, and
  wherever its program is run from.
- `runner_exempt`: the log measures what a guard costs a session, and `idle-tests` runs tests while a session is idle: it refuses,
  rewrites and corrects no command. It stops there: `agent-stall`, which also runs on its own, is logged, because its report is a
  reminder to the session.
- `no_typed_duration`: a figure typed into a message goes out of date and nothing says so; one message gave about 70 s for a
  gate whose median was then 111 s. `karo-gate measure gatecost <target>` gives the median of the last 25 green runs (no source
  gives a reason for the 25), and nothing where the log cannot answer; a message with no figure to ask for leaves it out. It
  covers the Makefile's prompts too, which are read the same way. It stops at text a session is shown: a comment that records
  what a run once cost is outside, because such records are what the project asks sessions to write down. The
  messages of `karo-gate`'s commands are covered, because a session reads them as it reads a guard's; whether a figure in a doc is, no
  source says. Many correct messages hold a duration (a run's logged seconds, a limit), and the text does not show which was typed,
  so the check takes a figure only where it is said as a run's cost: after a verb such as "takes", beside "cold", "warm" or
  "measured", or directly after a `make` target. A figure said another way, or in words, passes it.

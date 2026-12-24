How often a guard fired, and how often its escape was taken, once took a replay of 715 MB of session transcripts to answer. The
escape rate is what the guards are tuned on: a refusal escaped more often than obeyed costs a round trip and prevents nothing.

- `act_logged`: an escape is a branch like the others, and the one that matters most, since without it there is no rate. It covers
  every guard, found by what a branch does and not from a list, because a list of the guards still to be covered was out of date
  within the session that wrote it. A call that a guard's own rule lets through is logged too, as `permitted` or `passed`, and
  counts in no escape rate. A new acting branch calls `l7r_base::log::fire`, or `guard_log` from a shell. Where no guard binary was
  ever built, the shell writes the one entry `failed-open` without one: it is the only record that the guards did not run. A fault
  of the code: the `checks` guard logs its escapes and not its refusals, so its rate reads 100%.
- `rule_named`: several guards enforce more than one thing, and a guard's count cannot say which rule carries the cost; a rule is
  what a later change acts on. A branch that gives no rule is recorded under its event's name.
- `one_file_each`: several sessions write at once, and a shared file conflicts on every write. Two entries in one microsecond are
  both kept, the later at the next free microsecond.
- `log_on_host`: a hook fires for commands that name no tree, so it cannot tell which tree an entry belongs to, and no session
  writes main's tree. It is not versioned because some 2,400 files a week, counted when that was settled, are no history to keep in
  git. The host packs each day before today into `archive/` and deletes what is older than 30 days, so a question about an older
  time has no answer here; no source gives a reason for the 30. The census and the listing read the archives beside today's entries.
- `audit_fields`: whether a refused command could have been rewritten safely is seen only from the whole command and where it ran.
  The session's name is found when the guard fires, because the transcripts a later search would read are deleted after 30 days.
  `detail` alone is cut, at 200 characters, for the readers that came before; no source gives a reason for the 200. A tool that logs
  outside a hook has no session or directory to give, and its entry says `unknown`.
- `failure_swallowed`: the entry is a record of the guard's work and no part of it, so a full or unwritable log loses the entry and
  the guard answers as it would have.
- `census_rates`: the rate is the escapes over the escapes and blocks together, so a guard that does neither has none. The rules
  are printed only for a guard whose rules say more than its events. `make guard-log GUARD=<name> SINCE=<day> EVENT=<event>
  FULL=1` shows the entries themselves, for a look at single cases.
- `fixtures_left_out`: tests of three crates once wrote to the live log, and with their rows the plan gate's rate read 48% where it
  was 69%. No field marks such a row, so it is told by its content, or by the time of a test run; a real row can match, as one naming a
  feature the reading tree does not have yet, which is why the line names each feature left out with its count. The rows are left in
  the log: a rule in the reader is undone by reverting it, a moved row is not.
- `told_rate`: it is for one guard, `sync-with-main`, whose old test rows are a real refusal's byte for byte; a rate over a mixture
  nobody can split would read as a measurement. Below 20 rows one row moves the rate by five points or more, so until then the line
  says how many are missing.
- `suites_log_apart`: a census its own tests write to answers nothing, and that had happened. A suite sets `GUARD_LOG_DIR` to a
  directory of its own; a Rust test's log is set by `l7r_base::log::quiet`. A fault of the code: some tests of the builder-stop
  guard still write to the live log.
- `runner_exempt`: the log measures what a guard costs a session, and `idle-tests` runs tests while a session is idle: it refuses,
  rewrites and corrects no command. It stops there: `agent-stall`, which also runs on its own, is logged, because its report is a
  reminder to the session.
- `no_typed_duration`: a figure typed into a message goes out of date and nothing says so; one message gave about 70 s for a gate
  whose median was then 111 s. `l7r-gate measure gatecost <target>` gives the median of the last 25 green runs (no source gives a
  reason for the 25), and nothing where the log cannot answer; a message with no figure to ask for leaves it out. It covers the
  Makefile's prompts too, which are read the same way. A fault of the code: no check refuses such a message now.

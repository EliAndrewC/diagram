A wait the harness tracks is not polled: a sleeping loop is refused, a file wait backgrounded

- `every_session`: every rule but `slow_waits` holds in subagents too; a shape in a heredoc or quoted is not judged, but a
  string a shell runs from `-c` is.

**Refused**, naming `run_in_background`:

- `untracked_runs`: a make or cargo run under `nohup` or `setsid`, disowned, or behind a lone `&` no `wait` covers;
  judged first, past every escape and backgrounding;
- `periodic_reports`: a backgrounded periodic report, answered with its `CronCreate` call;
- `busy_waits`: a loop whose body runs `sleep`, but a `file_waits` loop;
- `leaking_waits`: a `tail -f /dev/null` with no `--pid` and no `timeout`, in a process substitution, a pipe or a background
  job; judged with `untracked_runs`;
- `disguised_sleeps`: `sleep` behind `command`, `env`, `busybox`, `\` or a path, in a loop or not; `read -t 5 <> <(:)`, a
  pause, is a `sleep` to every rule;
- `review_waited_by_reply`: a pool builder's Bash call that only sleeps (`sleep <n>`, `tail -f /dev/null`, `tail --pid=$$`), in a
  loop or not, while the plan review it launched is unanswered; answered with `make wait-reply FORM=plan-review`;
- `slow_waits`: the main session's permitted wait whose longest `sleep` is over `POLL_CHECK_S` (60 s, a GUESS).

**Corrected:**

- `file_waits`: a loop whose every condition part reads a file (`grep` on a path, a file test, a `<` from a path) and holds
  no substitution, pipeline or output redirect is a permitted wait; a foreground one is backgrounded, but under
  `POLL_OK`;
- `waiter_backgrounded`: a foreground `make wait-for` or `make owe WHEN=<condition>` is backgrounded, with no escape;
- `patterns_bracketed`: a literal `pgrep -f` or `pkill -f` pattern is bracketed, after the refusals;
- `make_waits_scoped`: a process wait on a make run becomes `l7r-gate.sh own-make <target>`, with no escape; another
  tree's run gets no wait.

**Escapes**: `DETACH_OK` for `untracked_runs` and `leaking_waits`, `CRON_OK` for `periodic_reports`, `SLOW_POLL_OK` for `slow_waits`,
`REVIEW_SLEEP_OK` for `review_waited_by_reply`, `POLL_OK` for `busy_waits`, `disguised_sleeps` and `file_waits`' backgrounding. A reason under two words or eight characters, or none,
is refused: `POLL_OK`'s, and a backgrounded call's `CRON_OK`, even where the call needs none; the others' where their rule
fires.

- `escape_still_corrects`: a `POLL_OK` wait is still bracketed, scoped and held to `slow_waits`.
- `producer_elsewhere`: proof of life, the ceiling and the self-match refusal are `WAIT_BOUNDED_BY_PRODUCER`'s.

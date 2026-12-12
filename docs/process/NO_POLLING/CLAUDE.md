A wait the harness tracks is not polled: a sleeping loop is refused, a file wait backgrounded

- `every_session`: every rule but `slow_waits` holds every session, main or subagent; a shape only quoted or in a heredoc is
  not judged.

**Refused** by `rust/guard/src/guards/no_poll_hooks.rs`, naming the Bash call's `run_in_background`:

- `untracked_runs`: a make or cargo run under `nohup` or `setsid`, disowned, or behind a lone `&` no `wait` covers;
  judged first, so no other escape and no `run_in_background` passes it;
- `periodic_reports`: a backgrounded periodic report, answered with its exact `CronCreate` call;
- `busy_waits`: a loop whose body runs `sleep`, but a `file_waits` loop;
- `disguised_sleeps`: `sleep` behind `command`, `env`, `busybox`, `\` or a path, in a loop or not;
- `slow_waits`: the main session's permitted wait whose longest `sleep` is over `POLL_CHECK_S`, named at the knob.

**Corrected:**

- `file_waits`: a loop whose every condition part reads a file (`grep` on a path, a file test, a `<` from a path) and holds
  no substitution, pipeline or output redirect is the one permitted wait; a foreground one is backgrounded, but under
  `POLL_OK`;
- `patterns_bracketed`: a literal `pgrep -f` or `pkill -f` pattern is bracketed, after the refusals;
- `make_waits_scoped`: a process wait on a make run becomes `l7r-gate.sh own-make <target>`.

**Escapes**: `DETACH_OK` for `untracked_runs`, `CRON_OK` for `periodic_reports`, `SLOW_POLL_OK` for `slow_waits`, `POLL_OK`
for `busy_waits`, `disguised_sleeps` and `file_waits`' backgrounding; a token with no reason opens nothing.

- `escape_still_corrects`: a `POLL_OK` wait is still bracketed and scoped, and still held to `slow_waits`.
- `producer_elsewhere`: a `file_waits` wait's proof of life, the 90-minute ceiling of every permitted wait and the refusal of
  a pattern that matches its own command are `WAIT_BOUNDED_BY_PRODUCER`'s; a `POLL_OK` wait gets no proof of life.

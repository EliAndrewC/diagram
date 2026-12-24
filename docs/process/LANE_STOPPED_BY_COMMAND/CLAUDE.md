The lane's runners are stopped by `make lane-stop`, never by a hand kill, which is refused

There are two runners, each an `l7r-gate lane --work` process: `TIER=lane` is validation's, `TIER=check` promotion's.

- `stopped_by_command`: `make lane-stop NOW=1 TIER=<lane|check>` ends that runner's whole process group at once, writes its `stop`
  line and leaves the other running. Without `NOW=1` a runner ends after its batch or check in flight; with no `TIER=`, both do.
- `tier_named`: `NOW=1` with no `TIER=` stops neither while either runs: it says what each would lose, exit 2.
- `term_ends_group`: a TERM to a runner that leads its process group ends the whole group, its `make land` gate included.
- `kill_refused`: a `kill`, `pkill` or `killall` reaching a live runner is refused. `kill -0`, another process's pid, a pid the
  command does not spell out (`$pid`) and a mention pass.
- `gate_pattern`: a `pkill` or `killall` pattern reaching a process of a runner's gate is refused, naming that process. A kill by pid
  passes, as does a `pkill` held to a parent, group or session (`-P`, `-g`, `-s`).

**Instead**: for a runner, `make lane-stop` as above; for a process of your own, `pgrep -af <pattern>`, then `kill <its pid>`.

**Escape**, both refusals: the command ending `# LANE_KILL_OK: <reason>`, two words and eight characters or more, logged.

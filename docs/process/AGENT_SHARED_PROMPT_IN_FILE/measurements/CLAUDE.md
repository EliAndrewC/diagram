- `results/<run>/commands.sh`, run from the repository root: over the span of the last 200 landed tasks on `develop` (`N=` for
  another count), the repeated blocks the guard refused, by agent type, and those it passed on `AGENT_PREFIX_OK`, read from `make
  guard-log GUARD=agent-prefix`. The guard logs the wave rule's firings under the same name; they are counted apart. The log names
  no task, so the escapes are an upper bound on the tasks that used one.
- `2026-12-04/470-t105-prompt-cache-order/` - what a headless launch puts before its cached text, and what each flag moves.
- `2026-12-28/s2676-cold-starts/` - `firstcalls.py <from UTC> <to UTC>`: how much of its opening each kind's first call read from the cache, and why
  the cold ones were cold.

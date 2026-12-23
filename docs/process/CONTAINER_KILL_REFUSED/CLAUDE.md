A `kill` or `pkill` that can reach process 1 or every process is refused: it stops the whole container

- `one_target`: a `kill` whose target is `1` or `-1`, or a `pkill` whose parent, group or session (`-P`, `-g`, `-s`) is, is refused.
  `-1` as `kill`'s first word is the signal HUP where a target follows it. A probe (`-0`), a list (`-l`), any other pid and a mention
  pass.
- `fallback_target`: so is one whose target can become `1` or `-1`: by an `echo` or `printf` inside its `$(...)`
  (`$(pgrep ... || echo 1)`), by a `${p:-1}`, or by a name the same command gave either.
- `no_escape`: no token lets one through, the lane runner's `LANE_KILL_OK` included.

**Instead**: `p=$(pgrep -f '<pattern>') && [ -n "$p" ] && kill $p`; for its children, `p=$(pgrep -d, -f '<pattern>') && [ -n "$p" ] && pkill -P "$p"`.

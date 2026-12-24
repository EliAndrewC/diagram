A runner works through a `make land` gate, a child of its own in the lane's tree. A runner killed by hand can leave that gate running
there while the next runner resets the tree under it, and it leaves no `stop` line, so the lane's log does not say that the stop was
meant. The command does both parts.

`stopped_by_command`: the group is ended, not the runner's pid, because the gate and its children are in it. The runners are stopped
one by one because each is a process of its own, with its own supervisor, tree and open work. Without `NOW=1` nothing in flight is
thrown away, so no runner need be named.

`tier_named`: `NOW=1` throws work away. Validation's batch is resumed and loses its attempt in flight; promotion's check is cut afresh
and loses everything since its snapshot. The command asks even where one runner alone is live, since a caller who meant the other
would lose this one's work. With neither live there is nothing to choose, and it says so. It has no escape: naming the runner is the
way through.

`term_ends_group`: a plain `kill <pid>` sends TERM, and this makes even one that gets past the refusal end the gate too. It stops at
a runner that leads no group, such as one run by hand from a shell, whose group is the shell's. Nothing can catch a `kill -9`, so that
one still leaves the gate running. It refuses nothing and so has no escape.

`kill_refused`: the refusal stands beside `term_ends_group` for the `kill -9` and for the missing `stop` line.
- It covers both runners, by whichever of the gate's programs runs them (`l7r-gate`, `l7r-gate-lane`), and a group's `-<pgid>`.
- `kill -0` sends no signal. A pid the command does not spell out is passed because the guard would have to guess it.
- A pattern is matched as its command matches it: `pkill -f` against the whole command line, `pkill` against the process's name,
  `killall` against the exact name. One that is no regular expression is matched as text.
- A runner's supervisor (`l7r-gate lane --supervise`) is not covered; no source explains that boundary.
- A fault of the code: a `pkill` held to another parent, group or session, or sent with `-0`, cannot end a runner, yet is refused when
  its last word matches one. `pkill -P $$`, meant for the shell's own children, is, since `$$` read as a pattern matches every
  line. Until it is repaired, end that command with the escape. A repair is filed.

`gate_pattern`: a short pattern meant for a job of the session's own can match a word in a gate recipe's text, as `fee` matches
`feed`, and end its shell; the gate then goes red with its failures unread.
- A kill by pid passes because it means the process it names, and a held `pkill` because it is kept to what it is held to.
- A headless agent the runner started, and what that agent runs, are not covered: they are no part of the gate.

The escape is its own token because the same guard's other one, `BUILDER_TREE_OK`, is about trees. No source names a case it was made
for; the fault above is the one case seen.

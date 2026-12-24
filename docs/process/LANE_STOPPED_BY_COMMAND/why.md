A runner works through a `make land` gate, a child of its own in the lane's tree. A runner killed by hand can leave that gate running
there while the next runner resets the tree under it, and it leaves no `stop` line, so the lane's log does not say that the stop was
meant. The command does both parts.

`stopped_by_command`: the group is ended, not the runner's pid, because the gate and its children are in it. The runners are stopped
one by one because each is a process of its own, with its own supervisor, tree and open work.

`tier_named`: `NOW=1` throws work away. Validation's batch is resumed and loses its attempt in flight; promotion's check is cut afresh
and loses everything since its snapshot. The command asks even where one runner alone is live, since a caller who meant the other
would lose this one's work. With neither live there is nothing to choose, and it says so. It has no escape: naming the runner is the
way through.

`outcome_said_last`: the command is often read through `tail -1`, which shows one line. With each runner's outcome on a line of its own,
that one line is promotion's alone, and validation's runner reads as if it had been left running. A runner found not running has often
ended on an error of its own, so the line quotes its last `stop` line, the reason cut at 80 characters (a GUESS, for a line that can be
read at a glance). A runner that `TIER=` leaves out and that is not running is not named: nothing became of it. The refusal of
`tier_named` stops nothing and prints no such line. This rule refuses nothing and so has no escape.

`term_ends_group`: a plain `kill <pid>` sends TERM, and this makes even one that gets past the refusal end the gate too. It stops at
a runner that leads no group, such as one run by hand from a shell, whose group is the shell's. Nothing can catch a `kill -9`, so that
one still leaves the gate running. It refuses nothing and so has no escape.

`kill_refused`: the refusal stands beside `term_ends_group` for the `kill -9` and for the missing `stop` line.
- It covers both runners, by whichever of the gate's programs runs them (`l7r-gate`, `l7r-gate-lane`), and a group's `-<pgid>`.
  The code takes a `-<pgid>` as a target only past `--`, so `kill -9 -<pgid>` passes, and it reads only a pattern command's last
  word, so `pkill -f 'lane --work' -u root` passes: there it falls short of the rule. The last-word reading holds for `gate_pattern`
  too. A repair is filed.
- Both refusals, this one and `gate_pattern`, read the commands of the `Bash` tool alone; no source explains that boundary. They do
  not ask who runs the command, so a subagent's kill is judged as the session's own is; no source gives a reason for that. A kill
  inside a script the command runs passes unseen, since a hook reads only the command that started it. One in a quoted string or a
  heredoc given to another shell (`bash -c '...'`) passes too: the guard reads quoted text and a heredoc's body as no command, and no
  source explains leaving that form out here.
- `kill -0` sends no signal. The guard cannot read a pid the command does not spell out (`$pid`), and passes it: where that pid is a
  runner's, the guard falls short of the rule.
- A pattern is matched as its command matches it: `pkill -f` against the whole command line, `pkill` against the process's name,
  `killall` against the exact name. One that is no regular expression is matched as text.
- A runner's supervisor (`l7r-gate lane --supervise`) is not covered; no source explains that boundary.
- A fault of the code: a `pkill` held to another parent, group or session, or sent with `-0`, cannot end a runner, yet is refused when
  its last word matches one. `pkill -P $$`, meant for the shell's own children, is, since `$$` read as a pattern matches every
  line. Until it is repaired, end that command with the escape. A repair is filed.

`gate_pattern`: a short pattern meant for a job of the session's own can match a word in a gate recipe's text, as `fee` matches
`feed`, and end its shell; the gate then goes red with its failures unread.
- A kill by pid passes because it means the process it names.
- A `pkill` held to a parent, group or session (`-P`, `-g`, `-s`) that is not the gate's does not reach the gate. The code passes every
  held one, the gate's own included, and there falls short of the rule. It reads a `killall` by the same options, where `-s` names the
  signal and `-g` ends the whole group, so it passes `killall -s KILL <name>` too. A repair of both is filed.
- A headless agent the runner started, and what that agent runs, are not covered: they are no part of the gate.

`kill_refused` and `gate_pattern` share one escape, `LANE_KILL_OK`, its own token because the same guard's other one,
`BUILDER_TREE_OK`, is about trees. No source names a case it was made for; the refused `pkill -P $$` is the one case seen.

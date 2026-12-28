The mirror is where every session's work is integrated, so a stray write or commit there mixes into another session's landing. The
sessions made such writes without meaning to: a shell starts in `/diagram`, a subagent's starts where its parent's stands, and a
bare `cd /diagram` in one call is still in force in the next. The guards that ran inside the tools saw no `git commit`. A guard that
asked where the shell STOOD refused almost only correct work: scratch files and trees written by their full paths. So the question
is where the write lands.

- **`landing_judged`: the shell's directory comes with the call, and the command's text moves it.** The walk (`l7r_tree_walk::tree`)
  takes the directory the hook is given, follows each `cd` (a `CDPATH`'s too), assignment and subshell, and classes each write: the
  mirror, a tree under it, in the directory of trees of either layout (`/diagram/.worktrees/`, or the older layout's), or elsewhere.
  Both are read because a tree's write is never the mirror's in either. A correct command is told nothing. The walk is shared: other guards
  that ask where a write lands read it, under their own decisions. A scratch repository made inside a tree is taken for the mirror
  while the shell stands in it, a fault of the code.
- **`write_moved`: a refusal costs a round trip to say what the guard can do itself.** Rewriting the `cd`, or putting `cd <tree> &&`
  in front, not redirecting the one write, leaves the shell in the tree, so the next command is cured too. The session's tree is the
  one the pool's registry names as the coordinator's; a subagent's command goes to its parent's, because its payload carries the
  parent's session id and a move into another session's tree would mix their work. Every rewrite is judged again before it is given,
  so none is returned that the guard would refuse.
- **`unmovable_refused`: a wrong rewrite costs a session its command, a refusal one turn.** The refusal names its case: no tree
  found for the session, a tree that does not stand, or a shape the rewrite cannot rebuild - a command that opens with a function
  definition, or a `cd` into the mirror through a variable. Do instead: `( cd <your tree> && <command> )`. The text of the first
  two still describes an older layout, a fault already filed.
- **`named_refused`: a command that names the mirror says what it means**, and the guard does not guess at another meaning. Copying
  FROM the mirror is a read. An Edit, Write or NotebookEdit call names its file whatever the shell's place, so it is judged by that path
  alone, against the main checkout of the repository the file lies in, and told the same file in its tree.
  The `.tooling/` directories lie in the mirror and are held with it.
- **`git_forms_read`: each form was run in a scratch repository and what it changed was compared.** Where git runs, `commit`, `add`,
  `push`, `tag` and the other common writers count, `.git` alone or not, and so does a `branch` that writes. A read-only
  subcommand's output file counts where it is named. Twelve less common ones count only in the forms that change a work tree: the
  tree that `worktree add`, `remove` and `move` name, and `init <dir>`'s, as that of the subcommand that copies a repository;
  `config --file`'s file and `--global`'s home file; and `switch`, `bisect`, `sparse-checkout` and `submodule`'s writing forms where
  git runs. `fetch`, `notes`, `update-ref`, `symbolic-ref` and the rest of their forms are no write. No source says why the common
  ones that touch `.git` alone were kept as writes.
- **`text_resolved`: read as unknown, a scratch path in a variable is refused in the mirror.** Resolved: a loop's literal values; a
  name assigned more than once, at the value it holds at each read in straight-line code and at every value across a branch, loop,
  condition, subshell, pipe or function; one that follows itself (`S=$S/sub`); a name no one assigns, as the guard's environment
  holds it or else empty (`touch $UNSET/f` is `/f`, `cd $UNSET` goes home); `${N:-W}`, `${N%SUFFIX}`, `$(dirname X)`, `$(basename
  X)`, `$(pwd)`, `$PWD` where it is assigned, and a `$(mktemp ...)` where mktemp makes it. A `\`-continued line is one command; a
  `${VAR}` or an in-word `$(...)` is part of its word. Trying every value is the safe side: it may refuse a scratch write, never
  pass one of the mirror. The two bounds are conventions, set for the walk's cost, since each value is a walk of the whole command:
  128 values of a lone name took 44.7 ms and 256 took 171 ms, and the largest loop met in 59,116 recorded commands held 31. Past
  either bound the name is unknown.
- **`unknown_last_known`: one rule for every tool, drawn toward the mirror.** Unknown are a name set by `read`, `mapfile`, `printf
  -v` or `+=`, a substitution's value, `$RANDOM`, and any name once `source` or `eval` appears. `$R/out.$n` with `R=/tmp/r` is
  scratch, since its start is known; `/$X/b`, whose start the mirror lies under, counts as nothing known. With nothing known, a
  shell last known in the mirror makes it the mirror's, else `cd $(somewhere) && git commit` would be a way past the guard; from a
  tree it is elsewhere.
- **`quoted_word_whole`: `cp /tmp/a "/diagram/x y"` once passed**, its destination read from the word before. A `$(...)` in double
  quotes is walked as a command outside quotes is. A refusal shows such a word as an empty pair of quotes, the text the guards that
  read a segment were built on.
- **`program_judged`: an interpreter can write anywhere, so its write counts where the shell stands unless the program is seen only
  to read.** It is judged by a list of known writers, so a writer the list lacks passes; one it cannot tell is a write. The list is
  sought in the program's code: a word in a comment or a plain string (a log's field `move`) writes nothing. One that
  stands in the common git directory is judged by where its writes land, for `records_outside`. A program
  that writes only through `sys.argv[N]`, or a name bound once to it and only opened, writes that word of the command. It does so
  only where each word before the N-th is surely one word: an unquoted `$f` over a file name with a blank would shift them. Any
  other program that writes keeps the shell's place. A script file's program is not read here, and no source says why.
- **`records_outside`: builders and the close-out write their reports there from every tree**, and a report moved into a tree would
  land as a stray file. Git's own files beside them (`HEAD`, `index`, `refs/`) stay the mirror's. The code knows the records by the
  prefix `l7r-`, the page runner's by `.git/page-sessions/`, and a tree's own (`.git/worktrees/<tree>/`) by their not bearing one of
  git's names, which are few where a builder names a log as it likes. Elsewhere in `.git/` a record under another name is refused.
- **`reads_unheld`: a precise hook would fire on nearly every correct command.** To catch a diagnostic that reports the wrong tree
  it would have to ask `git -C` of every git call. It rests on habit (`docs/process/worktrees/part-4.md`, "Name the tree in the
  command").
- **`corpus_replayed`: the commands are real ones, with the directory each ran in**, so a change to the walk that refuses correct
  work is seen by the row. Each row holds its verdict, and a red names the row that moved: mend the walk. The set is that one
  week's; no source says why it is not added to.
- **`escape_reasoned`: the case is work the GM or a tool's own rule puts in the mirror**, such as a leftover he asked to have
  removed. An Edit call has no place for the words but the file's own text, so such a write goes through
  Bash. Its reason is as `GUARD_ESCAPE_STATES_REASON` asks.

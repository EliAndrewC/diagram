Several sessions and agents write into trees that share one git directory, and a write or a commit that lands in the wrong one
is found only at a landing, where it is nobody's: so each writer has a place of its own. A builder and a spec agent are held to
theirs by the two guards below, never by their brief alone. A document agent is given a tree of its own by a make target, with no
guard holding it there. The three pointer rules name the narrower decisions that hold the rest.

- **`builder_confined`: a builder writes only in its own tree.** A builder's shell is reset to the coordinator's tree between
  calls, so a relative write, or an absolute one copied from the session's paths, lands there, where the landing finds it
  uncommitted and nobody's. The tree is the one the pool's registry holds for the brief's feature and task, never the brief's word alone, since a tree released at the hand-in and handed to
  another task is no longer this builder's. What is confined stops at a briefed builder - a subagent whose brief holds the
  marker `BUILDER-BRIEF`, or the lane runner's headless builder, which has no agent id and carries the marker in its first prompt - because only
  a briefed builder has a tree to hold it to: the main session, a defined agent and an ad-hoc agent pass, as do a brief that
  will not read and a tree with no registry, since a guard that cannot see the pool does not guess it. The open places are the
  ones a builder's work needs outside its tree: the scratchpad, its own scratch files, `/tmp/karo-check`, `/dev`, and the handoff
  and report directories its brief names. Its scratch files are `/tmp/<feature>-t<n>-*` for each task of its brief, the place the
  brief prints: the name says whose a file is, so another task's is refused and the landing of its own task sweeps it. Large scratch
  (a build, a copy of the repository, 1 GB or more) has its own place, because `/tmp` is on the smaller disk: the `scratch/` folder
  of the external drive, by the setting `builds-outside-at`, while its marker is there, else `karo-tmp-kept/builders/` in the common git
  directory. The landing of its task clears both, and the hourly sweep what is left after three days (`DISK_SWEPT_BY_AGE.scratch_moved`).
  Every brief names the place, and the launcher refuses a make in a copy or with a target folder under a task's `/tmp` name, since a place only
  named was not used; a hook's query there is let pass, and cargo started by a script of the builder's own is not seen. A copy in the
  large place builds beside itself, by a link in the cache. A copy of the tree made there builds in `~/.cache/l7r-cargo-target/` under
  the copy's own name, so that folder is the builder's to remove; making the folder the large scratch stands in is no write of
  anyone's. The budget is counted a builder because a count a day grows with the builders at work: what is left to refuse is a file in
  `/tmp` whose name says no task, which two builders may share and no landing sweeps, and state that is the lane's or another's. A scratch file is
  judged where the path truly leads, so a link there into a tree is a write in that tree. The scratchpad is opened by its prefix, `/tmp/claude-`, so every session's scratchpad is open, not the
  builder's alone; why it is not narrowed to the builder's own is unexplained. A place the command makes by `mktemp`, known by
  its template's closing `XXX`, is open where no git tree lies above it, since a fixture made there dirties no tree; one made
  inside a tree (`mktemp -p <tree>`) dirties that tree and is refused. The rest of the common git directory is written by the
  tooling's own commands (`make task-add`, `make builder-done`), whose writes a make recipe makes and no word of the command
  names, so they pass unseen. So does the place a `make` or a Python program runs in, which names no file, and a redirect onto a
directory, which the shell refuses; a directory a file tool names (`rm -r`, a `cp` into it) is a write like a file. A path
  built from what the guard cannot read (a positional parameter, a name read from input, a substitution) is judged by the part
  before it, since that part mostly says whose place it is, and a write let through there leaves a file the builder may not then
  delete by its plain path; a path whose very start is unread passes, since nothing says where it lands. When it fires:
  write the same path in the builder's tree, which the refusal names, with `cd <tree> && <command>` in the same call. Its escape
  is for a job that truly lies outside the tree. The Edit and Write tools carry no command, so theirs stands in the brief, as the
  dispatching session's word that the job lies outside; that word covers the whole job, so a shell write under it passes with no
  reason of its own.
- **`git_writes_placed`: a git write is judged where git runs.** A `cd` that fails leaves the next git
  write in the builder's reset place, the coordinator's tree, where a stray commit is filed onward and blocks handouts. So a
  git write is placed where it changes the repository, and every write after a `cd` whose failure the command does not stop is
  placed in the coordinator's tree as well. A command stops a failure by an `exit` or `return` the failure reaches: `cd X || exit 1`,
  or the `{ ...; exit 1; }` group after the `||`, unless a branch or a loop in the group may skip it; one in a `( ... )` leaves
  that subshell alone and stops nothing. A `cd` to a directory that stands, with no command
  before it that could have taken the directory away, cannot fail and leaves no doubt.
  Where the shell stood in no tree, only a removal is doubted: such a `cd` hardly ever fails, and the file it would leave lies in no tree. It reads no `if`, loop or `case` as a whole, so a write in one after `cd X &&`, or
  after `if ! cd X; then exit 1; fi`, is placed in the coordinator's tree too though the command stops there: the safe write
  is refused, a gap filed to be closed, and the sure `cd` below passes. A git write here is one of these subcommands
  (`rust/guard/shared/tree_walk/src/tree/git.rs`, `GIT_WRITES`): `commit`, `add`, `merge`, `rebase`, `reset`, `checkout`, `restore`,
  `rm`, `mv`, `apply`, `am`, `stash` but its `list` and `show`, `cherry-pick`, `revert`, `push`, `pull`, `clean`, `tag`, and a `branch`
  that writes; `worktree`, `init`, `switch`, `bisect`, `sparse-checkout`, `submodule`, `config` and the one that copies a
  repository are judged by their own arguments, where their form writes a tree or a file outside `.git`; `fetch`, `notes`, `update-ref` and
  `symbolic-ref` pass: they write `.git` alone, as `tag` and `branch` do, and why these four are open where those two are
  judged is unexplained. A subcommand on neither list passes unseen. It stops at what only reads, such as `log`, `diff` or `status`. Instead: give git
  `git -C <dir>`, and make a `cd` sure as `mkdir -p <dir> && cd <dir> || exit 1`. Its escape is `builder_confined`'s.
- **`spec_commits_own_feature`: a spec agent's commit carries only its own feature's files.** `spec-amend` and `spec-cycle`
  commit in the tree their dispatch names, where cycles may run side by side; a plain `git commit` takes everything staged, so one
  cycle's commit could sweep in what another had just staged. Its paths are asked of git - the staged ones, the tracked
  changes under `-a`, a pathspec's changed paths - and each must lie under the feature the message opens with: its leading
  digits before a colon or a space, as in `<feature>:` or `<feature> <task>:`. A message opening with no feature is judged as a
  commit with no inline message (`-F`, or none given) is: by the one feature the carried paths name. Where they name several, or
  none, no path is the agent's own and the commit is refused, the refusal asking for a message that opens with the feature; a
  commit that carries nothing passes. It holds these two agents alone, the ones that
  commit side by side in one tree; every other session's and agent's commit passes this rule. Instead:
  `git -C <tree> commit -m '<message>' -- specs/open/features/<feature dir>/`, which leaves the rest staged for the other cycle's commit, and
  for a path staged by mistake `git -C <tree> restore --staged -- <path>`. Escape `SPEC_COMMIT_OK`, for
  the one case the guard's refusal gives, `ledger_by_tool`'s: ledger rows already written without `COMMIT=`, all of them the
  cycle's own. No case is recorded for a path outside the feature, where the pathspec commit above is the way.
- **`ledger_by_tool`: the review ledger is committed by its tool, not by git.** Two cycles side by side append rows to the one
  working-tree ledger, and a pathspec commit of it takes the other's uncommitted rows too. The rule holds both
  agents: the guard opens no path outside its feature to either, the ledger included. `spec-amend` writes no rows, and its
  refusal names the commit limited to its own feature's paths. `spec-cycle` writes the cycle's rows, so it commits them alone with
  `make ledger-owed WRITE="<...>" AGENT="<ids>" COMMIT="<feature> <task>: its ledger rows"`, which its refusal alone names;
  rows already written without `COMMIT=`, where `git status --short` shows only the cycle's own, are committed whole under
  `SPEC_COMMIT_OK`, as the refusal prints.
- **`agent_edits_not_swept`: a broad add would commit an agent's work under the session's subject.** The agent could then not judge the
  commit as its own. Each edit is recorded at its call, with the file's blob at `HEAD`, and the record is spent once a commit takes the
  file or the edit is thrown away. The session's open agent calls would not do instead: a background dispatch returns at once, and
  neither it nor its end names the files. A shell command's record is kept 10 minutes (`GRACE`, a GUESS set at the longest a foreground call may run) though its file does not differ
  yet, since its write may still come.
- **`paperwork_own_tree`: in the coordinator's tree, a document agent and the session stop each other.** They collide on git's lock
  and can lose commits when the tree moves, or the session holds back its own filings, the GM's words and the reviewer notes till
  the agent is done. The tree is one dispatch's, so what stands in it is that dispatch's work. It has no build cache, so it is
  made in seconds, and `make file-staged` knows it by a mark the make target alone writes, never by its name: a worktree made by
  hand files nothing. The drop is refused over an uncommitted path, a commit whose content `staging` lacks, or the kept place of a
  held filing, since each would go with the tree. `REASON` drops it all the same: no source records a case it was made for, so
  work worth keeping is filed first. It covers the agents that write documents alone; a builder has its pool tree,
  and a close-out that is a builder's task, its `verdict-apply` with it, runs in the one held for that task.
  Its limit: no guard refuses such an agent the coordinator's tree, which the `spec-cycle` and `verdict-apply` briefs still admit.
  The code falls short in one place: the refusal of the session's own write of a spec prints a dispatch naming the coordinator's
  tree, not a tree of the cycle's own, a fault filed to be mended.

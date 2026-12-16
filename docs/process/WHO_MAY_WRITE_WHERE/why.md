Several sessions and agents write into trees that share one git directory, and a write or a commit that lands in the wrong one
is found only at a landing, where it is nobody's: so each writer is held to its own place by a guard, never by its brief alone.
The GM grouped the coordinator-edit, make-only and builder-tree guards as serving one question, who may write where; the two
guards below answer it for a builder and a spec agent, and the three pointer rules name the narrower decisions that hold the
rest.

- **`builder_confined`: a builder writes only in its own tree.** A builder's shell is reset to the coordinator's tree between
  calls, so a relative write, or an absolute one copied from the session's paths, lands there, where the landing finds it
  uncommitted and nobody's. On 2026-11-26, of the eleven landings after builders moved to worktrees, the one that took the
  dirty-tree path was a mistaken landing whose "nobody's" work was the task's own code. The tree is the one the pool's registry
  holds for the brief's feature and task, never the brief's word alone, since a tree released at the hand-in and handed to
  another task is no longer this builder's. What is confined stops at a briefed builder - a subagent whose brief holds the
  marker, or the lane runner's headless builder, which has no agent id and carries the marker in its first prompt - because only
  a briefed builder has a tree to hold it to: the main session, a defined agent and an ad-hoc agent pass, as do a brief that
  will not read and a tree with no registry, since a guard that cannot see the pool does not guess it. The open places are the
  ones a builder's work needs outside its tree: the scratchpad, `/tmp/l7r-check`, `/dev`, and the handoff and report directories
  its brief names; the rest of the common git directory is written by the tooling's own commands (`make task-add`,
  `make builder-done`), whose writes a make recipe makes and no word of the command names, so they pass unseen. When it fires:
  write the same path in the builder's tree, which the refusal names, with `cd <tree> && <command>` in the same call. Its escape
  is for a job that truly lies outside the tree: `BUILDER_CONFINE_OK="<two words or more>"` in the Bash command, or for the Edit
  and Write tools, which carry no command, the dispatching session's brief line `BUILDER_CONFINE_OK: <reason>`, since only that
  session can say the job lies outside.
- **`git_writes_placed`: a git write is judged where git runs.** On 2026-12-08 a builder's reproduction opened with a `cd` into
  a scratch directory that did not exist, so its `git add` and `git commit` ran in its reset place, the coordinator's tree,
  three times; the three commits reached staging and develop by filing and blocked every handout. So a git write (`add`,
  `commit`, `reset`, `init` and the rest the guard's walk reads) is placed where it changes the repository, and every write
  after a `cd` whose failure the command does not stop is placed in the coordinator's tree as well. Instead: give git
  `git -C <dir>`, and make a `cd` sure as `mkdir -p <dir> && cd <dir> || exit 1`. Its escape is `builder_confined`'s.
- **`spec_commits_own_feature`: a spec agent's commit carries only its own feature's files.** `spec-amend` and `spec-cycle`
  commit in the coordinator's tree, and on 2026-12-01 several cycles ran there side by side; a plain `git commit` takes
  everything staged, so one cycle's commit could sweep in what another had just staged. None of 85 spec-agent commits had yet
  (2026-12-01): the rule is drawn before the first. Its paths are asked of git - the staged ones, the tracked changes under
  `-a`, a pathspec's changed paths - and each must lie under the feature the message opens with (`<feature>:` or
  `<feature> <task>:`), or, with no message, the one feature the paths name. It holds these two agents alone, the ones that
  commit side by side in one tree; every other session's and agent's commit passes. Instead:
  `git -C <tree> commit -m '<message>' -- specs/<feature dir>/`, which leaves the rest staged for the other cycle's commit, and
  for a path staged by mistake `git -C <tree> restore --staged -- <path>`. Escape `SPEC_COMMIT_OK="<two words or more>"`, to
  commit as it stands.
- **`ledger_by_tool`: the review ledger is committed by its tool, not by git.** Two cycles side by side append rows to the one
  working-tree ledger, and a pathspec commit of it takes the other's uncommitted rows too. So `spec-cycle` commits its own rows
  alone with `make ledger-owed WRITE="<...>" AGENT="<ids>" COMMIT="<feature> <task>: its ledger rows"`, which the refusal names;
  rows already written without `COMMIT=`, where `git status --short` shows only the cycle's own, are committed whole under
  `SPEC_COMMIT_OK`, as the refusal prints.

## No git write in the GM's repository (2026-06-01, commit 42a1ff51ee)

- **Weighed**: who does the git of the repository mounted from the GM's laptop. The commit wrote the answer into the project's
  instructions; no feature, task or ruling records it.
- **Taken**: the GM does all of it, and a session may read (`git_write_refused`, `read_only_passes`).
- **Reopens**: the GM asking sessions to commit there.

## A guard, with edits left alone (2026-08-24, commit 083fa70193)

- **Weighed**: the written rule, which an audit found nothing was checking, against a guard; whether the guard refuses edits too; and
  whether it takes an escape. The commit records the audit; no feature or task does.
- **Taken**: a guard on git's writes alone, with `edits_pass` and `misread_escape`, for `why.md`'s reasons.
- **Rejected**: refusing edits, which would have broken the documented workflow for the GM's notes.
- **Rejected**: no escape, as the same guard has for a force push, since a read taken for a write would strand a session.
- **Reopens**: an edit made there from this repository that the GM did not want.

## A mention of the escape opens nothing (2026-08-30, 169 T04)

- **Weighed**: the token matched anywhere in the command, matched outside quotes, or read by the one matcher the guards share. A review
  found that a search for the token opened the guard for a commit later on the same line (169 research R3).
- **Taken**: the shared matcher, for `misread_escape`: it leaves out a search command's words as well.
- **Rejected**: matching outside quotes, which was tried and still let that commit through, the token being a bare word there.
- **Reopens**: a mention that opens the guard again.

## The escape owes its reason and is recorded (2026-08-30, feature 170 FR-001, FR-002)

- **Weighed**: a bare token let through with nothing logged, or refused, with each use recorded. The use of this one looked the same
  as an ordinary permitted command.
- **Taken**: `misread_escape` with a reason, and its use logged, as `docs/process/GUARD_ESCAPE_STATES_REASON/` has it for every guard.
- **Rejected**: the bare token, whose reason was asked for in the text alone.
- **Reopens**: a recorded reason that shows a write was let through.

## Git read however it is spelled (2026-09-03 to 2026-11-27, 178 T34, 451 T295, T306, T453)

- **Weighed**: whether what was mended for the force push and the rewrite holds for this refusal too: a quoted value before git, and git
  by its path, behind a wrapper or in quotes.
- **Taken**: it does, as `git_read_alike`, one reading serving the guard's two decisions.
  `docs/process/HISTORY_NEVER_REWRITTEN/history.md` weighs each spelling.
- **Reopens**: a spelling that should count as git for one of the two decisions and not for the other.

## The conversion (2026-12-24, 522 T67)

- **Weighed**: the writes the guard lets through and the harmless commands it refuses, as limits of the rules or as faults of the code;
  and `edits_pass`, whose workflow has left this repository, kept or dropped.
- **Taken**: the decision as made, no rule changed. The faults of `git_write_refused` and `read_only_passes` are filed as 523 T59,
  with the question of gm-assistant's own repositories under the path.
- **Rejected**: a card listing the verbs the guard knows, since the decision forbids every git write there.
- **Rejected**: dropping `edits_pass`, since the instruction that nothing there is edited was never weighed as a change of this decision.
- **Reopens**: more than 1 in 100 of the last 200 landed tasks meeting a refusal of a command that writes nothing there, each such
  firing taken as a task of its own, which bounds the share from above (a GUESS).
- **Measurements**: the guard's recorded firings
  - `measurements/results/2026-12-24T11-21-01Z/`: no refusal of a git write there and no escape since 2026-11-26; the guard's 9
    firings were all of its other decision

## Where the code and the text disagreed at the close-out (522 T67, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `MOUNT` in `repo_safety_hooks.rs` (523 T59): decided: `git_write_refused`. `MOUNT` in `repo_safety_hooks.rs` (523 T59): decided: `read_only_passes`.
- **Taken**: `git_write_refused` and `read_only_passes` stand as decided before the conversion, and the code is to follow, filed as 523 T59.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, as `git -C /host-l7r-repo pull`, `git -C "/host-l7r-repo" commit` or `git --git-dir=/host-l7r-repo/.git commit` runs unrefused; harmless reads, and a commit in /diagram on the same line as an earlier `cd /host-l7r-repo`, are refused until escaped or retyped.
- **Reopens**: the GM asks sessions to pull, fetch or prune in /host-l7r-repo for them, so that only the listed verbs are theirs alone (523 T59); a `stash list`, `tag -l` or `merge-base` a session ran in /host-l7r-repo is found to have changed the GM's repository (523 T59).

## The repository a command lands in, not its words (2026-12-24, 523 T59)

- **Weighed**: more verbs and spellings added to the two patterns, or the repository and the subcommand read from the command; a list of
  git's writes, or of its reads; and what the repositories under the same path are to this decision.
- **Taken**: the repository read, by the shell reader the tree guards share, and the reads listed, for `git_write_refused` and
  `read_only_passes`: each form of write 522 T67 found passing is refused, and each harmless one it found refused passes. And
  `gm_assistant_copy_passes`, since `two_routes` of `docs/process/GM_ASSISTANT_TREE_UNWRITTEN/` sends sessions to commit in a copy.
- **Rejected**: a longer list of writes, which passes the next verb nobody thought of.
- **Rejected**: every git write passed in a copy, since a linked work tree shares its branches and settings with the main tree.
- **Rejected**: the other repositories under the path passed, since no source sends a session to write in one.
- **Reopens**: a git command that only reads there refused, or a write there found to have passed; or gm-assistant's copies made somewhere
  other than those two directories.

## 2026-12-25: its escapes and false refusals reopen it by a share, not at one (S1732)

- **Weighed**: any one escape or false refusal, as the trigger stood, or a share of the last landed tasks, as `task_share_thresholds`
  (`docs/process/process-format.md`) asks. One case says nothing of how the decision works.
- **Taken**: more than 2 of the last 500 landed tasks. A git change by a session found in the GM's repository still reopens it at one:
  that is the harm itself.
- **Rejected**: 2%, the line of the busier guards: `host-git-write` refused commands on one occasion in the two weeks to 2026-12-25,
  so 10 cases in 500 would never come.
- **Measurements**: by the method of `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1719-escape-triggers/`.
  - no escape in the seven days to 2026-12-25T22:00Z over 1,510 landed tasks. Six refusals, in two seconds of 2026-12-25, each of
    a command that writes, so none wrong.
- **Reopens**: sessions sent to work in that repository more often, which would make 2 a small share of the guard's firings.

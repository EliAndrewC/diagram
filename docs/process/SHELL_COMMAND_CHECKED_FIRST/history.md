## 2026-09-12: a command is checked before it runs (feature 236 FR-004, FR-004a, FR-005, FR-006)

- **Weighed**: the failures of one session that a cheap check could have caught (236 research R2): a `sed` that did not parse, a
  commit message whose inner quotes closed it, a placeholder co-author address. The GM asked for such mistakes to be caught early and
  cheaply, backticks among them (`specs/236-catch-mistakes-early-and-cheaply/request.md`).
- **Taken**: `parse`, `executing_backtick`, `commit_dash_m` and `coauthor_address`, each a refusal with `escape`, for `why.md`'s
  reasons. Of the 238 commands replayed, `parse` refused 2 and `commit_dash_m` 23 (236 research R6, R9).
- **Rejected**: plain `bash -n`, which refuses a command the tool runs (236 research R6).
- **Rejected**: a warning alone for a backtick, on the ground that some are deliberate: four walkers of the 60 most recent
  transcripts counted 18 to about 100 spans that would run, and none was deliberate (236 research R8).
- **Rejected**: rewriting a `-m`, which would keep the wrong message (236 FR-005).
- **Reopens**: a refusal of a command that would have worked.

## 2026-10-02: an unambiguous `-m` is moved, not refused (the GM's approval, recorded by commit bc3de51cfe alone)

- **Weighed**: refusing every `-m` that `commit_dash_m` holds, or moving those that can be moved exactly. Of September's 229
  refusals, 180 were of a message that was never ambiguous.
- **Taken**: `message_moved`, where the move is exact, as `why.md` says.
- **Rejected**: refusing them all, as 236 FR-005 had it: each of the 180 cost a round trip that prevented nothing.
- **Reopens**: a moved message that differs from the one written.

## 2026-11-27: a commit is read behind a wrapper and git's own options (451 T453)

- **Weighed**: which spellings of `git commit` `commit_dash_m` and `coauthor_address` read. `git -C <dir> commit` was read as no
  commit, and 456 such calls a week went unjudged.
- **Taken**: git is known by its name behind a path, a backslash or a wrapper, and its command past its own options.
- **Rejected**: reading the string of a shell's `-c`: one real use in the week's 71,565 Bash calls, a probe.
- **Reopens**: commits given to a shell's `-c` in real work.

## 2026-12-02: `$'...'` is read as a quoted string (474 T37)

- **Weighed**: whether `executing_backtick` holds a span inside `$'...'`. It refused one after an escaped quote, where bash runs
  nothing.
- **Taken**: `$'...'` outside other quotes is quoted, its `\'` closing nothing; inside double quotes it is two plain characters and
  a span there is still held.
- **Rejected**: mending this guard's call alone: the fault was in the walk it shares with another guard.
- **Reopens**: another quoted form in which bash runs nothing and the walk finds a span.

## 2026-12-18: a merge's conflict is not cut from its output (477 T549)

- **Weighed**: a merge, cherry-pick or revert piped into `head`, `tail` or `grep`. On 2026-12-14 a carry of commits failed silently
  so, and was filed as a records commit alone.
- **Taken**: `cut_conflict`, from inside a subshell or a brace group too.
- **Rejected**: leaving a group's output unread, a limit its plan review blocked.
- **Reopens**: a conflict hidden by a program other than the three.

## 2026-12-20: a heredoc that stops on a prompt is refused (497 T83)

- **Weighed**: 40 calls of 2026-12-14 to 12-20 were denied after a permission prompt no one answered; 19 held `$$(` in a quoted
  heredoc's body. Refuse the form, refuse only the pairs seen to prompt, or answer the prompt with a hook.
- **Taken**: `heredoc_prompt`, on the whole form, for `why.md`'s reason. 27 commands of the form had run with no prompt; each would
  now cost a turn.
- **Rejected**: the pairs alone: 4 of the 19 held none of them.
- **Rejected**: a hook's `allow`: untried, since it could be tested only on the live hook every session runs.
- **Reopens**: a Claude Code version that no longer asks, or publishes what it asks for.

## 2026-12-21: a `sed -i` address that may be empty is refused (500 T17)

- **Weighed**: a `sed -i` whose line number came back empty had appended a sentence to all 19 lines of a feature's `tasks.md`, and
  plan reviews then read it as part of another task.
- **Taken**: `sed_address`, so that the command does not run. The check that finds such a line already written is not this decision's.
- **Reopens**: a refusal of a script whose variable could not be empty.

## 2026-12-24: a search of the whole container is refused (519 T94)

- **Weighed**: two builders looked for a test program with `find /`; the walks held 773 and 389 MB for over 4 minutes, and a
  `pkill -f` of `find` stopped neither. A third walk took 121 seconds the same day. For the `pkill -f`, the task left open a refusal
  or a notice that the process is `bfs`.
- **Taken**: `whole_disk`, holding the `pkill -f` too; why a refusal and not a notice is not recorded.
- **Reopens**: a file that is often sought and stands in no known folder.

## 2026-12-24: a search of the whole history is refused (the GM's expedited route, recorded by commits df063efbd5 and 6e40df6728 alone)

- **Weighed**: two builders asked which commit brought a word in with `git log -S`: one search ran 244 seconds and held 280 MB, the
  other had run 212 seconds and read 2.0 GB when it was measured (`docs/records/measurements/2026-12-24/word-origin/results.md`).
- **Taken**: `whole_history`, naming `make word-origin`.
- **Rejected**: holding `--grep` too, as the rule first did: it reads messages alone, 0.6 s over the whole history.
- **Reopens**: a question of the history that needs the search and that `make word-origin` cannot answer.

## 2026-12-24: where the code and the text disagreed at the conversion (524 T58)

- **Weighed**: the faults `why.md` lists at its end: change the rules to what the code does, or keep them.
- **Taken**: the rules stand as decided; the code is to follow. 516 T45 holds the faults of plain words, `--file=` and
  `--config-env`, 526 T05 the others.
- **Rejected**: writing the gaps into the rules: no ruling narrowed them, and the commands that pass do the harm the rules are for.
- **Reopens**: a gap that cannot be closed without refusing work that is right.
- **Measurements**:
  - `measurements/results/2026-12-24T17-29-23Z`: 30 days of the guard log: 390 refusals, 743 messages moved, no escape.

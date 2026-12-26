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
  commit, and 456 such calls with a `-m` went unjudged in the transcripts modified from 2026-11-20 to 11-27 (T453-D6 in
  `specs/451-time-retro-and-efficiency/archive/plan-done/050-T444-T466.md`; the earlier count, 451 T306's, had not counted
  `git -C`).
- **Taken**: git is known by its name behind a path, a backslash or a wrapper, and its command past its own options.
- **Rejected**: reading the string of a shell's `-c`: one real use in the week's 71,565 Bash calls, a probe.
- **Reopens**: commits given to a shell's `-c` in real work.

## 2026-12-02: `$'...'` is read as a quoted string (474 T37)

- **Weighed**: whether `executing_backtick` holds a span inside `$'...'`. It refused one after an escaped quote, where bash runs
  nothing.
- **Taken**: `$'...'` outside other quotes is quoted, its `\'` closing nothing; inside double quotes it is two plain characters and
  a span there is still held.
- **Rejected**: mending this guard's call alone: the fault was in the walk it shares with `guard_file_hooks`, which gains the
  mend too (the decisions in commit c3bd8d7afe's message).
- **Reopens**: another quoted form in which bash runs nothing and the walk finds a span.

## 2026-12-18: a merge's conflict is not cut from its output (477 T549)

- **Weighed**: a merge, cherry-pick or revert piped into `head`, `tail` or `grep`. On 2026-12-14 a carry of commits failed silently
  so, and was filed as a records commit alone.
- **Taken**: `cut_conflict`, from inside a subshell or a brace group too.
- **Rejected**: leaving a group's output unread, a limit the plan review of 2026-12-18 blocked: `(git merge x) | tail` hides the
  conflict and loses the exit status as the incident did (`T549-subshell-limit` in
  `specs/477-lane-builder-followups/plan-review.json`).
- **Reopens**: a conflict hidden by a program other than the three.

## 2026-12-20: a heredoc that stops on a prompt is refused (497 T83)

- **Weighed**: 40 calls of 2026-12-14 to 12-20 were denied after a permission prompt no one answered; 19 held `$$(` in a quoted
  heredoc's body (measured 2026-12-20 from those days' transcripts; this entry's 40, 19, 27 and 4 are in 497 T83's plan section,
  `specs/497-lane-builder-followups-6/archive/plan-done/060-T83-T85.md`). Refuse the form, refuse only the pairs seen to prompt,
  or answer the prompt with a hook.
- **Taken**: `heredoc_prompt`, on the whole form, for `why.md`'s reason. 27 commands of the form had run with no prompt; each would
  now cost a turn.
- **Rejected**: the pairs alone: 4 of the 19 held none of them.
- **Rejected**: a hook's `allow`: untried, since it could be tested only on the live hook every session runs.
- **Reopens**: a Claude Code version that no longer asks, or publishes what it asks for.

## 2026-12-21: a `sed -i` address that may be empty is refused (500 T17)

- **Weighed**: a `sed -i` whose line number came back empty had appended a sentence to all 19 lines of a feature's `tasks.md`, and
  plan reviews then read it as part of another task. The session's transcript showed the `sed -i` behind commit 2bac65082b (500
  T17's plan section, `specs/500-task-procedures-by-kind-4/archive/plan-done/014-T17-T17.md`).
- **Taken**: `sed_address`, so that the command does not run. The check that finds such a line already written is not this decision's.
- **Rejected**: no other option is recorded.
- **Reopens**: a refusal of a script whose variable could not be empty.

## 2026-12-24: a search of the whole container is refused (519 T94)

- **Weighed**: two builders looked for a test program with `find /`; the walks held 773 and 389 MB for over 4 minutes, and a
  `pkill -f` of `find` stopped neither. A third walk took 121 seconds the same day. For the `pkill -f`, the task left open a refusal
  or a notice that the process is `bfs`.
- **Taken**: `whole_disk`, holding the `pkill -f` too; why a refusal and not a notice is not recorded.
- **Reopens**: a file that is often sought and stands in no known folder.

## 2026-12-24: a search of the whole history is refused (the GM's expedited route, recorded by commits df063efbd5 and 6e40df6728 alone)

- **Weighed**: two builders asked which commit brought a word in with `git log -S`: one search ran 244 seconds and held 280 MB, the
  other had run 212 seconds and read 2.0 GB when it was measured
  (`docs/process/SHELL_COMMAND_CHECKED_FIRST/measurements/2026-12-24/word-origin/results.md`).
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

## Where the code and the text disagreed at the close-out (524 T58, drift run 1)

- **Weighed**: process-drift found further faults in `commit_dash_m`, `coauthor_address`, `message_moved`, `cut_conflict`,
  `heredoc_prompt`, `sed_address` and `whole_history`; `why.md` lists them at its end. Bring the code to the text, or the text to
  the code.
- **Taken**: the rules stand as the card states them (`commit_dash_m`, `coauthor_address`, `message_moved`, `cut_conflict`,
  `heredoc_prompt`, `sed_address`, `whole_history`); the code is to follow, filed as 526 T05 and 527 T22 to T25.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, as `if ok; then git commit -m "a "b" c"; fi` commits a mangled message; a wrong write passes, as `(git commit -m "say "hi" now")` commits a message nobody wrote; a wrong write passes, as `for f in a b; do sed -i "${n}s/$/ x/" $f; done` with `n` empty edits every line; a wrong write passes, a commit with a foreign co-author address by any of these forms; a wrong write passes, a correct commit rewritten into one that fails on a path or, where its subject names files, commits those with the wrong message; a wrong write passes, a foreign co-author address in a message file commits unread; a wrong write passes, as `if ok; then git merge x | tail -3; fi` hides the conflict and the work goes on over it; that rare form of the whole-history search runs for minutes and slows every session; such a command can still stop on the permission prompt and be denied after 120 s.
- **Reopens**: a commit inside an `if`, a loop or a group is shown to reach git with its message intact where the same commit at top level is mangled (526 T05); an inner double quote in a `-m` after `then` or `(` is found to make bash fail the parse, so no wrong message could be committed from there (526 T05); `sed -i` run in a loop or behind `nice` with an empty address variable is shown to leave the file's other lines unedited (526 T05); a trailer in a message given by `-aF`, or by a heredoc with words after its opener, is shown never to reach the commit git records (527 T22); bash is shown to begin a heredoc's body at a backslash-continued newline, so the moved subject stays in the message (527 T22); a count of real commits shows that none written in plain words alone carries a second `-m` or a message file with a co-author trailer (527 T22); a conflicted merge piped to `tail` inside an `if` or a loop is shown to stop the script or still print its CONFLICT lines (527 T23); git is found to refuse a `--config-env` whose value is the next word, so no `git log -S` could run behind one (527 T24); Claude Code is seen to run a `$$(` body under a hyphenated or dotted delimiter beside a comment or an `rm` without asking a permission (527 T25).

## Where the code and the text disagreed at the close-out (524 T58, drift run 2)

- **Weighed**: process-drift found further faults in `commit_dash_m`, `coauthor_address`, `message_moved` and `sed_address`;
  `why.md` lists them at its end. Bring the code to the text, or the text to the code.
- **Taken**: the rules stand as the card states them (`commit_dash_m`, `coauthor_address`, `message_moved`, `sed_address`); the code
  is to follow, filed as 527 T26 and T27.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, a commit or a `sed -i` written over continued lines goes unjudged; a wrong write passes, a foreign co-author address in a commit that follows `&& \`; a wrong write passes, the mangled message is committed; a correct commit is rewritten into one with an empty message, which git refuses, and after `;` the later command runs with the commit message in its text; a wrong write passes, either form with `n` empty edits every line.
- **Reopens**: a commit on the line after `&& \` is shown to reach the word splitter already joined to one line, so `commit_dash_m`, `coauthor_address` and `sed_address` judge it as they do a one-line command (527 T26); a foreign co-author trailer in a commit written after `&& \` is shown to be refused under `coauthor_address` (527 T26); an inner double quote in a `-m` on the line after `&& \` is shown to be refused under `commit_dash_m`, or to reach git with its quotes intact (527 T26); bash is shown to read a pending heredoc's body at a newline inside a later double-quoted string, so the moved message still reaches git whole (527 T26); sed is shown to refuse, or to leave the file unchanged for, a script given on a continued line or glued to `--expression=` when its address variable is empty (527 T27).

## Where the code and the text disagreed at the close-out (524 T58, drift run 3)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `shell_check_hooks.rs` (527 T29): new, beside what 526 T05 and 527 T26 file: `HEREDOC_BODY` takes a delimiter of `\w+` alone, so `messages` reads no body under `git commit -F - <<'END-MSG'` or `<<\EOF`. `coauthor_problem` in `shell_check_hooks.rs` (527 T29): new, beside what 527 T22 and 527 T26 file: `CO_AUTHOR` wants a `:` after the key, but git's `--trailer` also takes `=`, so `git commit --trailer "Co-authored-by=X <x@example.com>"` is not judged. `commit_dash_m_problem` in `shell_check_hooks.rs` (527 T29): new, beside what 526 T05, 527 T22 and 527 T26 file: only the `-m` word's own pieces are counted, so an inner quote around a phrase with a space is missed. `commit_dash_m_rewrite` in `shell_check_hooks.rs` (527 T29): known: `out[first?..].find('\n')` puts the body after the first newline even where a backslash continues the line or the newline is inside a later quoted string. `sed_address.rs` (527 T30): new, beside what 526 T05 and 527 T27 file: `runs_sed` steps past the word `env`, `xargs` or `sudo` but not past its options.
- **Taken**: the text stands, decided before the conversion ("by any route (`-m`, `-F -`, `-F <file>`, `--trailer`)"; "a co-author trailer addressed to anything but `noreply@anthropic.com`, by any route (`-m`, `-F -`, `-F <file>`, `--trailer`)"; "a `git commit -m` carrying a double quote, a newline or a second `-m`, because the broken form parses cleanly into the wrong message"; "Where the message is unambiguous and the result passes every rule, the command is rewritten into a quoted `-F -` heredoc"; "a `sed -i` whose script opens on a variable that may be empty, which would then edit every line of the file"), and the code is to follow, filed as 527 T29, 527 T30.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, a foreign co-author address in a message under such a delimiter is committed; a wrong write passes, git writes the foreign address as an ordinary `Co-authored-by:` trailer; a wrong write passes, the cut message is committed where the stray word matches a path, and otherwise the command runs only to fail on the pathspec; a wrong write passes, the moved message loses its subject to the command or is left empty; a wrong write passes, with `n` empty every line of every file `xargs` hands over is edited.
- **Reopens**: a foreign co-author trailer in a `-F -` body under `<<'END-MSG'` is shown to be refused under `coauthor_address` (527 T29); git is shown to write no co-author trailer for a `--trailer` value that joins `Co-authored-by` to its name with `=` (527 T29); a `-m` message whose inner double quotes enclose two or more words is shown to be refused under `commit_dash_m` (527 T29); bash is shown to start a pending heredoc's body at a backslash-continued newline or at one inside a later quoted string, so the moved message reaches git whole (527 T29); a `sed -i "${n}d"` run through `xargs -0` or `sudo -u <user>` is shown to be refused under `sed_address` (527 T30).

## 2026-12-25: a `sed -i` script glued to its option is read (527 T27)

- **Weighed**: `sed -i -e${n}d` and `sed -i --expression=${n}d` passed `sed_address`, since the code read a script glued to `-e` as it
  read a file's name glued to `-f`.
- **Taken**: `sed_address` holds a glued script as it holds one in the next word; the file's name after `-f`
  is still not judged.
- **Rejected**: no other option was weighed.
- **Reopens**: a glued script refused though its variable could not be empty.

## 2026-12-25: a `sed -i` behind a wrapper with options is read (527 T30)

- **Weighed**: `xargs -0 sed -i ${n}d` and `sudo -u x sed -i ${n}d f` passed `sed_address`, since the code stepped past the wrapper's
  name but stopped at its options. A list of options kept by `sed_address` itself, against the reader of wrappers the guards share.
- **Taken**: `sed_address` finds its `sed` by the shared reader, so it reads past the options of `env`, `xargs` and `sudo`, and past the
  other wrappers that reader knows (`timeout`, `nice`, `command`, `flock` and the rest).
- **Rejected**: a list of its own: a second copy to keep in step with the shared one.
- **Reopens**: a wrapper the shared reader does not know is shown to run a `sed -i` whose variable came back empty.

## 2026-12-25: a command over continued lines is read as bash reads it (527 T26)

- **Weighed**: how the rules read a backslash-newline, which bash drops. It was kept as a letter of the next word, so a commit or a
  `sed -i` after `&& \` went unjudged.
- **Taken**: the text stands and the code follows it: a backslash-newline is dropped and a comment is no word, for `commit_dash_m` and
  `sed_address`; `message_moved` moves a message written on the line after its `-m \` too.
- **Rejected**: dropping the backslash-newline alone: one that ends a comment joins nothing in bash, so the command on the next line
  would be read as part of the comment.
- **Reopens**: a commit or a `sed -i` over several lines found judged otherwise than the same one on a single line.

## 2026-12-25: a message is read as the shell and git read it (527 T29)

- **Weighed**: three routes by which a wrong message passed: a heredoc under a delimiter that is no plain word (`<<'END-MSG'`,
  `<<EOF.1`), `--trailer "Co-authored-by=<name> <address>"`, which git writes as a `Co-authored-by: ` line, and
  `-m "the "big one" fix"`, whose first word holds one quoted piece.
- **Taken**: the text stands and the code follows it: a delimiter is any word, for `coauthor_address`, `heredoc_prompt` and
  `executing_backtick`; a `--trailer` value is split at its first `=` or `:`; `commit_dash_m` also refuses a message that opens on a
  quote and runs on in bare text after it closes.
- **Rejected**: an exception for a variable after the quote (`-m "fix "$n`): `"fix "$n"."` is refused already, and `"fix $n"` says the
  same and passes.
- **Reopens**: a right message refused for the text after its closing quote.

## 2026-12-25: its escapes and false refusals reopen it by a share, not at one (S1732)

- **Weighed**: any one escape or false refusal, as the trigger stood, or a share of the last landed tasks, as `task_share_thresholds`
  (`docs/process/process-format.md`) asks. One case says nothing of how the decision works.
- **Taken**: more than 10 of the last 500 landed tasks.
- **Rejected**: 10%, the line most decisions with an escape have: 50 in 500, some eight times the 6 measured, before it
  showed anything.
- **Measurements**: by the method of `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1719-escape-triggers/`.
  - 6 escapes in the seven days to 2026-12-25T22:00Z over 1,510 landed tasks, all 6 in the newest 500. Of the guard's refusals
    that week none was read for whether the command was right.
- **Reopens**: a reading of the refusals that finds the wrong ones alone past the line.

## 2026-12-26: a command behind the script's own words is read (S1414)

- **Weighed**: a further attempt after 451 T453, 527 T22, T26 and T30, not enough because each mended the one form it was shown.
  `if a; then git commit -m "one" -m "two"; fi` and `(sed -i ${n}d f)` passed `commit_dash_m` and `sed_address`, which took
  `then` or `(sed` for the command.
- **Taken**: the text stands and the code follows it: both rules read past `if`, `then`, `else`, `do`, `{`, `!` and the like, a `(`, a
  function's `f()` and a `case` with its pattern; `message_moved` moves a message found there too, where that is exact.
- **Rejected**: ending a command at each `(` as at a `;`: it would cut a `$(...)` in two, and `sed_address` reads that whole.
- **Reopens**: a commit or a `sed -i` inside a compound command found judged otherwise than the same one alone.

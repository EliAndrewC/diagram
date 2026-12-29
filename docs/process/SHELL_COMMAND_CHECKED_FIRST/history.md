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

## 2026-12-28: `$$(` is refused wherever it stands (S2007)

- **Weighed**: a further attempt after 497 T83, whose rule was too loose: it read quoted heredocs alone. From 2026-12-24 to 12-26 five
  commands that held `$$(` outside one waited 120 s and were denied, a read-only `grep` among them. Which part raises the prompt was
  tried on 2026-12-28 in Claude Code 2.1.358 with one-line commands: the text itself, in either quotes, in a comment and in an
  unquoted heredoc, once the command also holds a comment, an assignment, an `rm` or a pipe into `cut`. Alone, or with `$HOME`, a
  `cd` or `2>/dev/null`, it ran. `\$\$(` and `$$''(` ran beside all but the `rm`, which was not tried.
- **Taken**: `heredoc_prompt` refuses the text anywhere and names the two spellings that run, for a read needs no file written. It
  keeps its name, which the records cite.
- **Rejected**: only the pairs seen to prompt, as in 497 T83: the list is not published, and `cut` was not on that entry's.
- **Rejected**: rewriting the command into a spelling that runs: which one is right depends on the quotes and on the program that
  reads the text, and a wrong one changes what is searched or written.
- **Measurements**: of the transcripts written in the nine days to 2026-12-28, by a script over each Bash call and its result: caught 5 of 5
  prompts raised outside a quoted heredoc. In the 57 sessions with a denied prompt 6,031 other calls ran, and it would have stopped
  none, the trials of 497 T83 and of this task left out.
- **Reopens**: a prompt raised beside `\$\$(` or `$$''(`, or a Claude Code version that no longer asks.

## 2026-12-28: the refusal of a whole-container search names the places the searches looked for (S2043)

- **Weighed**: `whole_disk` fired 240 times from 2026-12-24 to 2026-12-28 10:36Z, 80 of 175 sessions more than once. Its message named a test
  program's folder alone; by what the 240 looked for, sorted by a script from their commands: 72 a log or state file, 53 a tool's
  build, 48 no one kind, 36 a test program, 15 an archived source, 14 a workflow's output by its id, 2 a `pkill`.
- **Taken**: the refusal names a place for each kind, and `docs/instructions/builder/common.md` tells a builder the two
  most sought, logs and builds, before it searches: builders' trees sent most of the 240, and a message comes after the refused call.
- **Rejected**: a hint picked by the name sought: a name read wrongly would send the search to the wrong folder.
- **Rejected**: running the search over the known folders in its place: the answer would look like one for the whole disk.
- **Reopens**: the firings still over ten a day at the looks, or most of them for a kind of file the refusal does not name.

## 2026-12-29: the other forms that stop on a permission prompt are refused (S1047)

- **Weighed**: a further attempt after 497 T83 and S2007, not enough because their rule held `$$(` alone. Of 65 Bash calls denied after a prompt from 2026-12-19 to 12-28,
  read from the transcripts, 34 did not hold it. About 200 commands were given to
  bypass sessions of Claude Code 2.1.358 to find what raises the prompt: `measurements/2026-12-29/permission-prompts/`.
- **Taken**: `heredoc_prompt` refuses `$${` and `$$[` as it does `$$(`, and two forms that prompt alone, a `{` in an expansion's
  default and a `$` that ends a continued line. `rm_prompt` is new: an `rm` whose target could be `/*` or a whole folder. Each refusal names a spelling that
  ran in the trials.
- **Rejected**: following a variable's value, as Claude Code does, to pass `S=/tmp/x; rm -f $S/*`: whether it does depends on the `cd`s and
  loops around, and `${S:?}` is right everywhere.
- **Rejected**: the setting that lets such an `rm` run without a prompt: it would take away the care with the wait.
- **Rejected**: a rule for each of the 10 denied calls left: each is a form seen once, as a subshell or a loop inside `$(...)`; an `rm` of one
  quoted `"$(cat f)"` was refused at first, but `rm "$(ls -t a/* | head -1)"` runs.
- **Measurements**: the new rules asked of the 22,263 calls that hold `rm`, a doubled dollar or a like form, of the 324,346 Bash calls in the transcripts: caught 24 of
  the 34 denied that hold no `$$(`; stopped 6 of 20,289 that ran.
- **Reopens**: a prompt raised by a spelling a refusal names, a form of the 10 seen again, or a Claude Code version that no longer asks.

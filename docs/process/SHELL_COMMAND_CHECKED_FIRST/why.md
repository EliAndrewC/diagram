A command that fails costs the command, a model turn reading the failure and a second attempt. One that parses into the wrong thing
costs more, since nothing says it went wrong. Both can be read from the command's text, so the check stands before the run. It
reads the text alone: no rule judges what a variable holds.

**`parse`.** The Bash tool runs a command a line at a time, so `shopt -s extglob` on one line lets the next use `!(x)`; plain
`bash -n` reads the whole text first and refuses that, a command that works. `-O extglob` is there for that case. On the 238
commands of a real session the parse refused 2, both of which had failed when run, and none that worked; the guard's suite replays
them. The escape is for a command the tool's shell runs though `bash -O extglob -n` refuses it; none of the 238 was one. `parse`
stands first; the order of the rules after it is unexplained. A parse that takes past `PARSE_LIMIT` (10 s, a GUESS) refuses
nothing. A command of plain words (letters, digits and `/._-=:+,@%`, no script word first) is not parsed: it has nothing to parse,
and starting `bash` would cost time on every such call.

**`executing_backtick`.** The span is valid syntax, so no parse sees it, and what it runs is a code span written into prose. It
stops at the spans bash would run: one in single quotes, in `$'...'`, in a quoted heredoc's body, escaped, or after an unquoted `#`
runs nothing and passes. The escape is for a span that is meant to run and cannot be written `$(...)`.

**`commit_dash_m`.** An inner double quote closes the message early and the command still parses, into a message nobody wrote and
paths nobody named. A single `-m` of one line, in one quoted piece and with no double quote, cannot go wrong so, and passes; why
a message of several pieces is held is unexplained. Other git commands are not judged, the harm on record being a commit's. A
commit behind a wrapper, a path or git's own options is a commit all the same: `git -C <dir>` is the project's usual form. One in
a string given to another shell (`bash -c '...'`) is not judged. The escape is for a message that is right though it holds such a quote.

**`message_moved`.** Most of what `commit_dash_m` refused was never ambiguous: a newline in one cleanly quoted message, or several
messages, and so can be moved exactly. A message is moved only where the commit stays the same: one
commit in the command, no heredoc in it, each message one quoted piece with nothing the shell would expand, and a new command that
breaks no rule. Anything else stays refused, since moving a misquoted message would keep the wrong one. It needs no escape.

**`coauthor_address`.** A placeholder address reached main through a shell fallback nobody meant to run, in a history that is never
rewritten. The address is judged and not the name, which carries the model and changes; the key is read in any case, as git reads
it. A message file of `MESSAGE_FILE_BYTES` (200,000 bytes, a GUESS) or more is not read; why it is bounded is not recorded. A
commit in a string given to another shell (`bash -c '...'`) is not judged. The escape is for a commit that truly has another author.

**`cut_conflict`.** The cut can drop the `CONFLICT` lines, and a pipe's exit status is its last command's, so a failed merge reads as
a success and the work goes on over it. A pipe through other stages, or out of a subshell, a brace group, a loop or an `if`, hides the
same lines and is read too. It stops where no conflict can be hidden: `--abort` and `--quit` merge nothing, `--ff-only` leaves no
conflict, an output sent to a file keeps every line, and the check after the merge lists what the pipe hid. Only `head`, `tail` and `grep`
(`egrep` and `fgrep` with it) count as cutting, the three its request named. The escape is for a merge whose conflict does not
matter, as one made to be thrown away.

**`heredoc_prompt`.** Claude Code asks a permission for such a command when it also holds a comment, an assignment, an `rm`, a
`sed -i` or a pipe into `cut`, even where permissions are bypassed; no one answers, and the call is denied after 120 s, the wait of
the hook that denies it. The whole form is refused, since the program's own list of what it asks for is not published. The text
itself raises the prompt, wherever it stands, so the rule reads no quoting; its name is from the time it read heredocs alone. It stops
at `$$(`, `$${` and `$$[`: `$(`, a bare `$$`, `\$\$(` and `$$''(` ran with no prompt when tried, and the last two are the ways out. The refusal does not name the escape, since a comment is one of the things that raise the prompt.
A `{` in an expansion's default and a `$` at the end of a continued line raise it alone, but not in a heredoc's body, so for those two the
bodies are not read.

**`rm_prompt`.** Claude Code asks before an `rm` that could reach `/` or empty a folder nobody named, were a variable empty or a `cd` gone
wrong, and asks even where permissions are bypassed. The care is right; what is wrong is that no one is there to answer, so the call waits
120 s and is lost. `${v:?}` stops the command on an empty variable and runs unasked, so the refusal asks for the safer command and not for
a way round. It stops at the forms seen to prompt: `$S/a.txt`, `$S/x*` and `*.txt` ran. Where Claude Code can tell
the variable's value it lets `$S/*` through, and the rule refuses it all the same, since a `cd` or a loop beside it is enough to
bring the prompt back. The refusal does not name the escape: past it the command would stop on the prompt.

**`sed_address`.** An empty variable leaves no address, so `sed` edits every line, and the damage reads like each line's own text. It
stops at a script that opens on `$n`, `${n}` or `$(...)` with an edit in place: `${n:?}` stops the command, `${n:-1}` and
`$((...))` are never empty, a script in single quotes holds no shell variable, and `sed` without `-i` changes no file. The
escape is for a variable that holds a whole script, or is known not to be empty.

**`whole_disk`.** Such a walk reads the metadata of every file, so the kernel drops the running sessions' programs from memory to
hold it, and every session slows. The refusal prints where the things stand that the walks looked
for: logs and state files, tools' builds, test programs, tasks' outputs, archived sources. A depth
of 2 (`SHALLOW`, a GUESS) reads little and passes; `du -d 1` does not, since that shortens what it prints and not what it reads. A
`pkill -f` of a `find` is held here because a session's shell runs `find` as `bfs`: the pattern matches nothing and the walk goes
on. An `rg` that names no place after a `cd /` passes, since it may be reading a pipe. The escape is for a file that may be
anywhere.

**`whole_history`.** Such a search compares every file of every commit, minutes of reading from the disk every session shares, and up to
nine builders ask such questions at once. `make word-origin` answers in seconds, since it asks only the files that hold the word. It
runs one search at a time over all the trees: each is ended after 60 s (`LIMIT_S`) and waits up to 50 s for the one before it
(`WAIT_S`), both GUESSES, so that the two end inside the 120 s a Bash call is given. Where the wait runs out, it fails without
searching and says that another search is still running; the caller asks again in a minute. The rule stops at `-S` and `-G`:
`--grep` reads the commits' messages alone, 0.6 s over the whole history, and a path narrows what is read. A tree whose `Makefile`
lacks the target, and another repository, passes, since the refusal would name a command that is not there. The escape is for a
search that wants every commit that touched the word, or a pattern, which `word-origin` does not read.

**`escape`.** One token passes every rule; why there is not one for each is unexplained. What counts as a reason is
`docs/process/GUARD_ESCAPE_STATES_REASON/`'s.

Every session and builder of the project runs in one container, whose process 1 starts a `sleep infinity` and ends when it does. A
signal to process 1's children therefore ends all the work in progress at once, and nothing inside the container can bring it back.

`one_target` reads `-P`, `-g` and `-s` as well as `kill`'s own targets, because each reaches that sleep.

`carried_kill` exists because piping a search to `xargs kill` is an ordinary way to kill by name, and the command holds all that is
needed to judge it. What it does not hold is not judged: a script's file, or a pid cut out of `ps` output.

`keep_alive` reads `/proc` because whether a name or a pid reaches the sleep depends on what is running, not on the command's words. It
does not judge an option that narrows by user or age, so it refuses some kills that would have missed the sleep: a kill by one's own
pid is always open instead, and a wrong pass ends every session.

`fallback_target` exists because nobody means to write the dangerous target: it comes from a fallback meant to give the command
some argument when a search finds nothing. The empty case is the one the author did not try, so the guard judges what the target can
be, not what it is likely to be. For the same reason a name holds every value the command gives it, so a counter that starts at 1 and
is later given a pid is refused too; another name for the pid passes.

`no_escape` holds because no work of a session's is done by signaling process 1, so a reason given could only be a mistaken one.

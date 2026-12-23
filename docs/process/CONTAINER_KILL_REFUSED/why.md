Every session and builder of the project runs in one container, whose process 1 starts a `sleep infinity` and ends when it does. A
signal to process 1's children therefore ends all the work in progress at once, and nothing inside the container can bring it back.

`one_target` reads `-P`, `-g` and `-s` as well as `kill`'s own targets, because each reaches that sleep. It does not see a kill that
another shell runs from a string (`sh -c '...'`), or a target that a pipe feeds to `xargs` or `read`: no source gives such a use.

`fallback_target` exists because nobody means to write the dangerous target: it comes from a fallback meant to give the command
some argument when a search finds nothing. The empty case is the one the author did not try, so the guard judges what the target can
be, not what it is likely to be. For the same reason a name holds every value the command gives it, so a counter that starts at 1 and
is later given a pid is refused too; another name for the pid passes.

`no_escape` holds because no work of a session's is done by signaling process 1, so a reason given could only be a mistaken one.

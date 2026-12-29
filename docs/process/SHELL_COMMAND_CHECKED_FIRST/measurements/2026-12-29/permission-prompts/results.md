# Which commands make Claude Code ask permission in a bypass session? (2026-12-29)

A session nobody watches loses 120 s and the call each time. Asked by S1047 of Claude Code 2.1.358.

## The answer

| what the command holds | denied calls, 2026-12-19 to 12-28 | what ran in its place |
|---|---|---|
| a doubled dollar before `(` | 31 | split or escaped (S2007) |
| a doubled dollar before `{` or `[` | 5 | the same two spellings |
| a `{` in an expansion's default, `${n:-{}}` | 2 | `[ -n "$n" ] \|\| n='{}'` |
| a `$` that ends a continued line | 1 | one line |
| an `rm` whose target could be a whole folder | 16 | `${v:?}/...`, or the full path |
| other, each once | 10 | not sought |

## How it was got

- `corpus.py` reads every transcript under `~/.claude/projects` for Bash calls and their results: 324,346 calls, 65 of them denied by the
  prompt's time limit. It keeps the 22,263 that hold an `rm`, a doubled dollar or a like form.
- `probe.py` gives commands to a `claude -p` session in bypass mode whose prompts are denied at once, and prints which were. `tried.txt` holds
  the short ones with their answers. Those that open on `exit 0` in the script's input did nothing when they ran; the checker reads the
  whole text all the same.
- The guard's own functions, called from a throwaway test over the 22,263: 24 of the 34 denied without a doubled dollar before `(` are
  caught (two of the 34 hold no form kept, so no rule reads them), and 6 of the 20,289 that ran would have been stopped.

## Its limits

A small model copied the commands, and a copy that differed by a character was left out. The checker's list is not published, so another
version may ask for more or for less.

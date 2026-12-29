# The assert messages the format step refused, by what they hold (2026-12-28, S2700)

`python3 -I count.py 2026-12-25T22:00 2026-12-28T22:30`, over the transcripts of the machine it ran on:

| what was refused | count |
|---|---|
| runs | 173 |
| runs whose every message is words alone | 11 |
| runs whose every message is words alone or an `assert!`'s | 158 |
| messages | 255 |
| of them words alone | 11 |
| a value in an `assert!` | 229 |
| a value in an `assert_eq!` or `assert_ne!` | 15 |

So moving a message of words alone spares 6% of these runs. Binding an `assert!`'s condition to a local by tool would reach most of the rest.

Bounds: a message is one session's, file's and wording's; a refusal read again from a log counts again as a run. A message is judged by its first
line, as the refusal prints it, so one that goes on to a second line counts as holding a value.

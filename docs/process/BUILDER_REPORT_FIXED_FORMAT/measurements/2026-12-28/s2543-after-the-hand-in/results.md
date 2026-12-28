# S2543, S2539: the report's text round a builder's hand-in

Measured 2026-12-28 by `after.py 2026-12-28T03:00:42Z 2026-12-28T22:00:00Z` over the pool trees' transcripts of fix builders.

| | builders |
|---|---:|
| ran a hand-in | 360 |
| text in a call beside the hand-in's | 7 |
| text in the hand-in's own command | 258 |
| sent the text again after a refused hand-in | 16 (4.4%) |
| last hand-in went through | 325 |
| wrote the commit into the report afterwards | 145 (45%) |

- **What refused them.** The context cap's band refused 19 calls that held a hand-in: 9 for the `cp` of the report that the form asks for, 2 for
  `[`, 2 for `git log`, 6 for other programs. The rest were refused by `make builder-done` or another guard.
- **The turns after the last hand-in**: 2.97 a builder (`make builder-turns SINCE=2026-12-28T12:00:00Z`, 194 builders); a report written or
  edited is 0.68 of a turn, the headline 1.06, a wait or a log read 0.48.
- **The bound**: a text is known by its `STATE:` and `FOR THE SESSION:` fields, a commit by ten hexadecimal digits. A text sent again because
  the work had changed counts as sent again. A transcript swept away is not in it.

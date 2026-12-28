# `Built here:` lines refused because the named task's section was "filled in" (S2576, 2026-12-28)

`python3 -I past.py` lists each such refusal in the transcripts, by task. Each task's open file was then held against the commit that added it
(`git log --diff-filter=A`), the header and folded notes aside.

| task refused | first refused | what its section was | passes now |
|---|---|---|---|
| S1724 | 2026-12-25 | no open file of its own in the history | not known, counted no |
| S1742 | 2026-12-25 | no open file of its own in the history | not known, counted no |
| S1899 | 2026-12-27 | the text it was filed with | yes |
| S1919 | 2026-12-28 | the text it was filed with | yes |
| S2018 | 2026-12-28 | filed as the bare template, so written in since | no |
| S2058 | 2026-12-28 | the text it was filed with | yes |
| S1637 | 2026-12-28 | the text it was filed with | yes |
| S2542 | 2026-12-28 | the finding of the watchdog's look | yes |

Caught 5 of 8. What a builder had changed in its own tree before the refusal is not seen here. Stopped 0 of the 33 standalone tasks closed with a
`built-inside:` line: the change only lets more pass.

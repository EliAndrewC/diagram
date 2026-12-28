# Why make builder-checks stops before it compiles (2026-12-27, S2221)

`python3 -I reds.py 2026-12-26T17:00 2026-12-28T03:00`, over the builders' transcripts:

| what refused | runs | sessions |
|---|---|---|
| any check that compiles nothing | 182 of 2,131 | not counted |
| a test naming no rule | 75 | 64 of 387 |
| an assert's message on a line of its own | 33 | 28 |
| a rule in full in its own decision's files | 30 | 26 |
| a file over its size | 15 | 15 |

A run may have several causes, and one whose output the builder cut may show none. In the last 24 of those hours: 49 of 509 runs, 28 of them (21 of
113 sessions) for a test naming no rule and 1 for a rule in full. Many of the earlier 29 were on lines of `looks.jsonl`, which `make process-looks` has since
written bare itself.

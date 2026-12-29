# The refusals left after S2541, asked again (S2766, 2026-12-29)

S2541's `refusals.py`, run again, lists 122 refused commands of 585 fix builders' transcripts; its `replay.py` asked each guard. `develop`'s guard
(cc8512a963) still refuses 24 as a guard write; the changed guard refuses 9 (two more stop on another rule). Of the 9, five write a held file
(`.claude/settings.json`, a Makefile piece in a clone, the launcher scripts, `.settings/project/guards.toml`) and four write none: two runs of a script
that hands a guard file's name to a program, a heredoc inside a `printf` string, and a path joined onto `/`.

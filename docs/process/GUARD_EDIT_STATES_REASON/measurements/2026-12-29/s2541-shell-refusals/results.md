# What builders were still refused as a guard file written from a shell (S2541, 2026-12-29)

Every fix builder started from 2026-12-28T02:58:23Z, S2220's landing, to 2026-12-29T03:07Z: 119 refused commands of 94 tasks. `make builder-turns
SINCE=2026-12-28T02:58:23Z` gives 0.25 a builder over 463 builders (0.38 before S2220). `refusals.py` lists the commands from the transcripts, and `replay.py
<guard> <list>` asks a built guard of each again.

| the guard asked | refused as a guard write | freed |
|---|---|---|
| with the Makefile and `scripts/make/*.mk` free in a builder's tree | 40 | 78 |
| and a `sed -i` read to the end of its own command | 23 | 95 |

One of the 119 is refused now by another rule. 83 of the 119 name `scripts/make/` or the Makefile. The 17 freed by the second step ran `sed -i` on
an ordinary file or a builder's own source, and named a guard file on a later line, often only to read it. The 23 left are 0.05 a builder: writes of
a hook entry, places the guard cannot resolve (`cd $D`), and Python programs whose long texts are read as paths.

Of the 3,158 different commands of every session in the same time that name a Makefile or a `.mk` file, the reading of recipe comments
(`RECIPE_COMMENT_NEVER_RUNS.shell_write_read`) refuses none; 171 of them hold a `: "`.

# `.clones` deleted in `/diagram`

Load this file when: T53 has just landed in `/diagram`, or `.clones/` is still found there.

`/diagram/.clones/` is ignored by git, so no landing removes it. On 2026-12-26 it held the old session claim map
(`.session-clones/`), a sealed copy of the research claims sheet with its lock, `.sync.lock` and three `.render-sync.*` files, all four
last written on or before 2026-12-06, when 476 T56 moved their writer (`scripts/sync-with-main.sh`) to `.worktrees/`. T53's code writes
the claim map at `.tooling/session-claims/` and reads the old one only for a session with no claim there.

The coordinating session runs each part in `/diagram`, one bash call a part, and keeps what it printed at the end of this file. A part
whose last line does not begin `OK`, or whose listing is not as part 3 says, stops there.

## 1. Every guard writes the new map

First `L7R_SUITE_BUILD=own make guard-messages SUITE=clone-sync-hooks` is run again on the landed tools: its case "the claim map answers first" must
be green. Red there is a fault of T53, mended before anything below is run.

Run once the tools built from T53's landing are in use, and an edit has been made since:

```bash
( set -euo pipefail; cd /diagram; new=.tooling/session-claims; old=.clones/.session-clones
  [ -n "$(ls "$new")" ]
  first=$(find "$new" -type f -printf '%T@ %p\n' | sort -n | sed -n '1s/^[^ ]* //p')
  [ -z "$(find "$old" -type f -newer "$first")" ]
  echo "OK: the new map is written, and nothing in the old one since its first entry" )
```

A file in the old map newer than the new map's first entry means a tree still runs an older guard: wait for its builder to end and run
the part again.

## 2. The old claims carried over

A claim the new map lacks is copied, its time kept, so a session alive now keeps its tree. The notice files go
with them, so no notice is said twice.

```bash
( set -euo pipefail; cd /diagram
  cp -p --update=none .clones/.session-clones/* .tooling/session-claims/
  [ -z "$(comm -23 <(ls -A .clones/.session-clones | sort) <(ls -A .tooling/session-claims | sort))" ]
  git check-ignore -q .tooling/session-claims; echo "OK: every old entry stands in the new map" )
```

## 3. The sealed claims sheet is the copy its move left

`ls -lA /diagram/.clones` must show the old claims sheet read-only (`-r--r--r--`), dated 2026-12-02. Only `make research-claims-move` seals
a sheet, and it does so after it has compared the new copy byte for byte under the lock (463 T140 ran it: `migration.md` there records the sheet moved and "compared equal"), so every line it held went to
`.worktrees/`, where every claim since is written. The two are never compared or opened by hand: `LARGE_FILE_EDITED_BY_TOOL` allows the sheet's
targets alone. Were it writable, a claim could have been made there since the move: stop, and file a task for a target that compares them.

The same listing must show nothing else but `.session-clones`, the sheet's lock, `.sync.lock` and `.render-sync.log`, `.running` and
`.status`. Another entry is settled before the folder goes.

## 4. The rest has no writer

```bash
( set -euo pipefail; cd /diagram; f=(.clones/.sync.lock .clones/.render-sync.*)
  if fuser "${f[@]}" 2>/dev/null; then exit 1; fi
  [ -z "$(find "${f[@]}" -newermt 2026-12-07)" ]
  if git grep -nE '\.clones/\.(sync|render-sync)' -- scripts rust Makefile ':!*test*'; then exit 1; fi
  echo "OK: no writer and no holder" )
```

## 5. The folder goes

```bash
( set -euo pipefail; cd /diagram; rm -r .clones; [ ! -e .clones ]; echo "OK: deleted" )
```

Then S1896 takes out the `.clones/` line of `.gitignore` and the reading of the old map.

## What the runs printed

Run by the coordinating session on 2026-12-27 from 8:30 PM Eastern (S2198), this section's own edit being the one that wrote the first claim
to the new map. Part 1: its case is green, ten other cases of that suite red in its push and setup fixture (`main5`),
which touches no claim; then `OK`. Part 2: `OK`, 2,872 entries. Part 3: the sheet read-only, dated 2026-12-02, and no other entry.
Part 4: `OK: no writer and no holder`. Part 5: `OK: deleted`.

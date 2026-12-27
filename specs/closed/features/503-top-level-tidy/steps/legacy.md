# The frozen maps' renders, copied before their folder moves

Load this file when: T54 is about to be handed in, or has just landed in `/diagram`.

`legacy-hand-authored-pool/` holds 39 pictures and pages that git ignores (19 `.svg`, 19 `.png`, 1 `.html`, counted 2026-12-25) and that
nothing can draw again. When T54's link comes in at that path, git removes them and says nothing. The coordinating session runs both parts
in `/diagram`. Each part is one bash call; a part whose last line is not `OK` stops T54.

## 1. Before T54 is handed in

```bash
( set -euo pipefail; cd /diagram; keep=$PWD/.git/l7r-legacy-renders; mkdir "$keep"
  cd legacy-hand-authored-pool
  git ls-files -z -o -i --exclude-standard . > "$keep.list"
  xargs -0 sha256sum < "$keep.list" | sort -k2 > "$keep.sums"
  xargs -0 cp --parents -p -t "$keep" < "$keep.list"
  cd "$keep"; sha256sum --quiet --strict -c "$keep.sums"
  [ "$(wc -l < "$keep.sums")" = "$(find . -type f | wc -l)" ]
  [ "$(wc -l < "$keep.sums")" = 39 ]; echo "OK: 39 copied and matching" )
```

`mkdir` refuses where the folder stands already, so a second run cannot write over the copies. A count other than 39 means a render was
added or lost since 2026-12-25: find which before going on. Then `/diagram/.git/l7r-legacy-renders.sums` is copied into T54's tree as
`steps/legacy-sums.txt` beside this file, and T54 is handed in with it.

## 2. Once T54 stands in `/diagram`

```bash
( set -euo pipefail; cd /diagram; keep=$PWD/.git/l7r-legacy-renders
  [ -L legacy-hand-authored-pool ]; [ -d pool/legacy ]; [ ! -L pool/legacy ]
  cp -rp --update=none "$keep/." pool/legacy/
  cd pool/legacy; sha256sum --quiet --strict -c "$keep.sums"
  [ "$(git ls-files -o --exclude-standard . | wc -l)" = 0 ]
  [ "$(git ls-files -o -i --exclude-standard . | wc -l)" = 39 ]; echo "OK: 39 in place, matching and ignored" )
```

The copies in `/diagram/.git/` stay until T107 has landed.

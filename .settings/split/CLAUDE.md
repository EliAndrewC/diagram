# `.settings/split/` - which files are the factory's and which the map project's

Open it when `make split-count` shows a file unplaced or on the wrong side (F532). The factory is the tooling that files, builds, checks,
reviews and lands work. The project settings are what it reads to learn about the project it works on. All else is the map project's, the
research tools too.

- `sides.json` - each side's path patterns. One that ends in `/` fits all below that folder, any other a single file, and `*` stands for any
  characters inside one name. The longest pattern that fits a file places it; two as long that disagree leave it unplaced.
- `by-hand.json` - what no pattern should place, rows of `path` (a pattern too), `side` and `reason`. These come before the patterns.

A process decision is in neither list: the mark `"about": "maps"` in its own `ident.json` puts its folder on the map project's side, and one
without it is the factory's (`MAP_DECISIONS_MARKED_APART`). A row that places a decision's folder is refused.

An open or closed task's own file that no row or pattern places takes the side of most of the files its title and `touches` name, or where it names
none, of its `kind`. One on the wrong side gets a row in `by-hand.json`, `specs/*/standalone-tasks/S12.md`, which holds once it closes too.

Place a file by its main use, never by how many words of the other side it holds. A file that nobody has judged stays unplaced: give it no
side by a guess. A feature's folder is placed where the tags of its spec's `**Affects**:` line are all of one side:
an open one as `specs/*/features/<name>/`, so that it keeps its side when it closes.

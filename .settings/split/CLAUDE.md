# `.settings/split/` - which files are the factory's and which the map project's, and the words that tie them

Open it when `make split-count` shows a file unplaced or on the wrong side, or a tie that is none (F532). The factory is the tooling that files, builds, checks,
reviews and lands work. The project settings are what it reads to learn about the project it works on. All else is the map project's, the
research tools too.

- `sides.json` - each side's path patterns. One that ends in `/` fits all below that folder, any other a single file, and `*` stands for any
  characters inside one name. What a pattern with a `*` places is a tie only where the tree has a file or folder of that name: a made-up feature,
  `specs/open/features/301-x`, is none. The longest pattern that fits a file places it; two as long that disagree leave it unplaced.
- `by-hand.json` - what no pattern should place, rows of `path` (a pattern too), `side` and `reason`. These come before the patterns.
  A row with `"factory": "held"` or `"used"`, beside a `side` or in place of one, marks a file of the map project that names the factory's
  things (`TIES=candidates`): it holds the factory's own rules or code, or it only uses the factory and is no tie. A `held` file that names
  nothing of the factory's is listed there too, once, saying so.
  The rows that end in `/` mark whole folders `used`, `specs/` among them, whose tasks and plans hold no rule in force; a file that does hold the
  factory's rules or code gets a row of its own, `held`, which is longer and so wins. A map feature's folder takes a row here too, and a task or
  ruling in it that is the factory's one of its own. Judge a file of code by who calls it too: general code that the factory calls is `held`, or
  placed on the factory's side, though it names nothing of the factory's.
- `words.json` - the words that mean the map project's own, in small letters, under any heading. A phrase takes in a name in code too: `map data` is
  `map-data` and `MapData`. A word that programs use in their own sense, `map` or `pool`, stands only in phrases that can mean nothing else. Under
  `not` are phrases that hold a listed word in another sense, under `not files` the ends of paths that only look like the map project's:
  names that a test makes up, that any program writes or that git reads. Such a name after a folder of the map project is a tie still.
  Under `own names` are `l7r` and `diagram`, the names of this repository: every crate bears the one, so they are no ties, and `TIES=names` tells
  them apart. Under `root` is the folder it stands in, `/diagram`: any path written out from there is a tie of the kind `paths`.
<!-- PROCESS: MAP_DECISIONS_MARKED_APART.names_renamed_by_program -->
- `renaming.json` - for `make split-rename`, the move's renaming: the new name (`to`), the names that stay everywhere (`kept names`), the files it leaves
  (`kept files`), the folders and ends of paths that hold records (`records`), and how the lines of a record begin that a program reads to
  find a file of today, which are renamed (`record fields`). No row is needed for the name of a file that stays, kept wherever it is written, nor for the
  project's own packages: they stay, but for those at `rust/<folder>/<package>` that the launcher runs by the tooling's name and that folder.
  A text that the project's code writes and a file of the factory's reads, or the other way, does need one in `kept names`: it is renamed on one side alone else.
- `branches.json` - the repository's branches, by which `TIES=one-project` tells one written out in the factory's code. One that ends in `/` begins many
  names. Under `in full` are those whose bare name says other things too, told only as `refs/heads/main` or `origin/main`.
- `elsewhere.json` - names that the factory's code still spells though the thing stands in the map project, by kind (make targets, the gate's verbs,
  agents, settings, question lists). A test that holds a list of the factory's against its own tree lets these alone be missing, so it passes in the
  factory's repository by itself (`karo_project::testkit::elsewhere`). A name that the code no longer spells goes out of it.

`make builder-checks` refuses a tie of the kinds `dependencies`, `paths` and `words` that a change adds, and a new code file on no side (`check split-ties`), by
these lists as the tree has them. It has no escape: take the name from the project's settings, or put a wrong side or word right here, with its reason, in the same change.

What a file is built on needs no word: `TIES=dependencies` and `TIES=needs` follow each path in the Rust code to the file that defines what it
names, so a map module inside one of the factory's crates shows at each line that uses it. A line built on another crate of the other side
is told by the `Cargo.toml` alone, where that of its own crate names it.

A process decision is in neither list: the mark `"about": "maps"` in its own `ident.json` puts its folder on the map project's side, and one
without it is the factory's (`MAP_DECISIONS_MARKED_APART`). A row that places a decision's folder is refused.

An open or closed task's own file that no row or pattern places takes the side of most of the files its title and `touches` name, or where it names
none, of its `kind`. One on the wrong side gets a row in `by-hand.json`, `specs/*/standalone-tasks/S12.md`, which holds once it closes too.

<!-- PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind -->
Place a file by its main use, never by how many words of the other side it holds. Read each module of a crate, never the crate's name: the marks of the decisions it
cites first, then who calls it, since a map module may cite none and a general one a marked decision alone. A file that nobody has judged stays unplaced: give it no
side by a guess. A feature's folder is placed where the tags of its spec's `**Affects**:` line are all of one side:
an open one as `specs/*/features/<name>/`, so that it keeps its side when it closes.

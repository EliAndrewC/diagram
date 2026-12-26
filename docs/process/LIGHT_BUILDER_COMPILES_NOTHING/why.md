The number of builders at once is held down by the memory and processor time of Rust builds, and work on documents and comments runs
none. A builder kept to such work adds little load, but only while nothing can compile in its tree.

- `nothing_compiles_there`: three layers refuse, so that a command the first misreads still compiles nothing. The guard reads a
  builder's command before it runs and says what to do instead; the steps of `l7r-gate rust` refuse whatever asked them; and the
  wrapper `scripts/gates/l7r-gate.sh` runs a kept build, waits for one where none is, and refuses a drawing program, of which none is kept.
  - The targets it refuses are one list, `BUILDS`, held to the Makefile by a test, and the brief's tests hold what a light builder is
    told to run against the same list.
  - The format passes, and so do the steps that only read a change. A step that compiles nothing but is neither, such as `dead`, is
    refused with the rest; why it is not spared is unexplained, no source giving a reason.
  - Where the code falls short: the guard also refuses a command that compiles nothing but sets a variable to a path through the folder
    `rustc`, taking the path for the compiler. The fault is filed.
- `code_turned_back`: the light tree compiled nothing, so nobody has checked a change of code made there. The work is kept and the next
  tree starts with it, so that the Rust builder does not begin again.
  - The report's step does as much whatever STATE says, since all it can give away is its own builder's light tree and task. A tick or a
    release may undo a task about to be briefed again, so those wait for a STATE that says the builder is done.
  - A deletion can only break what still uses the thing deleted. The builder's reason and a search make that unlikely, and promotion, which
    compiles and tests everything, shows the rest: a red ejects the deletion and a builder mends it. Holding a Rust builder's tree for it
    costs more. Without a reason nobody has said why it should be safe, so it goes to a builder that compiles.
  - The hand-in searches for a deleted file by its path from the root and, for a Rust file, its `mod` line. It leaves out comments and
    documents, which run nothing. It cannot see a file named by a relative path, a function's callers or a setting's readers: for those
    the builder's own search, given in the reason, is all there is before promotion.
  - Every word and mark left is an old one in its order, since a deletion cuts within a line what it leaves behind there: an import, a call's
    argument, a word a test pins. An array's length may be made smaller. A line that keeps its words and loses a `!` or a sign says
    something else, so it is rewritten.
  - The `done` line of such a hand-in in the pool's log carries its reason, and one ejected adds a `deletion-red` line to the lane's
    log, so that the rule can be judged by the two counts.
  - A document is any `.md`; a data file (`.json`, `.jsonl`, `.txt`, `.tsv`, `.csv`, `.log`), a page (`.html`), or a command's
    kept output or a saved patch (`.out`, `.err`, `.patch`, `.diff`) under `docs/` or `specs/`; or a script under
    `docs/records/measurements/` or a decision's own `measurements/`. No crate compiles one in, and a test that reads one runs at the
    promotion. `docs/settings/` is left out, since it configures the tools, but for rows taken out of the citation baseline:
    a conversion's own step, `check process-idents --prune`, takes them out, and they are all it changes there.
  - A research data file is one of the works cited, the kept pages, the questions or the glossary's terms. Code finds these
    entries by reading their folder, so a move there changes nothing that compiles. A table or a frame that code opens by its name is no entry,
    though it lies in such a folder (`research/archive/gm-copies.json`, `research/sources/_front.html`): a move of one is code.
    A move needs no reason, since nothing is lost, but it is searched for as a deletion is; a log that tells of the old path does not count.
  - The search is made by folder where many files go, since git tries its patterns one after another on every line.
  - A comment is a Rust file's by its lexer, and a whole `#` line of a shell, Python, TOML or YAML file or a Makefile. A `#` line inside a
    string of several lines is taken for a comment too, a known gap.
  - `make builder-checks` reads a change by the same rule, so that a tree it passes is not turned back.
  - The work is read from the tree's recorded start, commits made by hand included. While a hand-in stands stopped on a conflict it is
    read from HEAD, and nothing is judged until the conflict is resolved.
  - `make builder-done ONTO_STAGING=1` is not judged, since it hands nothing in.
- `conversion_not_turned_back`: a fault in code that a conversion exposes is a task of its own, and the rest of the conversion is
  documents and comments, which the light builder can finish. Why one conversion decides for the whole bundle it is in is unexplained,
  no source giving a reason.

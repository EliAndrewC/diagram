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
  - A document is any `.md`; a data file (`.json`, `.jsonl`, `.txt`, `.tsv`, `.csv`, `.log`) under `docs/` or `specs/`; or a script under
    `docs/records/measurements/` or a decision's own `measurements/`. No crate compiles one in, and a test that reads one runs at the
    promotion. `docs/settings/` is left out, since it configures the tools, but for rows taken out of the citation baseline:
    a conversion's own step, `check process-idents --prune`, takes them out, and they are all it changes there.
  - A comment is a Rust file's by its lexer, and a whole `#` line of a shell, Python, TOML or YAML file or a Makefile. A `#` line inside a
    string of several lines is taken for a comment too, a known gap.
  - `make builder-checks` reads a change by the same rule, so that a tree it passes is not turned back.
  - The work is read from the tree's recorded start, commits made by hand included. While a hand-in stands stopped on a conflict it is
    read from HEAD, and nothing is judged until the conflict is resolved.
  - `make builder-done ONTO_STAGING=1` is not judged, since it hands nothing in.
- `conversion_not_turned_back`: a fault in code that a conversion exposes is a task of its own, and the rest of the conversion is
  documents and comments, which the light builder can finish. Why one conversion decides for the whole bundle it is in is unexplained,
  no source giving a reason.

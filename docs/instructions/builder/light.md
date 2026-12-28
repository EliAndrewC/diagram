# The rules of a builder in a light tree

Load this file when: your brief says `LIGHT TREE`; it stands beside your kind's own file.

<!-- PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there -->
<!-- PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back -->
<!-- PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.conversion_not_turned_back -->
A LIGHT TREE (497 T09; its directory is `light<N>`): nothing compiles there. Change documents and comments, the
research record too (pages, sources, glossary, tables, S1779), or delete code that is safely gone (an unused file, a settings line, an old script, a function nothing calls; with it what it leaves
behind, a `mod` line, an import, a call's argument, an array's length; no code added or rewritten), or move research data files byte for byte, checked by `make builder-checks CRATE=`. A deletion's MSG body carries `Deletion safe: <what goes> -
<why, and the search that showed nothing names it>`, on one line; promotion tests it. Where the task needs other code, run `make builder-done` as it stands: it keeps the work, frees
the tree and gives the task to a Rust builder; report `turned back`, nothing owed, and end; with no work to keep, or documents alone (the hand-in would take them as finished, S1802), run no hand-in: FOR THE SESSION is `RUNNER: a Rust builder takes it`, enough whatever STATE says (S1785); the runner keeps them for that builder. A process-decision conversion is never turned
back: file the code change with `make task-add`, take it out and hand in the rest.

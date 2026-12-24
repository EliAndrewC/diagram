Engine code draws every map, so a fault in it reaches all of them, and only the full gate shows it. The conditions stand
between engine code and `main`: a finished feature, and a green gate on the very content that lands.

- `route_by_delta`: running the full gate over documents buys nothing, so they go DIRECT. Work merged in from `main` was judged when it
  landed there, so only the push's own commits are read. A session choosing its own route could choose the free one, so the push's test
  seams, which can set a route, are read only in a tree with no `Makefile`, as the guard suites' fixtures are.
  The code falls short in one case, unless the git helper, not read for this, turns renames off: the delta is read with git's rename
  detection on, which lists a moved file by its new path alone, so a push whose only engine change moves a file out of the engine
  directories goes DIRECT.
- `engine_listed`: one list, which the route and the content key both read and a test holds the gate's stamp to, so that none of them
  disagrees on what engine code is. It holds the Rust sources and their `Cargo` files, the live maps' `.json`, `.svg` and
  `.notes.md`, the frozen maps' `.json`, and the building types: what the gate compiles, draws from or judges. It stops at what no
  drawing or sweep reads: tests outside the crates, the `Makefile`, the scripts, the page's own texts and styles, a frozen map's
  notes. A comment counts for the route because git's list of changed files is all it reads; the two green rules know better, keying
  a `.rs` file by its code without comments, so a comment edit alone turns no green stale.
- `undecided_refused`: the route is asked of `make ci-status ROUTE=1`. Where it fails to answer, engine code may be in the delta, and the
  free push would land it ungated. Run that command by hand to see why.
- `conflict_refused_first`: the last condition is judged on the merged content, and a conflict leaves none to judge.
- `feature_complete`: engine work is complicated enough to need a feature always, and half of one is not wanted on `main`. It stops at the
  gated route: other changes need no feature. The name comes from `SPECIFY_FEATURE`, else `.tooling/feature.json`; with neither, or
  with no such directory, the push is refused: name the feature the work belongs to. Which open task holds a landing is
  `LANDING_TAKES_FINISHED_WORK`'s to say, and what counts as a FAITHFUL verdict `SPEC_VERDICT_READ_ONCE`'s.
- `green_since_edit`: it stops the habit of failing the gate, editing and at once trying the long run again. Any green local target
  clears it, `make quick` too, since it asks only that something cheap passed first; `merged_engine_green` asks for the full run.
  An expedite is excused both: it runs the first-tier checks of the crates it touches itself, on the merged content before the push,
  in place of the earlier green run each rule asks for, and puts off only the full gate, which `merged_engine_green` asks for.
- `merged_engine_green`: a green run vouches for the content it tested and no other. It is keyed on engine content, not on the commit or
  the whole tree, so a document edited after the run, or landed on `main` meanwhile, costs no second one. Only `make done` counts, being
  the whole gate.
- `all_conditions_shown`: a session sees all it owes in one turn, not one refusal a run.

Most of a repeated run asks questions the change could not have altered. After a lane's fix, the wait falls on every change behind it in
the queue; in a builder, on the builder, many times a day.

- **`selected_by_change`: a session choosing what to skip skips what it hopes is fine.** The tool reads what each check depends on.
  A filter while iterating skips nothing, since its green stands for no crate.
- **`lint_fix_keeps_tests`: a lint fix breaking a test is rare**, and one that does is caught at the next landing. The GM took that
  risk in so many words. A line it leaves unrun can reach main the same way, accepted as unlikely.
- **`test_fix_keeps_untouched`: a fix to code can break its own crate**, so there it is run again. A crate built on the touched one may
  still break and reach main until the next gate; that was accepted too.
- **`other_red_keeps_nothing`: only the kinds in the table were judged**, and the table is a GUESS: no row has been measured.
- **`partial_rerun`: slow checks do not become quick by being asked twice.** Reach is followed through the crates built on a touched
  one, so it is safer than the class rule and keeps less. Both hold together, since reach alone would run more again after a lint fix
  than the class rule does.
- **`own_attempt_only`: a different batch or a moved main holds changes no check has seen.**
- **`no_green_kept`: this is the backstop the fix-up's rules lean on.**
- **`builder_runs_reached_tests`: a builder should wait for the tests its change can break.** Reach is read from names in the source,
  not from types, so it errs toward running more; where it cannot follow a change it gives up and runs the crate. It still misses a
  test that reaches the change only through a function passed by name, one called from a `static`, or a trait's function the language
  itself calls. So the green is no crate's green, and promotion runs each changed crate whole.
- **`filtered_green_kept`: chosen tests say nothing of the others.** Under the same words the answer is the same, and asking the
  compiler for a build only to learn that costs a wait for a place.
- **`whole_left_to_coverage`: the coverage run runs every one of those tests itself.** The plain run before it is only a quicker red, which
  the chosen tests have given. A coverage run leaves out tests outside the library, hence the limit to unit tests. The crate's green is
  kept only once the coverage is clean, so no path ends green with a test unrun.
- **`tree_readers_apart`: a moved file can change the answer of the tests that read it and of no other.** The list is held true by the
  refusal, since an unlisted reader would keep a green for a file it never read. The scan goes by lines and knows three ways of naming the
  tree: `CARGO_MANIFEST_DIR`, `top()` and `toplevel()`. A test that finds the tree in another way is not seen. In promotion the program
  they run on may be behind in a crate below. Its red is therefore no answer until the crate is built, and its green is kept for nothing:
  the landing's gate builds every crate.
- **`specs_pick_no_test`: the record of the work changes all day, and no test's answer rests on it.** Three crates declare that they read
  the whole tree, so each batch of task files alone compiled them. A declared read there is refused, since a kept green would stand over a
  file whose change runs nothing.
- **`fresh_red_drops_greens`: a kept green that a fresh run contradicts rests on something no key holds**, such as the state of the
  machine. Every green of the crate's tests goes, since one unseen input makes each of them doubtful. Where the red is the code's own,
  all that is lost is some runs of older code. No source gives a reason why a fresh red of another check drops nothing.

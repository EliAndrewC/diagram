Every change waits on tests, and nearly all their time went to a few that built a repository and drove it with real `git` and `make`. The
decisions they checked take microseconds once what `git` said is a value.

- `no_process_started`: each process costs milliseconds, and far more on a loaded machine; a repository made for one test starts dozens.
  - It covers the Rust tooling under `rust/`. The guards' shell suites run the built guard, since what they try is the program as it is
    called.
  - The files of a test's repository may be real files on disk: the code reads them as it always does, and a read starts nothing.
  - The git in memory answers where the tooling starts its programs (`karo_base`'s `spawn` and `tool`), so the code under test need not
    change. A program started past those two is not answered, and its test runs the real one.
- `unknown_git_stops_test`: a new question answered as an older one would pass a test that should fail.
  - A whole subcommand it does not know, started through `spawn`, goes to the real git instead of stopping the test: the answer is
    right, and only the time is lost.
  - A thread that holds no repository in memory asks the real git too.
- `real_git_tests_kept_few`: some answers are git's own: a hook it runs, a file's mode, a merge it refuses. A module of their own lets the
  filter `e2e::` pick them out, so that the rest can be shown to pass with `git` and `make` off the `PATH`.
  - The cap is a GUESS, set with no measurement. A module here is the one the `e2e` stands in. The lane's flow tests, which run
    whole batches, are no module's and are not counted.
  - Promotion files and does not refuse: two changes that add a test each are green alone and past the cap together, and a module past it
    breaks nothing. On 2026-12-28 it held 45 changes back with every test green.
  - Where the code falls short: the modules named in `git_starts_standing.txt`. The fault is filed.
  - The check sees a `git` started through `karo_os`, by the name of the test that started it. One started another way it does not see: a
    test's own `Command`, a script, a `make`, or a thread that the test made. Nor does it count in the coverage run.
  - A builder's run of the tests that a change reaches runs the rest of a module too where they could take it past the cap, for the count alone.
    Two changes that each add a test to one module are each within it, and the second is refused only in promotion.
- `slow_test_rewritten`: tests of 100 ms or more were 42% of the tests and 97% of their time (measured 2026-12-21). The two bars are the
  GM's ruling.
  - A time is read with one test running at once. A loaded machine doubles it, so a time near a bar is taken again before it is judged.
  - The named lists are `F491/kept-slow/`, one file a task, each row a test, its time and its reason.
  - Whether slow tests should run at a later stage is held for the GM's ruling, and whether a check should time a test as it is
    written is the process reviewer's to weigh. Until then a new slow test is found only by timing them all again.
- **`shell_suite_real`: a mock hides the fault that only the real program shows**, and its price is fair where it is paid only when called for.
- **`heavy_test_one_off`: memory is shared by every tree**, so one heavy test can end another builder's work, which a slow one cannot. Nothing
  refuses such a test; `BUILDER_MEMORY_WARNED.warned_at_next_call` tells a builder of its own only as it runs.
- **`cheaper_form_sought` and `property_still_proved`: most of a slow test's time buys size**, and a second case that fails for the same
  reason tells nothing new. They hold for a test of any program, where the two bars of `slow_test_rewritten` are for unit tests alone.

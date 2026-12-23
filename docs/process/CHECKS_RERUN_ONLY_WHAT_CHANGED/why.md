A batch is run again after each fix, and most of that run asks questions the fix could not have changed. The wait falls on every change
behind it in the queue.

- **`selected_by_change`: a session choosing what to skip skips what it hopes is fine.** The tool reads what each check depends on.
- **`lint_fix_keeps_tests`: a lint fix breaking a test is rare**, and one that does is caught at the next landing. The GM took that
  risk in so many words.
- **`test_fix_keeps_untouched`: a fix to code can break its own crate**, so there it is run again. A crate built on the touched one may
  still break and reach main until the next gate; that was accepted too.
- **`other_red_keeps_nothing`: only the kinds in the table were judged**, and the table is a GUESS: no row has been measured.
- **`partial_rerun`: slow checks do not become quick by being asked twice.** Reach is followed through the crates built on a touched
  one, so it is safer than the class rule and keeps less.
- **`own_attempt_only`: a different batch or a moved main holds changes no check has seen.**
- **`no_green_kept`: this is the backstop the others lean on.**

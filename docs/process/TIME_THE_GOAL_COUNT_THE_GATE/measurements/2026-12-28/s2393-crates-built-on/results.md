How many crates are built on the crate that a speed-up edits, whom a line on that number would have stopped, and what such an edit makes others
compile (S2393), read on 2026-12-28 from git, the task files and the build lines of the event logs. Nothing was compiled for it.

**Answer**: as a line that stops, the number is nearly always wrong for an edit and right for a new dependency. So question 6 of
`docs/process/question-lists/speed-ups.md` has a dependency put elsewhere past 50 crates, and an edit weighed.

- `crate_users.py <tree> 2026-12-21T12:00Z 2026-12-28T12:00Z` (`crate_users.txt`): 150 speed-ups changed Rust. The most crates built on one they
  edited was 25 or more for 75 of them, 50 or more for 52, 60 or more for 50. None of the 150 made a standing crate newly stood on by more than 4.
- `edit_cost.py <event logs> <tree> 2026-12-25T12:00 2026-12-28T12:10` (`edit_cost.txt`): of 11,938 compile minutes 7,812 were of crates whose own
  text had not changed. By landing of the crate changed: 1.2 to 86 minutes where 50 crates or more are built on it (`l7r_text` 86,
  `l7r_held_git` 28, `l7r_os` 22, `l7r_records` 13), 0.2 to 5.4 where fewer are. In the last day alone `l7r_held_git` was 75 a landing, 447 in all.
- `judge.py <tree> 50` (`judge.txt`): the 52 stopped, one landing's minutes beside the saving the task states. Soundly, where the landing costs
  more than a week of it (a GUESS): 2, S2314 and S2346, both `l7r_held_git` for 3 minutes a day. Not soundly 36. No saving stated 14. At a line of 25: 4 of 75.
- `new_deps.py <tree> 2026-12-21T12:00Z 2026-12-28T12:00Z` (`new_deps.txt`): in all commits of the week, 6 crates came to be stood on by 50 others or
  more. Five were pieces of a crate split, which adds nothing for others to compile. The sixth is `l7r_held_git` (491 T37), the git that only tests
  use, put under a library that nearly all stand on: the one dependency the line stops, and soundly.
- `compiled_crates.py <event logs> <tree> <from> <to>...` (`compiled_crates.txt`), crates compiled a standalone task that built: 31.0 of those finished
  00:00 to 06:30Z, 32.5 from 08:55 to 12:10Z, 38.5 in the day to 06:00Z. So the rise to 45 that S2393's title gives, read soon after 08:55Z, did not
  last; over all finished, as `make pace` tells it, 22.0, 29.6 and 26.5.
- Limits: the savings are mostly their authors' guesses. A build's minutes are shared equally among the crates changed under it, those of the
  builder's own edits among them, so a landing's figure is a bound from above. A crate is counted at the commit, a file under `tests` left out.

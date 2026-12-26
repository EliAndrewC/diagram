# Crates broken by a change that did not touch them (S1991)

2026-12-26. Question: how often did a change reach `develop` while it broke a crate built on the one it changed, and what is the least that
promotion could test to meet such a break with its change?

**Answer.** Four times in the three days since builders stopped running those crates' tests, all on 2026-12-26. The crates that name a public
item the change altered hold all four, and are none in half of promotions, 3.3 crates on the mean.

## The week's reds

Method: the repairs of `/diagram/.git/l7r-lane/repairs.jsonl` from 2026-12-19T17Z to 2026-12-26T17Z with a Rust test or build red, each
commit at fault held against the red crate's directory by `git show --name-only`, and the repairs' reports and logs read. Until 2026-12-23
(516 T03, T19) the builders ran the dependents' tests, so the days before say little.

| met as | the change at fault | the crate it broke | how it broke |
|---|---|---|---|
| r731 | 503 T61, e98760029d | `land_hand_in` | does not compile: a field taken from `task_tick`'s `Ask` |
| r733 | 503 T61, e98760029d | `land_filing` | a test fails: `reviews`' closing functions answer otherwise |
| r734 | 503 T108, b7cb15bfc2 | `lane_base` | a test fails: the test repository of `core` holds another folder |
| check-4183 | 529 T06, 21c3c740ba | `task_add` | does not compile: two new fields in `lane_facts`' `Filing` |

Four more repairs (r701, r715, r716, r718) were of a crate the change had not touched, met in the change's own promotion since that
crate was tested there for another reason. They are not counted. The reds of validation's own batches were not read for this fault.

## What the pick would have tested

Method: `python3 -I callers.py <rows>`, a row being `<name> <base> <snapshot> <minutes> <code> <changes>`. It is a model of
`rust/gate/crates/rustc/src/rustc/changed/callers.rs`, written before it, by the same rule. Over the three changes above, each alone, it names
all four broken crates, among 5, 16 and 6 crates. Over every ninth promotion from 2026-12-24T17Z to 2026-12-26T17Z (34 of 309):

| crates a promotion | median | mean | most |
|---|---|---|---|
| tested today, by their own Rust files | 5 | 12.6 | 59 |
| built on a changed one, not changed | 22 | 27.2 | 77 |
| naming an altered item | 0.5 | 3.3 | 18 |
| of those, an item whose signature moved | 0 | 0.3 | 3 |

17 of the 34 would have tested none more.

**The cost, reckoned and not timed.** At 17 s a crate's test build (`516-t03-dependents-tests`), 3.3 crates are about 1 minute of building a
promotion, and with the day's 233 runs about 220 minutes a day, built side by side with the rest. The builders' runs of the dependents
took 715 minutes of building and 268 of running a day. The compile alone would cost about a quarter of that (4 s a crate) and meet two of the four.

**Turned down on the way.** Following each call through every crate built on the change (`kept/reach.rs`, as `test --reaching` does
within a crate) had not finished one promotion's pick after four minutes in an unoptimized build. An optimized one was not timed.

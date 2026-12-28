# The real git that lane_batch's tests start (S2314, measured 2026-12-28)

**The finding.** One run of `lane_batch`'s 429 tests started `git` 4,363 times and now starts it 2,779 times. All but 26 of those are five
end-to-end tests of `lane_snapshot` that run in this crate too.

| tests | starts before | after |
|---|---|---|
| a refused batch over a whole run (`src/tests/unowned.rs`, 6 tests) | 939 | 0 |
| the fix-up's carry (`fixup_carry/tests/carried.rs`, 7, and `stands/tests/narrowed.rs`, 1) | 504 | 0 |
| unit tests that ask about a directory in no repository | 149 | 0 |
| `lane_snapshot`'s five (`run/tests/e2e/`), `placed.rs` alone 1,489 | 2,752 | 2,753 |
| two that only the real git answers: a ref's lock file, and a real tree's content | 19 | 26 |

- Method: `spy.sh <test program> <tag>`, a stand-in for `git` first on the `PATH`, one test at a time, on the program built before the change and the one
  built after it. The two programs ran the same 429 tests, all passed.
- The two at 19 and 26 did not change: the first real repository of a run is made once and copied, and the first test to ask for one bears its 7 starts.
- Processor seconds of the whole, old and new by turns, 8 threads, 4 runs each, at a load of 60 to 100: 30.9, 30.3, 60.5 and 39.3 before, 25.6, 38.0,
  35.9 and 18.5 after. `make how-sure` for a difference of 20%: CANNOT TELL. The counts are what is shown.
- A run at the usual width lasts as long as `placed.rs`: 45 of 46 s at a load of 60. So the crate's wall time does not fall until S2346 moves the five.

## The five moved too (S2346, measured 2026-12-28)

| one run of the same 429 tests, one at a time | before | after |
|---|---|---|
| real `git` started, all | 2,780 | 26 |
| of them `placed.rs`, `layout.rs`, `stream.rs`, `review.rs`, `fixup.rs` of `lane_snapshot` | 1,489, 390, 359, 261, 255 | 0 |
| processor seconds, user and system | 31.7 | 9.3 |
| wall seconds | 50.3 | 20.8 |

- Method: `spy.sh`, as above, on the program built before the change and the one built after it; all tests passed in both.
- The counts are what is shown. The seconds are one run each, at a load of 39 to 44 of the machine's last minute: no more than a sight of them.
- The spy saw no `make` in either program, though the old one starts many: it does not count them, and nothing is said of them here.
- The five still ask the real git, once, in `lane_snapshot`'s own run.

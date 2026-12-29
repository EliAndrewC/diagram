# Stage 3's trial on one crate, `rust/gate/crates/review_owed` (F532 T09, 2026-12-28)

**Answer.** No program can take the map project's names out of the tests: of the 852 ties in this crate's tests it changed 699, and 98 of the 191 tests then failed.
Most names are not made up; they are what the code beside them compares with. The ties went another way: most of the crate was map work on the wrong side.
The 3 tasks that `stage-3-estimate.md` gave for a program are ruled out.

Method: `make split-count TIES=` for the ties; `rename.pl` over the 14 test files with ties, which renames words in strings and comments and no identifier, then
`make rust-test` on the crate; `attribute.pl` for where each tie stands; `names-only.pl` the same with place names alone; `files.pl` over the lists of the whole tree.

| the program, every listed word | ties |
|---|---|
| left, being identifiers or paths | 153 |
| changed, in a test that then failed | 573 |
| changed, in a comment | 88 |
| changed, in a helper or constant that tests share | 24 |
| changed, in a test that still passed | 14 |
| all in tests | 852 |

**Changed rightly: at most 102 of the 852**, the 88 in comments and the 14 in tests that passed; a test that passes may no longer test what it did. The other 750 needed reading: the
573 and the 24 with the code they stand beside, and the 153 the program could not reach.

With place names alone it changed 85 names in 4 files, and 5 of the 191 tests failed: on the order names sort in, and on a misspelled name and a capital one that it could not know. In
the whole tree 6 of the 862 files with ties in tests and comments alone hold place and setting names and nothing else.

| | before | after |
|---|---|---|
| ties of the first three kinds, whole tree | 14,488 | 13,335 |
| in this crate | 1,166 | 0: it is on the map project's side |
| in the factory's modules taken out of it (`checkpoint`, `coverage`, `note_marks`) | 47 | 0 |
| files with ties in tests and comments alone, whole tree | 862 | 843 |

Read by hand: 47 ties in `checkpoint`, its tests and `coverage`. The others needed no edit once it was known that the five decisions their modules cite are marked as the maps'.

**What it took.** One builder, one task of about 60 files, most of them moved whole. 15 minutes by the clock from its first call to the checks green and the plan reviewed (18:56 to 19:11 ET), and 58,000 tokens
written, 280,000 put in the cache and 6.2 million read from it, by the session's own transcript; its two reviewers took 160,000 more. Of this, the program and its two runs were about 3 minutes.

**What it does not show.** One crate, and one with much map work in it. Whether other crates hold map modules on the wrong side is F532.T11.

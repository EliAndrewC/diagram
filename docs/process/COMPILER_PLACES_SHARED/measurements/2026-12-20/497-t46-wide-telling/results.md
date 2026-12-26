# Why one-crate builds were told wide (497 T46, 2026-12-20)

Load this file when: you are judging or re-measuring the telling of `rustc/kept/alone.rs` (`slot-tell`, its `wide` field).

Window: 2026-12-19T18:21Z to 12-20T03:00Z, pool trees, read from the event logs' `Phase` lines. `why.py <from> <to>` replays the
telling over them, each tree's contents and file times taken from its reflog (one hash a crate a commit; it caps its own memory at
1.2 GB). Output: `out.txt`. One tree since removed (b9, 42 lines) is left out.

How far to trust it: the replay agrees with the logged telling on 1,883 of 2,009 builds and checks (94%). It does not see an edit never
built, nor a unit the cache sweep dropped.

## The reasons

939 builds and checks compiled one crate and were told wide; they waited 574 minutes. (497 T34 counted 706 and 291 minutes with its own
join, so compare the shares and not the totals.) In 880 of the 939 every path dependency's key stood:

| why | builds and checks | minutes waited |
|---|---|---|
| the crate had no key of its own in the target directory | 374 | 220 |
| a workspace file (`Cargo.toml`, `Cargo.lock`, ...) had moved since its own key | 281 | 181 |
| a workspace file's time was newer than its own key | 225 | 100 |
| a dependency's key did not stand, or more than one reason | 44 | 54 |
| the replay would have told it short | 15 | 19 |

So the first line of a crate's own key was the cause: it stood for the crate's outside crates, and only that crate's own build could
renew it, though a sibling's build had compiled them.

## The rule as mended, over the same builds

A key for each dependency line of a manifest, kept by any build of the family, in place of the crate's own first line; and a crate's own
build keeps the key of its library, which its test build compiles for its doctests (cargo's unit graph: a `doctest` root).

- 907 of the 939 are told short: 529 of the 574 minutes were theirs. That is the wait they had, not the saving: the lane has its own.
- 21 builds of 2 to 26 crates would be told short wrongly, against 304 told wide rightly. A wrong telling costs a lane place.
- 38 told short before, 36 of them of one crate, would be told wide.

NOT MEASURED: the after. Only a window with this on `develop` can give it; from then the `wide` field says each reason without a replay.

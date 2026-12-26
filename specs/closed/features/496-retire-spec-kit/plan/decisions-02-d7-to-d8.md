<!-- Part 2 of specs/496-retire-spec-kit/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D7 - the new home is `.tooling/`** (FR-009, FR-010; US4), at the root of each tree and of the mirror: `.tooling/templates/`,
`.tooling/affects.json`, each tree's `feature.json`, and the mirror's ledgers, locks, archive and caches under the names they have. The
session's choice. One directory, because the spec asks for a home and `docs/settings/` cannot hold the uncommitted state; `.tooling`,
because the name is free, fits files that are no map's, and is not mistaken for the engine's `l7r/` as `.l7r/` would be.

- **One resolver** (T17): a function of the shared crate gives each path, and every reader and writer asks it. It answers the new path
  where that exists, else the old one, also where the name exists at neither: code from before the move creates a missing lock or ledger
  at the old path, and the new path as the answer there gave one number twice in T17's red-first tests, against FR-010. So code from
  after the move works on a tree or a mirror not yet moved. The one exception is a tree's `feature.json`, which no other tree shares:
  its readers ask the function, and its writer (T18) always writes `.tooling/feature.json` and makes the link at the old path, also
  where neither exists.
- **The old path stays a link** until T20. Guards run `develop`'s shared build against every tree (489 T01), so old code meets moved trees
  and new code meets unmoved ones. Each tree's `.specify/feature.json` is a link its writer makes; `.specify/affects.json` and each moved
  template leave a tracked link, the lane's reader of `phase-checklist.md` (`land/cheap.rs`) among their old readers.
- **The shared state moves by exchange** (T17 writes the command, `make tooling-home`; the session runs it, T19). For each name the
  mirror's status lists, it puts at `.tooling/<name>` a link to `../.tooling/<name>`, which does not resolve and so reads as absent,
  then swaps the two names in one step (`renameat2` with `RENAME_EXCHANGE`). The old name is then a link to the file at the new one,
  and at no moment is either name free to be created afresh. Tried on 2026-12-18 in a scratch directory of `/diagram`'s disk: a lock
  held across the swap still refused a taker by either path, and rows appended by both paths reached one ledger. A directory swaps the
  same way. T17's test repeats it for feature numbers, download ids and prefixes, an old-path taker and a new one at once (SC-006).
  A name first created after T19's run stands at the old path, so the command is run again just before T20 removes the fallback.
- **The ignore lines land first**, for the new names and for the old ones as links: today's lines for the four directories end in a
  slash, which matches no link (tried 2026-12-18 in a scratch repository: the link showed as untracked), so T17 writes them without it.
  The command refuses where `git check-ignore` in `/diagram` would not ignore a new path, or an old one once a link (its line ends in a
  slash), so no state shows as untracked or is committed. It copies and deletes nothing, can be run again, and prints each name moved.
- **Moving files in the same landing** (T18): the `plan` crate's `reads` line, `docs_mechanism.rs`'s list, the checklist scan and its
  baseline row, the clone-sync guard's re-track check, and the path lists of `stamp.rs` and the builders' policy.
- **The end** (T20): once every tree of `git worktree list` holds T18's commit and T16 has landed, the command is run once more, then the
  fallback, the links and the old ignore lines go. With the fallback gone the answer for a name that exists at neither path is the new
  one, and `consulted::home` answers `.tooling/` with it. The gate, a claim, a trial's start and the archive's search are run in a tree
  with no `.specify/` (SC-005).

T17 to T19 delete nothing and do not wait on T08 (US1 scenario 5), so they may be built beside the inventory.

**D8 - the new names** (FR-011; US5; the session's choice). The shared module `speckit` becomes `features`, in whichever crate 494 T40
leaves it. `make speckit-todo` and `l7r-gate speckit-todo` become `make open-features` and `l7r-gate open-features`, the `cohort`
module `open_features`; no old name is kept beside the new. The event log's category "spec-kit step" is written "feature step", and the
where-time readers book the old words in old rows to the same column (FR-011's exception). `SPECIFY_FEATURE` and
`SPECIFY_FEATURE_DIRECTORY` stay. T22 records the open-feature list before and after (SC-008). T23 takes the comments in code files.


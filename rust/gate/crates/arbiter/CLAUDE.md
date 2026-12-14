# `rust/gate/crates/arbiter/` - the `arbiter` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `arbiter` | the round arbiter's rulings and tripwires (`arbiter ruled`, `ask`, `fix`, `gate-held`, `spec-verdict`, ..., T86; the verbs' command lines `arbiter/commands.rs`, a red gate's ruling filed in the feature of the landing that tripped it, its owed row's `home`, and its part B owed by that landing's open tasks, 461 T84), its bundle (`arbiter/bundle.rs`, `sections.rs`, `reviews.rs`, T88), `checks-close` (`checks_door.rs`; the door `checks-door` left with its last caller, T132); | core, plan, cohort, owed, bundle, claims, reviews, pool |
|  | `arbiter::pend_at_hand_in`, `fix done ... --landing` asked by a task's own hand-in, nothing asked committed (`fixes.rs`, 461 T144) |  |
|  | `fix done ... --landing <feature>:<task>` (`fixes.rs`, 477 T250): the task's feature in one word, a refusal naming where a task is open when F= named the ruling's, and a ticked task's fix settled at once - its done row in the ruling's log naming the tick (a hand-in's refused) |  |
|  | `arbiter.rs`'s `reviewer_of` (479 T29): a capped round's `accept` names `reviewer`, `upheld` or `overturned`, refused without (a batch's checked for every trigger before any row is written), recorded on its `arbiter.jsonl` row for `reviews calibration`'s overturn share |  |
|  | `fixes.rs`'s `fix_home` (477 T254): after the tree's own features, the clone's it lacks (`reviews`' `landing::held_homes`), so `make builder-done ARBITER_FIX=` in a pool tree at staging finds a ruling whose feature `make file-staged` held back |  |
|  | `arbiter ask` (`commands.rs`, 477 T282): an ask naming no feature is refused under a closed active feature (its spec's Status), and a filed one says the feature it went to |  |
|  | `arbiter ask ... --feature <f>` (`commands.rs`, `home.rs`'s `given`, `named_given`, 477 T379): `make arbiter-ask F=` files an ask naming no feature under F, its owed row's feature then the bundle's and the ruling's (`resolve`), so its open fix holds F's ticks, never the active one's; a SUBJECT naming another feature is refused |  |
|  | `fixes.rs`'s `pend_fix` (486 T11, plan D8): a fix's state is a row of its home's tracked `arbiter.jsonl` naming its task (`<feature> <task>`) - `make builder-done ARBITER_FIX=` its done row, written in the tree before the first pass and committed with the work (a rerun finds it standing, `done_here`), refused where the ruling's home is a held one the tree lacks, the fix kept open until that home stands on staging; `LANDING=` a `pending` row in the clone for its filing onto staging; the clone's git-directory entry (`arbiter-fix-landing.json`) no longer written, its readers and maintainers gone with 486 T16 (`reviews`' `closing/landing.rs` reads the rows); flow case `lane`'s `flow/tests/fix.rs` |  |

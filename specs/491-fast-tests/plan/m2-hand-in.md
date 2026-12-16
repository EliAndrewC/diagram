# 491 plan, D7 - land `hand_in`

Part of [`../plan.md`](../plan.md) (D7), split out by topic under the md-size bar. D1's reader, decider and actor, D4's kept
tests and map, D5's coverage hold here as for every module.

## Where it stands

`rust/gate/crates/land/src/land/hand_in.rs` and `hand_in/` (a builder's hand-in: the base, the scratch commit, the apply, the
resume, the first pass, the commit, the swap onto `staging`, the fix-up and integrate steps): 4,925 lines outside its tests, 220
`#[test]` (observed 2026-12-16, as D6's part counts). In the record, 158 of its tests at 100 ms or more take 267.8 s serial: the
top-level `tests` 25 tests 47.7 s, `tests::staged` 13 41.0 s, `tests::integrate` 16 40.2 s, `tests::since_base` 9 29.7 s,
`tests::late` 4 28.5 s, `tests::direct` 4 13.2 s, `tests::fixup` 13 12.1 s, the rest under 9 s each. Its own git calls are few
(24, through `unfinished::git`, which `file_staged` shares; observed 2026-12-16, method: `m=rust/gate/crates/land/src/land/hand_in;
for f in $(find $m.rs $m -name '*.rs' | grep -v -e /tests/ -e '/tests\.rs$'); do awk '/^mod tests \{/{exit} {print}' $f; done |
grep -oE '\bgit\(' | wc -l`, 4 more in its inline test modules); most of its cost is what it runs in other modules on a
real world - `carry::apply`, `branches::advance`, the first pass's landing against a stand-in Makefile.

## The seam

- **Reader** - the knob `hand-in-base` and the tree's start in the registry; `builder_done::found`'s reading (already a struct:
  the refusals, the kind, the tasks); HEAD and whether the tree stands at a base; the scratch ref, the base file and the
  `.resolved` list; the base's tip as the knob names it (`origin/main` after the fetch, the clone's HEAD, `staging`'s tip); the
  unmerged paths and whether a staged file holds conflict markers.
- **Decider** - refuse with nothing done; a fresh hand-in or a resume (a scratch ref with this tree's base file, at that base) or
  a stale ref refused; after the apply's outcome (`carry::apply`'s `Applied`): on to the pass, left in conflict, put back, or left
  not verified; the base read again after a resume (461 T146) - committed, or a new scratch commit applied onto the moved base;
  which pass is asked (none at `staged` but the Decisions list, the record, the spec lint and the register delta; the kind's
  section asks); nothing handed in where the base holds every change; at `staged` a lost swap carried onto the new tip, to its
  bound; the fix-up's one step and the integrate repair's merge.
- **Actor** - the fetch, the scratch commit and its refs, the detach, `carry::apply`, `resolve_all`, `git add -A`, `commit -C`,
  the swap, `builder_done::kept`, the refs and hand-in files deleted.
- **Outcomes** - each call's exit and output, the apply's `Applied`, the first pass's reply, the swap's won or lost tip.

## The order inside it

The top-level `tests` first (the decisions-only hand-in's 18.5 s among them, observed 2026-12-16, method:
`grep -F a_decisions_only_hand_in docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv | cut -f3`), then
`tests::staged`, `tests::integrate`, `tests::since_base`, `tests::late`, the rest. The carry's own rules are `carry`'s, tested
there: a hand-in test that checks a rule's resolution is mapped to the carry test that checks it, or kept.

## Candidate kept tests (its task settles them, at most `KEPT_E2E`)

An `origin`-base hand-in applied, verified and committed with its done ref; a conflict left, resolved by hand and resumed to its
commit; a `staged` hand-in whose swap is lost once and carried onto the new tip; a batch's fix-up moved onto
`refs/l7r/batch/<id>`; an integrate repair's merge commit moving `staging`. The lane's flow case `flow/tests/hand_in.rs` is not
counted (D4).

## Its map

Written here by its task (D4).

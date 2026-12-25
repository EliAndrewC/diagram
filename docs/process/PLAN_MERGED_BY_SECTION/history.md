## Git's own merge given the section rule (2026-12-23, 501 T43, 501 T43's plan section)

- **Weighed**: git's text merge left as it was; the section rule on the pulls alone, as `tasks.md` has its own; or a driver in every
  `git merge`.
- **Rejected**: the text merge: `c7e8c21568`, a merge of `staging` settled by hand, kept both sides of each conflict and left 499's T29
  and T31 one body. The same merge replayed marks its conflicts at the headings alone.
- **Rejected**: the pulls alone: that merge was a `git merge` run by hand.
- **Taken**: `sections_kept_whole` and `set_for_every_tree`.
- **Reopens**: a section the driver settled that lost, doubled or changed its words. Set here, no source giving a trigger.

## What the driver does not settle stays git's (2026-12-23, 501 T43's D1 and D2)

- **Weighed**: which merges the driver settles: every one the section rule can, a pick's and a changed archived section's included, or
  only those it can settle by writing the one file git hands it.
- **Rejected**: every one: a pick, a hand-in and a filing settle a plan by their own rules after git stops, and an archived section's new
  words need a second file written.
- **Taken**: `rest_left_to_git` and `git_merge_alone`, for the reasons `why.md` gives under each. The fallback uses the histogram diff, as
  git's merge does.
- **Reopens**: a merge that settled without the driver and stops with it. Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T71)

- **Weighed**: which decision owns the driver: `UNFINISHED_CARRY_LANDS_NOTHING`, `FILING_REPLAYED_NEVER_MERGED`,
  `SPEC_LINTED_BEFORE_REVIEW`, or an ident of its own. They were weighed in
  this entry: 528 T71's line and plan section give no reason beyond it.
- **Rejected**: `UNFINISHED_CARRY_LANDS_NOTHING`: it says when a carry is finished and what it stops on. The driver has the carry's
  section rule, but steps aside in a pick, which a carry is, and could be taken out with no rule of the carry weighed again.
- **Rejected**: `FILING_REPLAYED_NEVER_MERGED`: it says which commits a filing lays on `staging`, not how a file's two sides are joined.
- **Rejected**: `SPEC_LINTED_BEFORE_REVIEW`: its lint names a stub without its body after any merge; it joins nothing.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-12-38Z/` - 549 plan files that both sides of a merge changed, from 2026-12-24 to 2026-12-25. The
    text merge leaves 100 in conflict, and the driver settles 41 of those. It leaves 302 of the 549 for two merge bases or a
    conflict in the base, 53 of them in conflict.
- **Reopens**: the driver settling a pick, or a change to it that needs a rule of the carry weighed again. Set here, no source giving a
  trigger.

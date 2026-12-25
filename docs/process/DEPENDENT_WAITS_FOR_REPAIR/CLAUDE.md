A hand-in built on an ejected change, if the revert leaves it standing, waits for the repair and is not ejected itself

- `held_where_it_stands`: the hand-in stays on `staging` as it is and needs no builder. It waits where the ejected change was reverted
  and the hand-in's base did not hold the revert too. One whose lines stopped the revert is
  `RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back`'s.
- `read_from_its_base`: what a hand-in is built on is what its tree's base held, as its `done` line says, never what its task line names.
- `nothing_passes_it`: promotion stops at the commit before the waiting hand-in, and before the ejected change or its revert where `develop`
  still lacks them. Everything behind waits too, but where `LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair` carries the stop on. A
  batch that lands hand-ins straight on `main` is cut the same way.
- `documents_wait_for_nothing`: a hand-in whose own commit changes documents alone is not held for the change it was built on; behind
  another's wait it waits, by `nothing_passes_it`. Documents are `specs/`, `docs/`
  but `docs/settings/`, `research/` and any `CLAUDE.md`, save one a crate's manifest declares its tests read. Where git cannot list
  the files, the hand-in waits.
- `lifted_by_repair`: the wait ends once `staging` holds a later hand-in that repairs the change or does its task anew; one ejected in
  its turn counts only through its own repair, or where it was never reverted and `develop` holds it.
- `unreverted_waits_too`: a red change that could not be reverted holds promotion the same way, until its own repair is on `staging`.

Nothing is refused. Where no repair is coming, `make repair-moot R=<repair> REASON=` ends the wait, or `C=<the ejected change>` where
the ejection names no repair or `R=` is refused.

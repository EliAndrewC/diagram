No route closes a feature without its report and the measurements other specs carried to it

- `every_route_asks`: the last `make tick` of a feature, `make gm-reviewed` where the GM's box is its one open box, and the push
  of each touched feature that reads closed (every task ticked, or a status line opening `Done`, `Superseded by` or `Withdrawn`)
  ask one check, `l7r-gate close-check`, and are refused with its reasons. Pay what each reason names, then run the route again.
  Promotion asks the same of each feature its batch turned to closed: `develop` stays where it is, nothing is ejected, and one line
  names the feature, the change that closed it and the reasons. Pay them in the coordinator's tree, then `make file-staged`.
- `report_stands`: a feature with no `report.md` in its directory may not close. `make feature-report F=<n> WRITE=1` writes it.
- `hand_in_writes_report`: a hand-in whose ticks close a feature with no `report.md` writes the report before it ticks, so its one
  commit holds the work, the ticks and the report. A report that cannot be written refuses the hand-in, with no escape: run the
  command of `report_stands`, mend what it says, and hand in again.
- `carried_key_held`: a spec's `` `Carried: SC-<nnn> -> <feature> <key>` `` holds that feature open until its
  `measurements.json` has the key. Measure it and add the key, or amend the declaring spec, reviewed like any amendment.
- `earlier_closed_exempt`: the features named in `scripts/gates/closed-before-375.txt` are not asked. No name is added.
- `push_escape`: `CLOSE_OK="<reason>"` on the push or on `make land` skips the check there; the push records it. The reason is
  two words or more and eight characters. The tick, `make gm-reviewed` and promotion have no escape.
- `large_report_cut`: a report past 20,000 bytes is written as an index and parts under `report/`; a section past `INLINE`
  (16,384 bytes, a GUESS) moves to parts. Nothing is refused, so there is no escape.

The same check gives two more reasons: an open tooling fix (`docs/process/ROUND_ARBITER_RULES_AT_TRIPWIRE/`, `fix_held`) and an
implementation check owed (`docs/process/RESEARCH_CLAIMS_CHECKED/`).

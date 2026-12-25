## By the module graph, not in halves (2026-12-18, 494 T16, 494 T40)

- **Weighed**: the shared crate, 103k lines, cut in two by lines; cut in four or five along its module graph; and a crate left over the
  pieces so that no dependent's imports move.
- **Rejected**: two halves: 0.15 GB less at the peak and no rebuild saved.
- **Rejected**: four pieces: the largest peak 0.13 GB higher than with five, for one type fewer moved.
- **Rejected**: a crate over the pieces: it keeps the imports and loses the rebuild gain.
- **Taken**: five crates, `pieces_named`, and the peak as the ground of a cut made for memory, in `saving_outweighs_cut`.
- **Reopens**: a crate whose compile peak is what limits how many compiles run at once.

## One program for each area of the gate (2026-12-20, 499 T31, 499 T37, 499 T38)

- **Weighed**: one `l7r-gate`; a program an area with the task and hand-in verbs still calling into the lane; or the same with those
  calls cut out first.
- **Rejected**: one program: any gate edit rebuilt it whole.
- **Rejected**: the lane calls left in: 1,135 to 2,134 s saved of the day's 10,380 s.
- **Taken**: `program_per_area`, the lane calls cut out first. The GM approved it on the measurement
  (`specs/499-lane-builder-followups-7/request.md`, 2026-12-20).
- **Reopens**: builds of the areas' programs that together take longer than the one program's did.

## Cuts ranked by a replay, toward a line count (2026-12-20 to 2026-12-22, 499 T91, 501 T90)

- **Weighed**: which of the crates over 20,000 lines to cut, in what order, and whether to cut each at all.
- **Rejected**: cutting every crate on the list: `l7r_gate_rustc`, at 35.7k lines, is one knot, and moving three names out of it saved
  more than a split would.
- **Taken**: the replay before each cut, in `saving_outweighs_cut`. The 20,000 lines chose which crates were looked at.
- **Reopens**: closed by the next entry, which took the line count out.

## By who uses which item (2026-12-23, 519 T23, 519 T34, 519 T35, 519 T36)

- **Weighed**: going on by line counts, stopping, or asking of each crate who uses which part. The GM put the question
  (`specs/519-lane-builder-followups-12/request.md`, 2026-12-23, RN-251).
- **Rejected**: the line count, as `users_not_lines` says.
- **Rejected**: every module of the three shared crates a crate: 5.0% of the lines saved, against 5.9% by three smaller changes.
- **Rejected**: the idle handout out of `l7r_queue`: 0.22% of the modeled seconds saved and 197 crate builds added.
- **Taken**: `users_not_lines`, and the replay run on the moved tree too, in `saving_outweighs_cut`.
- **Reopens**: a replay of a later week in which a declined cut saves more than the least cut that was built, 0.45% of the modeled
  seconds. Set here, no source giving a figure.

## An ident of its own (2026-12-25, 528 T15)

- **Weighed**: `GUARD_CRATE_NOT_DEPENDED_ON`, an ident for the crates and another for the gate's programs, or one ident.
- **Rejected**: `GUARD_CRATE_NOT_DEPENDED_ON`: it bars one dependency outright, by a check, and stands whatever is cut elsewhere.
- **Rejected**: two idents: the gate's programs are parted by the same rule for the same reason, with whole programs as the users.
- **Taken**: this ident, each rule as its sources and the code have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-23-45Z/` - over 949 commits the declined handout cut would save 0.16% of the modeled seconds
    and add 275 crate builds, so it stays declined; 34 crates stand above `l7r_gate_comments`, where 64 stand above the crate it left.
- **Reopens**: a cut made or declined on a ground this card does not name.

A stage sees only what was laid before it, so most of what a new feature gets wrong is its place in the order and not its shape.

- **`driver_is_authority`: the driver is what runs**, so a list kept elsewhere that disagrees with it is wrong. No list settles a
  placement by its stages' names either: a stage may draw nothing at all, so its code is read before another is placed against it.
  - The limit: the houses' and lanes' stages are parked, so the driver does not show where they run. Until they return,
    `reserve_before`, `fill_after` and `HOMESTEADS_PLACED_BEFORE_LANES` say it; the table in `rust/parked/CLAUDE.md` is the old order,
    not the one to build.
- **`reserve_before`: ground kept too late has already been built on**, and ground entered in a list the placer does not read is
  not kept at all.
- **`fill_after`: the wrong order fails without a sound.** Lanes laid before the houses compete for ground with the houses they
  are for, and no rule measures the longer cluster that comes of it. The sign is a check firing on a map that looks right. Drawing
  early and painting over it only hides the overlap.
- **`order_on_paper`: a moved stage has effects far from its diff**, and finding the order by one failure after another took four rounds for
  one small rule (the placement guide, `docs/guidance/engine/placement/part-1.md` at the parent of commit 4bbab36038). A stage added or
  split changes what those after it see, as a moved one does. Whether removing one is a change of order is unexplained, no source saying. A
  stage that does two things has no one place that suits both.

The border: this is about where any stage runs. That the houses come before the lanes, and why, is `HOMESTEADS_PLACED_BEFORE_LANES`'s;
that a homestead is laid whole in one stage is `HOMESTEAD_PLACED_WHOLE`'s.

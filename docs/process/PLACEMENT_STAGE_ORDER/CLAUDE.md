A map's stages run in the order its place came to be, each where what it needs and must avoid puts it

- `driver_is_authority`: the order is the one `rust/phases/src/driver.rs` runs its stages in. A list anywhere else follows it.
- `reserve_before`: a stage that keeps ground clear for its thing runs before the houses, and enters that ground where the houses'
  placer reads it.
- `fill_after`: a stage that fills ground left over, or must not be drawn on something, runs after what it has to avoid.

- `order_on_paper`: a change of order is settled in writing before any edit, and the commit names the stage moved. Adding a stage or
  splitting one is such a change, as moving one is. A stage that both keeps ground clear and fills it is split first, each part
  placed by its own rule.

**Asked, not refused**: no check refuses a misplaced stage or a list that disagrees with the driver, so no rule has an escape. Question 4
of `docs/process/map-work-checklist.md` and item 5 of part A of `docs/process/approach-checklist.md` ask. A stage found misplaced is
moved as `order_on_paper` says.

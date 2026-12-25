A map's stages run in the order its place came to be, each where what it needs and must avoid puts it

- `driver_is_authority`: the order is the one `rust/phases/src/driver.rs` runs its stages in. A list anywhere else follows it.
- `reserve_before`: a stage that keeps ground clear for its thing runs before the houses, and enters that ground where the houses'
  placer reads it.
- `fill_after`: a stage that fills ground left over, or must not be drawn on something, runs after what it has to avoid.

**Asked, not refused**, so there is no escape:

- `order_on_paper`: question 4 of `docs/process/map-work-checklist.md`: a change of order is settled in writing before any edit,
  and the commit names the stage moved.

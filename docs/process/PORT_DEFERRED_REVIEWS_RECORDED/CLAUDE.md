A hamlet review set aside while the port switch is at rust-only is recorded, and owed until the gate finds it

The port switch (`port` in `docs/settings/switches.json`, `make switches`) stands at `rust-only` or `integrated`. The record is
`.tooling/logs/deferred-reviews.jsonl`; `scripts/gates/review-gate.sh` writes it at the push.

**At rust-only:**

- `hamlet_waits`: a review a pool hamlet owes refuses no push. Every other map or sheet's review is asked as ever.
- `units_recorded`: each review set aside is a row, with its time and commit, committed with the push, an escaped push's too. A push
  whose rows cannot be written or committed is refused. Instead: fix what the line above the refusal names, push again.
- `failed_draw_recorded`: a hamlet whose drawing is not current is redrawn first. One that will not draw refuses nothing: its row
  holds the elements it had, and each it draws new since is owed a `glyph-check`.
- `moved_hamlets_recorded`: each push keeps one `settlement-review` row open for every live pool hamlet.
- `rename_carries_rows`: a renamed hamlet's open rows are owed under its new name while the rename is in the push's delta, at
  either state of the switch; at rust-only they are also written under it.

**At integrated** (`make port-integrated REASON="<why>"`):

- `owed_until_reviewed`: every open row is owed and holds every push the gate judges, from any tree and whatever files it changes, until
  the gate finds its review. A push the gate refuses nothing on records it reviewed, for every tree; one shipped by
  `REVIEW_GATE_OK` over a refusal leaves the row open. Instead: `make verify T=<task>`, dispatch it, push again.
- `gone_owes_nothing`: a row whose hamlet has left the pool, except by such a rename, or whose element its map no longer draws,
  is not owed.

No escape of its own: `REVIEW_GATE_OK="<reason>"` passes the whole gate (`REVIEW_OWED_ON_OCCASION`).

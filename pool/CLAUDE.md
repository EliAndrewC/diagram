# `pool/` - the live maps, `pool/<tier>/<map>/`

- A hamlet (`hamlets/`) is drawn by the engine from its `<map>.spec.json`; a compound with a `.compound.json` (`magistracies/`) from
  that. The other sheets of `magistracies/` and `country-shrines/` are drawn by hand: the `.svg` is the source.
- `<map>.notes.md` says why the map is as it is. Every render but a hand-drawn `.svg` is untracked; `make map MAP=pool/<tier>/<map>`
  draws it.
- No session adds or removes a map unasked: which maps the pool holds is the GM's decision.
- More, the frozen maps among it: [`docs/guidance/engine/pool.md`](../docs/guidance/engine/pool.md).

<!-- the engine's dev loop applies to a map's spec too -->
@../l7r/diagram/CLAUDE.md

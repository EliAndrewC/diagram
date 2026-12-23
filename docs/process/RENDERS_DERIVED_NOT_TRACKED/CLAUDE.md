A picture the engine can draw again is never committed

- `render_untracked`: no generated picture or page of a map is in git, a frozen exhibit's included. What is tracked is what it is
  drawn from: the spec, the record and the notes.
- `hand_sheet_tracked`: a building sheet drawn by hand keeps its `.svg` in git, because that file is the source.
- `redrawn_on_need`: `make map MAP=<folder>` draws a live map's pictures again, and `make render-sync` keeps those of `main`
  current.

Nothing here is refused by a guard, so there is no escape.

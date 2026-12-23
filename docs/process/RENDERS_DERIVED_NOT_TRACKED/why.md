A picture in git goes old the moment the engine changes, and looks no different from a current one.

- **`render_untracked`: a frozen exhibit's pictures are left out too, though nothing can draw them again**: they are kept on disk
  where they are, and the record of the map is in git.
- **`hand_sheet_tracked`: the test is what the file is made from, not what kind of file it is.**
  `l7r/diagram/buildings/types.json` says which tiers are drawn by hand.
- **`redrawn_on_need`: a picture nobody can find is no better than a stale one**, so drawing it is one command, and `main` has its
  own run.

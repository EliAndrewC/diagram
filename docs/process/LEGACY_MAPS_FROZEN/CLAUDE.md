The hand-drawn settlement maps are frozen exhibits, never drawn again and never mended

- `never_drawn`: no map of `legacy-hand-authored-pool/` is drawn again or judged by a check. `make map` answers `FROZEN` and draws
  nothing.
- `converted_not_mended`: a frozen map that breaks a later rule is not a defect to fix. It is put right when it is converted to a
  generated one.
- `tree_decides`: the folder's tree says which a map is, never its tier or that a person drew it: a building sheet drawn by hand
  in `pool/` is live.
- `folder_moves`: a converted map's folder moves with `git mv` from the legacy tree to `pool/<tier>/<map>`, and nothing else is
  listed anywhere.

**Asked, not refused**, so there is no escape:

- `file_read_only`: question 12 of `docs/process/map-work-checklist.md`: a test may read a frozen map's record. It never runs one,
  nor expects one to pass.

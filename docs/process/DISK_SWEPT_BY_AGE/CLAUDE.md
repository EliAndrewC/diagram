The build cache and the scratch go once proven dead, once idle past their age, or when the disk runs short.

No rule refuses anything, so none has an escape. To keep an entry judged by age, write in it; to keep any, have a process hold
it. To free space now, run `make cache-clean` (`HOURS=<idle hours>`, `DRY=1` to list), `make scratch-sweep`
or `make disk-sweep DRY=0` (without it, a list). A build holds up only its own build directory.

- `live_kept`: nothing a live process holds, or a running session's directory (but by `landed_scratch`, and its idle task outputs), is taken, nor a credential file.
- `swept_at_prompt`: a prompt starts one detached sweep a day, and a session's first prompt one of its own.
- `scratch_by_age`: scratch goes idle 24 h (`/tmp/t<N>`, `/tmp/tmp.*`, task outputs, clean worktrees) or 3 days (the rest); loose cache files, 12 h.
- `snapshots_by_age`: a review snapshot goes idle 7 days, unless it carries the verdict of a unit some tree but the main checkout still owes.
- `landed_scratch`: `make land` takes the scratch of the tasks it lands, the large too, never a note or a log.
- `dead_directory`: a build directory goes whole once no tree it was built from is left; in the hourly sweep one naming none too, idle 24 h.
- `dead_builds`: a build its tree's `Cargo.lock` or `Cargo.toml` files prove unusable goes at once, whatever its age.
- `incremental_by_age`: an incremental directory goes 48 h unwritten before its profile's last build; a build unit never goes by age alone.
- `idle_profiles`: past the 100 GB cache budget, or below 20% free, profiles idle 12 h go, idle trees' first.
- `pool_cap_kept_warm`: `idle_profiles` passes over as many pool trees as the pool holds: the builder count plus the knob `tree-spare`.
- `variants_last`: where that falls short, units past a kind's newest 16 (4 for coverage) go, oldest written first.
- `low_disk`: below 20% of the disk free, a prompt starts these removals, at most hourly.
- `swept_hourly`: a lane runner starts a sweep each hour, or at once below 40 GB free, for at most 15 minutes, by the rules below and
  `dead_directory`; it passes over only a tree whose own build runs. The watchdog says when sweeps fail or reach no build
  folder, and when a disk is under its floor (30 GB; `/tmp` 20) or falls to it within a day, low point against low point.
- `busy_incremental`: there, an incremental directory goes 6 h unwritten.
- `old_versions`: there, a unit goes 24 h after its build, once a later build of the same stands and nothing kept was built on it.
- `builder_tools`: there, a builder tree's `tool/` build state goes 6 h unwritten; its programs stay.
- `scratch_moved`: there, `/tmp` scratch idle 6 h is moved to `.git/karo-tmp-kept`, and deleted after 3 days in it, as is a
  builder's large scratch, written there or in the external drive's `scratch/` from the start.
- `bundles_on_image`: `/tmp/karo-check` and `/tmp/karo-pass` are links into `.git/karo-tmp-kept`, made by the hourly sweep.
- `only_under_root`: there, nothing goes but by a path strictly under its fixed root, through no symbolic link.
- `outside_swept_too`: a build directory on the external drive, reached by its link in the cache, goes by the same rules under its real path:
  a budget of its own, its bytes said apart, nothing while the drive is not there, and never the drive's marker.
- `git_cleaned_nightly`: a lane runner starts `git gc` once a night, from 3 to 6 AM ET; git's own start behind a commit waits for 200,000
  loose objects (`gc.auto`, set by `make git-settings`).
- `tools_replaced`: a refresh of the shared tools removes from its own target all but a kind's newest 2 builds and those under 6 h old.

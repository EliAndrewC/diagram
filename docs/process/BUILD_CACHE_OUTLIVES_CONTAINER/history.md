## The cargo cache on the host (2026-11-28, commit `3c35ba993e`)

- **Weighed**: the cargo cache on the container's own disk, or in a folder of the host. The GM's words are in that commit's message; no
  feature or task records them.
- **Taken**: the host's folder, `.cargo-cache` (`caches_on_host_mount`).
- **Reopens**: a new container that starts with an empty cargo cache nobody emptied.

## The tool builds beside it (2026-12-17, commit `d7685a5be3`; 489 T01)

- **Weighed**: the tool builds, 1.7 GB that day (489 T01), left on the container's disk; the cache paths changed in the repository; or
  a second mount. Two sessions weighed it in messages to each other. The commit names the GM, and no words of his on it were found.
- **Rejected**: changing the paths: they are written out in the Makefile, a script and several guards, and a change would miss some.
- **Taken**: the second mount, `.tools-cache` (`caches_on_host_mount`); 489 T01 added its line to `.gitignore`.
- **Reopens**: as above, for the tool builds.

## An ident of its own (2026-12-25, 528 T83)

- **Weighed**: which decision owns the two mounts, cited by nothing until now: `DISK_SWEPT_BY_AGE`, `BUILDER_TREES_FROM_POOL`,
  `TOOL_BUILD_SHARED_BY_CONTENT`, `CONTAINER_MISSING_PROGRAM_SUDO`, or an ident of its own.
- **Rejected**: `DISK_SWEPT_BY_AGE`: it says when a build is deleted; its ages could change with the mounts untouched.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it keeps a tree's cache from one builder to the next, inside one container.
- **Rejected**: `TOOL_BUILD_SHARED_BY_CONTENT`: it says when a tool is compiled and which tree takes it, wherever the builds lie.
- **Rejected**: `CONTAINER_MISSING_PROGRAM_SUDO`: it is about a program to install, and a build is not installed.
- **Taken**: this ident, one rule, as the mounts stand; nothing about them changed. The tool builds' missing
  mount (`why.md`) is 527 T80's.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-41-18Z/` - the cargo cache mounted, with files older than the container; the tool builds not
    mounted, their folder missing, none older.
- **Reopens**: the next new container starting without either cache.

## Some builder trees on the external drive (2026-12-28, S2737)

- **Weighed**: how the build folders are shared between the laptop's drive, held to 60 MB/s of writes for most of the day, and the new
  external one. A first attempt: `make rule-history` finds no earlier one. A mount for each tree; the whole cache outside; or one mount, and
  a link for each tree a setting names.
- **Taken**: the last (`outside_by_setting`), starting with b1, b2 and b5, 59% of the starts of b1 to b6 since 2026-12-27 12:00Z; and the
  drive on each build's line (`build_names_drive`). Of all builder trees' builds from then to 2026-12-29 00:00Z those three had 1848 of 5593
  (`measurements/by-tree.sh`): with more than six builders the start is a third of the builds, and the setting is what raises it.
- **Rejected**: a mount for each tree, since changing the share would remake the container; the whole cache outside, since the lane's and the
  checks' folders would stop with an unplugged drive; and copying a folder as it moves, since what the drive last took may be half written.
- **Reopens**: the same compiles no faster outside in like hours, when wear and free space decide; or a builder's build failed because its
  drive went away.

## The first new container with both mounts (2026-12-28, 532 T44)

- **Taken**: nothing changed. The trigger, a new container created, was looked at: both caches are mounted and hold files older than the
  container, so neither started empty.
- **Measurements**: a second run of its self-assessment.
  - `measurements/results/2026-12-29T04-50-18Z/` - both caches mounted; of the files counted, 16,949 of 17,762 in the cargo cache and 7,087
    of 7,329 in the tool builds are older than the container, so both were kept.
- **Reopens**: as above.

## How the share is judged, and the two drives by turns (2026-12-29, S2840)

- **Weighed**: a further attempt after S2737, not enough because nothing said how the setting's value is judged, and its `by-drive.sh`
  compares trees that did different work at different loads (1.52, 1.31 and 0.83 in three stretches of one day). The GM asked for a page of
  its own and the best split now; his candidate is every builder tree outside, the shared compiler cache and promotion on the laptop.
- **Taken**: `.settings/sheets/builds-outside.md`, its rule judged by `measurements/by-turns.sh`, the same compile on both drives by turns.
  By it the candidate stands; the session sets it.
- **Measurements**: the first run by turns, with the write limit on.
  - `measurements/results/2026-12-29T15-28-37Z/` - the middle compile took 16.1 s outside and 23.3 s on
    the laptop, the middle ratio of the rounds 0.85, outside slower in 3 of 10. In 5 minutes a write waited 62.1 ms on the image and 1.5 ms outside.
- **Rejected**: moving the shared compiler cache outside now: every tree's build would then hang on the drive that can be unplugged.
- **Reopens**: `by-turns.sh` with the limit off showing the external drive clearly slower; or a builder's build failed because the drive went away.

## The tools' targets on the external drive (2026-12-29, S2854)

- **Weighed**: a further attempt after S2737 and S2840, not enough because the setting moves builders' folders alone, and the
  tool builds wrote 3.8 of the image's 8.7 GB in five minutes. Some of the 3.8 was the script's: it counted a program once for each of its links.
- **Taken**: `tool_targets_outside`, after writing less (`TOOL_BUILD_SHARED_BY_CONTENT.kept_build_linked`). `measurements/drive-writes.sh` counts a
  linked file once and names the new folder.
- **Rejected**: the whole of `l7r-tools`, or the store, outside: calls would stop with an unplugged drive. The old folders copied over: most of
  their 15 GB is state that later builds replaced.
- **Reopens**: develop's tools stamped failed for the drive's sake, or a drive that hangs a build and does not fail it.

## Promotion's and validation's folders may stand outside, and a lost drive is no red (2026-12-29, S2855)

- **Weighed**: a further attempt after S2737 and S2840, not enough because the drive was looked for only between two builders, so S2737 left the
  runners' folders inside, where they would not stop with the drive. S2854, the same day, moved the tools' folders. The GM asked that all may
  run outside if that measures better, and on the laptop when they must.
- **Taken**: the setting may name `land`, `check` and `check-develop`; the drive is looked for before each run; and a run that the drive
  went away under is made again on the laptop's (`lost_drive_is_no_red`), a builder's too, with no new handout.
- **Measurements**: whether promotion's compiles are slower there
  - `measurements/results/2026-12-29T16-17-10Z/` - `by-turns.txt`: a crate that promotion compiles, 33.7 s outside and 32.1 on the laptop, the middle
    ratio of the rounds 1.16, outside slower in 5 of 10: not slower by the sheet's rule, and no faster. The share is left as it was.
- **Rejected**: the look inside cargo's run alone: a gate has other steps, and its reds would be placed on changes before the second run.
- **Reopens**: a red charged to a change whose attempt names a disk's error; or a hang on a dead drive that a watchdog did not end.

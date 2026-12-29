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

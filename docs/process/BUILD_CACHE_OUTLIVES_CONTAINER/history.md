## The cargo cache on the host (2026-11-28, commit `3c35ba993e`)

- **Weighed**: the cargo cache on the container's own disk, or in a folder of the host. The GM's words are in that commit's message; no
  feature or task records them.
- **Taken**: the host's folder, `.cargo-cache` (`caches_on_host_mount`).
- **Reopens**: a new container that starts with an empty cargo cache nobody emptied.

## The tool builds beside it (2026-12-17, commit `d7685a5be3`; 489 T01)

- **Weighed**: the tool builds, 2.1 GB that day, left on the container's disk; the cache paths changed in the repository; or a second mount.
  Two sessions weighed it in messages to each other. The commit names the GM, and no words of his on it were found.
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
- **Taken**: this ident, one rule, as the mounts stand; nothing about them changed. The tool
  builds' folder was missing at the first run and made, empty, two hours later; what is left is filed as 527 T80.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-41-18Z/` - the cargo cache mounted, with files older than the container; the tool builds not
    mounted, their folder missing, none older.
- **Reopens**: the next new container starting without either cache.

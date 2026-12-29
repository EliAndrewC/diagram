- `sh kept-caches.sh`, run in the container from anywhere, prints a line a cache: mounted or not, its folder in the main checkout there or
  not, its files, and those older than the container, by `/run/.containerenv`, which is written when a container is created.
- The bounds: files are counted four folders deep, so the counts are a sample and not the cache's size. A build made again since the
  container began counts as new, so a small number of older files still shows the cache was kept; none at all shows that it was not, or
  that every file has been written again since.
- `by-drive.sh <from> <to>` prints the builds of a stretch by the drive each wrote to (`build_names_drive`), then the same compiles on the
  two drives side by side and the middle of their ratios.
- The bounds: a stretch must lie within one state of the laptop drive's write limit, whose hours the script's head gives. A unit is compared
  only where both drives built it in the stretch, and its seconds hold its wait for the processor too, so compare like loads.
- `by-drive.sh <from> <to> builders` reads the green builds of the builders' own trees alone, the fairer reading.
- `by-turns.sh [<rounds>] [<crate dir>]` compiles one crate on each drive by turns, under one load and with no compiler cache: what settles
  whether a drive is slower. Its bounds: one crate of middle size, its libraries built and in memory. It takes a compiler place.
- `drive-writes.sh [<seconds>]` says what each drive was asked to write, how long a write waited and which folders it was; with no
  argument, since the machine started, as TB a day. Its bounds: the head of the script.
- `by-tree.sh <from> <to> [<tree> ...]` prints the builds of a stretch by their tree, and how many the trees named had: what a share of
  `builds-outside` would send to the external drive.

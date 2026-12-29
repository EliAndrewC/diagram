Every builder and every gate run compiles these crates, so one setting is paid for many times a day, and what it buys is seldom what it
seems to.

- `own_crates_unoptimized`: the lane, land and task crates' clean test build took 792 s at opt-level 2 and 159 s at 0, and their suites,
  which mostly wait on git, ran no slower (1.02, 1.02 and 1.09 times as long). An outside library is compiled once and then kept.
  - The map crates are at 2 because their tests are geometry: unoptimized, the hamlet stages' tests took about 17.6 minutes
    (1,058 s, and 7 s at 2 with their slowest loops mended too: 2026-11-07, commit `3ea80f0113`). Neither
    trial of level 0 measured them.
  - The guard's crates stood at 2 because a test held the guards run at a session's stop to one second in its own build. That test asks the
    shipped guard now. Seven of the eight took 1,185 s of processor to compile from nothing at 2 and take 170 at 0, for suites 7 s dearer
    together; the eighth, `karo_guard_command_rules`, took 115 to 145 and takes 18.
  - `minijinja` is at 0 because the status line's template alone runs in it, once a refresh, so its compile is what it costs.
  - The crates the guard shares with the gate are at 0, though their tests were measured at about three times the processor time there
    and the guard's at about twice. Whether to raise them is an open task.
- `no_debug_info`: without it the guard's test build was 399 MB against 693 MB, its build and test times within the noise. A panic's
  place and the coverage report do not come from debug information. What is lost is the file and line in a backtrace, which nothing
  here turns on, and a debugger's view of the source.
- `tools_incremental`: a one-line edit of a gate crate rebuilt the whole program in 8 to 45 s under cargo's release profile, and in 1.1 to
  2.6 s with incremental compilation, the program no slower. The release profile was left alone because the hamlet engine built in it
  then; that engine builds in `tool` now, and no source says whether the split is still wanted.
- `linked_by_lld`: it linked the gate's test programs in 4 s where the system's linker took 27 to 61 s. The path is named because Rust
  before 1.90 does not link with it by default. There is one file because builds sharing a target directory must share their flags.
- `one_feature_set`: cargo joins features over what one call selects, so one crate naming another set has the library, and every
  library above it, compiled again, and nothing says so. After an edit of the gate's core, 17 of 75 compiles were such repeats, and 0 of
  58 once the sets were one. Two sets of `aho-corasick` had 36 libraries built twice.
  - The mend is a line in `[dev-dependencies]`, which a production build does not read, or for an outside library its features by name.
  - A test reads an environment of its own thread, a program the process's. While a feature told the two apart, on for the guard's tests
    and off for the gate's, the crates both share were compiled twice: 32 to 77 minutes in 6.7 hours to 2026-12-26. A process that
    cannot be placed is a program, since one that read an empty environment would judge by none of its settings and say nothing.
  - `embed` and `building_maps` each build a program of their own, sharing no build with a gate crate.
  - The guard's outside libraries were not judged, until a crate split out below the guard's base lost a feature of `memchr` that the
    base names, and each build of it alone compiled `serde_json` and `fancy-regex` another way. They are judged within the guard.
  - The scan of our own crates reads the manifests, so it does not see a feature named on the command line, as `counters` is. The run's
    own line goes by what cargo built, so it sees any split between those two builds.
- `unchanged_from_cache`: a tree starts behind or ahead of where it last stood, and each builder compiled again what had moved. A build that is
  served took 61% less CPU and one that found nothing 14% more, so the cache breaks even at 19%, and a task's own crates, which no other
  tree has, are not looked for.
  - Promotion fills it because the trees start from the commit it moves `develop` to. Its tests need the libraries below what changed; a
    builder's need those above as well, so the rest are compiled there on purpose. They come after the tests, so that a red batch costs none.
  - A crate with its tree's path compiled in is never shared: a tree was once served one, and its test read another tree's files.
  - A crate's key holds the bytes of its libraries, and a library names the files it came from. One library compiled without the one path is
    another library than every other tree's, and so is each crate built on it.
  - What cargo says of its own call is no part of the key. With it, a library filled by its name was another entry than the one a build that
    only depends on it looks for: 38 of 76 were served, and 76 of 76 without it (`measurements/2026-12-26/standalone-s1947-filled-cache/results.md`).
  - The compiler writes one text in other bytes over its kept state, so a copy a task compiled for itself made every crate built on it miss, for each later
    task in that tree (`measurements/2026-12-27/standalone-s2118-own-copies/results.md`). It is given up only where promotion noted its text: elsewhere the
    cache may not have it, and the builder would compile it again.
  - A library that does not compile in the fill fails nothing: the batch's tests have passed, and the tree that needs it says so.
  - Each compile stays cargo's own descendant, on the build's own places, and ends with the build.
  - Back-out: `echo off > ~/.cache/karo-build-slots/shared-build`.
- `few_lints_allowed`: clippy with both sets denied took the place of the Python linter.
  - `similar_names` and `case_sensitive_file_extension_comparisons` were 7 of the 46 places the automatic lint fix left over four days,
    each a builder's work by hand for no reader's gain: the tree's own files are all named in lower case.
  - The two `missing_` lints read documentation comments, which this code does not use.
  - No source says why the guard's crates and `l7r_phases` keep a table of their own and do not take the workspace's.
  - A site's exception needs a reason because `allow_attributes_without_reason` is denied too.

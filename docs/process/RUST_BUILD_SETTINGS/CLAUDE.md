The Rust workspace's build and lint settings are set by what each was measured to cost, and an exception is named

They stand in `rust/Cargo.toml`, in the lint table of a crate that keeps its own, and in `.cargo/config.toml`. A build setting is
changed on a timed trial of both sides, the compile and the run.

- `own_crates_unoptimized`: test builds (`[profile.dev]`) compile the workspace's own crates at opt-level 0 and outside libraries at 2.
  Named exceptions: the map crates `l7r_phases` and `l7r_mode_a` and the guard's own crates at 2, `minijinja` at 0. A new crate is at 0
  unless its tests are its own computing; a crate split from the guard takes the guard's entry.
- `no_debug_info`: test builds carry no debug information, `debug = 0`.
- `tools_incremental`: the gate's and the guard's programs and the hamlet engine build in `[profile.tool]`, cargo's release profile with
  incremental compilation on and `minijinja` at 0. `[profile.release]` stays cargo's own; the hamlet's work-budget count alone uses it.
- `linked_by_lld`: every build links with the toolchain's `rust-lld`, its path named in the one `.cargo/config.toml` at the root.
- `one_feature_set`: a library is compiled with the same features whichever crate's test build asks for it. A crate names an outside
  library only as `{ workspace = true }`. A scan of `l7r-gate check tree-scans` fails on a split and names the mend, and
  on code compiled only where `testkit` or `test-env` is off: a builder's own program or guard has it on. Apart on purpose:
  `test-env` of the guard's shared crates, one set within the guard's family alone and refused in any other crate's test build; and the
  outside libraries of `embed` and `mode_a`, not judged. The gate's (its programs' too) and the guard's are judged, each within its own
  family.
  Where work changes a `Cargo.toml` under `rust/`, `make builder-checks` asks it of our own crates before anything compiles
  (`l7r-gate check feature-sets --delta`), and refuses the splits that change makes, not one that stood before it.
  A test run says `BUILT TWICE` where a crate's own build compiles again what its family's joined build had made, naming the library and
  the features that differ. It is a line, never a red.
- `first_build_shared`: a task's first wide build in its pool tree is served what other trees compiled at the same content, from one
  cache (sccache, pinned), and no later build is. Every compile in a tree a task holds writes one path for the tree and its target
  directory, so that trees' libraries are the same. A trial: kept only where over 19% of a day's compiles are served.
- `few_lints_allowed`: every crate denies clippy's `all` and `pedantic` sets. Four pedantic lints are allowed: `similar_names`,
  `case_sensitive_file_extension_comparisons`, `missing_errors_doc` and `missing_panics_doc`. Any other exception is made at its site,
  with a reason. The guard's crates and `l7r_phases` keep a lint table of their own, which must hold the workspace's words.

A split feature set and a broken lint are refused, and a linker path that is not the toolchain's. Cargo takes every other setting as
written: no check refuses a changed value or a lint table that differs. One escape, `one_feature_set`'s: a named row of the scan (`APART`), for a feature that must
differ by design, as `test-env` does. Any other split is mended in the manifest.

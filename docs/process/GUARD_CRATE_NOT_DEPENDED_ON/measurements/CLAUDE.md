- The manifests read and the dependents found, and how often the check has run and refused, by the commands in a run's
  `commands.txt`, run from the repository root.
- The bounds: the usage log counts runs, not tasks, and names no crate. A refusal may be a test of the check. The count of crates a
  hook edit rebuilds is not taken again here, since it needs a build.

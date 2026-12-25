One build reads another tree's records: a hook's gate reads the coordinator's switches, and the lane's runner reads them for every tree.
Each looks at a path fixed when it was built, so once a layout moves a record, a build made before the move finds nothing there. Read
as unset, a missing record makes a suspended hold refuse work, or the runner work from the wrong hand-in base, and nothing points at the
missing file.

- `never_read_as_unset`: every tree of this project tracks its records, so a missing one was moved or deleted, and what was set in it is
  unknown.
  - It stops at a tree holding the workspace manifest, `rust/Cargo.toml`, because the tools are built from that file; the scratch trees of
    the tests hold none and go on reading a missing record as unset, with no fixture changed.
  - The list of the knobs, `knobs.json`, is outside the rule: it holds what may be set, not what was. A coordinator's tree older than
    the build may have no list, and the rows compiled into the tool then serve.
  - Where the code falls short: the claims carry reads a missing `switches.json` as `report`, the scheduling policy reads its missing
    record as the default order, the hold of `make tick` reads a missing `step-back.json` as on, and the shell's choice of tools
    (`tools_develop`) reads a missing `switches.json` as not staged. None of them says so.
- `rule_kept_meanwhile`: a file that is gone may have held either state. The step-back is a hold the GM asked for, and `open` is the state
  in which the research rules bind, so nothing is set aside on a guess. At `clean` the claims gate refuses every open finding; at `report`
  it refuses only owed claims and faults of form, so `clean` holds the more in force. The port's committed state is the one in force when the file
  was deleted; where the layout moved the committed file too, it reads `rust-only`, the
  state of a switch never set. No source says why that one and not `integrated`.
  - A reader that needs no answer gives none: the knobs' reader refuses, and the lane's step ends before any batch or tick.

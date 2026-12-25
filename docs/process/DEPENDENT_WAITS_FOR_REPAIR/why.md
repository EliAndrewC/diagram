Run without the change it was built on, a sound hand-in is red for what is missing. It would be ejected for that, and a builder sent to
mend work that has nothing wrong with it.

- `held_where_it_stands`: the work is right and comes back by itself once the repair is in. A base that held the revert was built
  without the change, so nothing is missing from it.
- `read_from_its_base`: a hand-in can rest on a change its task line never named, and the base holds it either way. The hand-in
  writes the list because the record of the base goes when the tree is released.
- `nothing_passes_it`: a snapshot through the ejected change holds its red, and one through the revert lacks what the hand-in needs. The
  price is that `develop` waits on the repair for all the work behind, sound or not.
  - A batch for `main` carries each change by its own diff, so a hand-in without what it was built on would stop in conflict there. A
    change whose repair is in the same batch is carried ahead of the hand-in instead.
  - A stop that would leave promotion on a red already mended further on is carried on through the mend, and can pass a waiting hand-in,
    which is then charged with nothing: `LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair`, weighed there.
- `documents_wait_for_nothing`: no check compiles, runs or declares it reads such a file, so none can be red for what is missing. The
  settings under `docs/` are read by the tools, and a declared document by a test, so those wait.
  - The line is drawn by where a file lies. A test that reads a document its manifest does not declare is not seen.
- `lifted_by_repair`: a repair that was itself taken out brings nothing back, while one left standing on `develop` does.
  - The moot by change is for an ejection held for the round arbiter, which files no repair to name, and for a change whose repair was
    ruled away though its revert stands. The session's reason is its only evidence.
- `unreverted_waits_too`: with no revert, every snapshot through the change is red until the mend is on top of it, and that red
  can be charged to a change behind it.

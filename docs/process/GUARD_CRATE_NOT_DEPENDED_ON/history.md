## The guard's dependents are cut, and kept cut (2026-11-21, 451 T58, 451 T66)

- **Weighed**: leaving the gate's crates on the guard, or splitting out what they read of it, which pays only if edits of a hook
  outnumber edits of the shared code (451 T58); then leaving the split unpinned, or refusing a manifest that undoes it (451 T66).
- **Taken**: the split, since 246 of the 520 edits to the guard's non-test code since 2026-11-01 were to a hook alone and 169 to the
  shared code; then `no_dependent`, `every_manifest_read`, `guard_exempt` and `shared_crate_instead`, for `why.md`'s reasons. The check
  read the 35 manifests of that day in 0.01 to 0.02 s.
- **Rejected**: an exemption for the binaries that ship the guard, which 451 T66's line allowed for, since none was found to depend on
  it; a listing by git, which misses an untracked crate that the workspace builds.
- **Reopens**: a crate that has to run the guard's own code and cannot take it from a shared crate.

## The shared crate becomes several (2026-12-18, 494 T40)

- **Weighed**: one shared crate, whose test build was the workspace's largest compile; several, each dependent naming those it uses;
  several behind one crate that re-exports them all.
- **Taken**: several, so `shared_crate_instead` names the crate that holds the piece. Later splits (497 T93, 499 T90, 499 T97,
  519 T28) only added names to the refusal's list.
- **Rejected**: the one re-exporting crate, which gives back what the split saves in rebuilds.
- **Reopens**: a refusal that names no shared crate holding the piece asked for, where one does.

## The guard's families are held as the guard is (2026-12-19, 494 T41)

- **Weighed**: with the guard split into families, holding its own package name alone, or each family's too.
- **Taken**: each family's too, in `no_dependent`, with their manifests under `guard_exempt`. The three families became seven when
  501 T46 and 501 T94 each split one in three, and the list grew with them.
- **Rejected**: the guard's name alone, which would let a crate depend on a family and be rebuilt by its hooks unrefused.
- **Reopens**: a family split off whose name the check's list lacks.

## How the decision is measured (2026-12-24, 522 T10)

- **Weighed**: counting again the crates that a hook edit rebuilds, or counting the dependents the check finds and its refusals.
- **Taken**: the dependents and the refusals. With no dependent the rebuild stays in the guard's crates, and the count needs no build. The
  form that `why.md` says passes unseen under `no_dependent` is a fault of the code, filed as 522 T97.
- **Rejected**: the rebuild count at each run, which needs a build of the whole workspace.
- **Reopens**: a hook edit seen to compile a crate outside `rust/guard/` while the check passes.
- **Measurements**:
  - `measurements/results/2026-12-24T08-26-05Z/`: 87 manifests read, no dependent; 1 refusal in 1,144 recorded runs since 2026-11-21.

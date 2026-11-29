# 464 close-out: seven open boxes over work already on main

Verified on the tree at develop (68eea51394), 2026-11-29.

| task | commit | evidence checked |
|---|---|---|
| T18 | (landed earlier, unnamed) | `dev/audits/tier-review-diff-cap.md` line 14 reads `covers: DIFF_CAP` |
| T23 | 0e16c8857e | `rust/guard/shared/src/tiers.rs` module doc now says "Every value is built ... Each knob's audit entry is under `dev/audits/`"; grep for `unbuilt` and `NOT YET BUILT` finds nothing |
| T26 | b60c89c25c, 0a4e6125ff | `rust/guard/shared/src/tool.rs` has `fn taken` (line 332) and `fn within_by` (line 360) returning `io::Result`; b60c89c25c "a flock child that could not be started is an error, not a lock held" |
| T34 | (plan stubs) | `make plan-section` shows exactly one `### T23`, one `### T24` and one `### T26` stub header each (plus one Approach part each) |
| T39 | 809997ce39, 2987b43239 | `make crate-checks CRATE=rust/gate/crates/lane`: cover clean; `make crate-checks CRATE=rust/gate/crates/land`: cover clean (rebuilt and re-run) |
| T47 | 809997ce39, 2987b43239 | `make crate-checks CRATE=rust/gate/crates/lane`: cover clean |
| T49 | 809997ce39, 2987b43239, 32b3bd9a15 | `make crate-checks CRATE=rust/gate/crates/measure`: cover clean; `rust/guard/shared`: cover clean; the `tool.rs` flock test red under load made deterministic by 32b3bd9a15 (repair r35, `flock -u` before the retake) |

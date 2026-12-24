A crate that depends on the guard is compiled again at every edit of a hook, with everything built on it. While the gate's crates, the
building-map engine, the browser and the embedder depended on it, touching one hook compiled 32 crates; once they took what they
needed from a shared crate, it compiled 1 (both measured 2026-11-21). One new dependency would bring the cost back, and nothing else
would fail.

- `no_dependent`: a family is held as the whole guard is, since a hook edit rebuilds a dependent of either. Only a direct
  dependency is looked for: an indirect one needs some manifest under `rust/` to name the guard, and that one is refused. A rename is
  read through `package` alone because cargo refuses a path dependency under any other name. The check stands in `make static`, so a
  builder's own first checks do not show it. The code falls short in one form: a dependency written as a dotted key outside its table's
  header (`dependencies.l7r_guard = ...` at the top of the file), or as an inline `dependencies = { ... }`, passes unseen.
- `guard_exempt`: the guard is built of its families, so its own manifests must name them. Nothing else needs an exemption: the hook
  launcher and the hook benchmark build the guard's binary by its package name (`-p l7r_guard`), with no dependency.
- `every_manifest_read`: the files are walked and not listed by git because the workspace builds an untracked crate too. The walk stops
  at `rust/` because no manifest under `tests/` or `scripts/` named the guard when the check was written. No source explains why
  `target`, hidden and linked directories are left out.
- `shared_crate_instead`: the shared crates hold what both sides read, so an edit there does rebuild the gate's crates. That is why a
  piece moves there only when a crate outside the guard needs it. The refusal lists the shared crates by name.

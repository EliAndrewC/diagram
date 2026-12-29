A crate that depends on the guard is compiled again at every edit of a hook, with everything built on it. While the gate's crates, the
building-map engine, the browser and the embedder depended on it, touching one hook compiled 32 crates; once they took what they
needed from a shared crate, it compiled 1 (both measured 2026-11-21). One new dependency would bring the cost back, and nothing else
would fail.

- `no_dependent`: a family is held as the whole guard is, since a hook edit rebuilds a dependent of either. Only a direct
  dependency is looked for: an indirect one needs some manifest under `rust/` to name the guard, and that one is refused. A rename is
  read through `package` alone because cargo refuses a path dependency under any other name. The check stands in `make static`, so a
  builder's own first checks do not show it. A dotted key outside its table's header (`dependencies.karo_guard = ...`), an inline
  `dependencies = { ... }` and a quoted `"package"` are each held as the plain form is, since cargo builds the same dependency from
  all of them. A name spelled with a unicode escape (`"karo\u005fguard"`) still passes: nobody writes one by accident.
- `guard_exempt`: the guard is built of its families, so its own manifests must name them. The shared crates are not exempt: the
  crates outside the guard build on them, so a shared crate naming the guard would make those rebuild at every hook edit again.
- `every_manifest_read`: an untracked manifest is read because the workspace builds its crate. The walk stops at `rust/` because
  no manifest under `tests/` or `scripts/` named the guard when the check was written. No source explains why `target`, hidden
  and linked directories are left out.
- `shared_crate_instead`: the shared crates hold what both sides read, so an edit there does rebuild the gate's crates. That is why a
  piece moves there only when a crate outside the guard needs it. The refusal lists the shared crates by name.

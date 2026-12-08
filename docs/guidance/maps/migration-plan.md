# Migrating the diagram project from hand-authored maps to scripted generation

*A standing project plan, not a spec-kit feature. Individual conversions ARE spec-kit features; this
document says which ones exist, what order they go in, what "done" means for each, and the rules a
conversion has to obey. **Update the status table in section 4 as part of finishing any conversion**
- a plan nobody updates is worse than no plan.*

**Load this file when:** you are about to convert a map type to scripted generation, you are picking
up this project cold, or you are deciding whether a diagram request should be hand-authored or
generated.

**Status: hamlet tier converted (one archetype of five). Everything above hamlet is hand-authored -
and the whole hand-authored pool is FROZEN as of 2026-08-16 (section 2): exhibits, not maintained
artifacts.**

**THE FREEZE IS VISIBLE IN THE LAYOUT (feature 161).** The pool is two trees, each `<tree>/<tier>/<map>/`
with one folder per map, so a frozen exhibit and a live scripted map never sit side by side:

| tree | holds | regenerated | renders |
|---|---|---|---|
| `pool/` | the scripted hamlets + the hand-drawn Mode A sheets | every run | derived, gitignored |
| `legacy-hand-authored-pool/` | the frozen hand-authored Mode B maps | **never** | not tracked (feature 178); the mirror's copies are the exhibit |

`pool/villages/`, `pool/towns/` and `pool/provincial-cities/` no longer exist - every map they held
was frozen. **A CONVERSION NOW MOVES A MAP BETWEEN TREES**: `git mv` its folder from
`legacy-hand-authored-pool/<tier>/<map>/` to `pool/<tier>/<map>/`, and its renders become derived
and ignored automatically - there is no ignore line to add or delete either way, because the rules
are per-tree patterns. See section 5, criterion 4.

---

## Parts

This file is split by its own headings into 2 parts, each within the 20,000-byte bar (484 T35); a section is read in the part that holds it:

- [part-1.md](migration-plan/part-1.md): 1. What is being converted; 2. Why - the case, with numbers; 3. The two axes; 4. Status; 5. The unit of work: one conversion = one spec-kit feature; 6. Rules the conversion obeys - each one paid for
- [part-2.md](migration-plan/part-2.md): 7. Iteration cost - measured, dated, and tracked; 8. Order of work; 9. Vocabulary

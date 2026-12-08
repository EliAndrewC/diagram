"""472 T01 (d): is docs/guards.md's knob record complete (451 plan D14)?

D14: each constant carries `GUESS` and the spec's reason at its point of change, and docs/guards.md records the knob (knob,
value, label, the data that retunes it). This lists every module-level `const` of the tooling crates (rust/guard, rust/gate)
whose own doc comment (the comment lines directly above it, or its line) says GUESS, marks the ones whose comment names
feature 451, and says whether docs/guards.md names the constant.

Usage (from the tree's root): python3 -I docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-01/472-t01-close/knobs.py
"""
import os, re

CONST = re.compile(r"^\s*(?:pub(?:\([a-z]+\))?\s+)?const\s+([A-Z][A-Z0-9_]+)\s*:\s*([^=]+)=\s*(.+?);?\s*$")
guards = open("docs/guards.md").read()
rows = []
for root in ("rust/guard", "rust/gate"):
    for dp, dn, fn in os.walk(root):
        if "/target" in dp or "/tests" in dp:
            continue
        for n in fn:
            if not n.endswith(".rs") or n == "tests.rs":
                continue
            p = os.path.join(dp, n)
            lines = open(p, errors="replace").read().split("\n")
            for i, line in enumerate(lines):
                m = CONST.match(line)
                if not m:
                    continue
                j = i - 1
                doc = [line]
                while j >= 0 and lines[j].strip().startswith(("//", "#[")):
                    doc.append(lines[j])
                    j -= 1
                text = "\n".join(doc)
                if "GUESS" not in text:
                    continue
                name = m.group(1)
                in451 = bool(re.search(r"\b451\b", text))
                named = bool(re.search(r"\b" + re.escape(name) + r"\b", guards))
                rows.append((p, i + 1, name, m.group(3).strip()[:30], in451, named))
print("| constant | value | file:line | names 451 | in docs/guards.md |")
print("|---|---|---|---|---|")
for p, ln, name, val, in451, named in sorted(rows, key=lambda r: (not r[4], r[5], r[0])):
    print(f"| `{name}` | {val} | {p}:{ln} | {'yes' if in451 else 'no'} | {'yes' if named else 'NO'} |")
t = len(rows)
f451 = [r for r in rows if r[4]]
print(f"\nGUESS constants: {t}; in docs/guards.md: {sum(r[5] for r in rows)}; naming 451: {len(f451)}, "
      f"of them in docs/guards.md: {sum(r[5] for r in f451)}")

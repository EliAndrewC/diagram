"""468 T15: count distinct lint errors before and after clippy --fix, per batch, from replay.sh's JSON."""
import json
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])


def diags(path):
    out = {}
    if not path.exists():
        return out
    for line in path.read_text().splitlines():
        try:
            m = json.loads(line)["message"]
        except (ValueError, KeyError):
            continue
        if m.get("level") not in ("error", "warning"):
            continue
        code = (m.get("code") or {}).get("code")
        if not code:
            continue  # "could not compile" summaries carry no code
        spans = [s for s in m["spans"] if s.get("is_primary")] or m["spans"]
        s = spans[0] if spans else {}
        # machine-applicable suggestion anywhere in the children
        apps = set()
        for c in m.get("children", []):
            for sp in c.get("spans", []):
                if sp.get("suggestion_applicability"):
                    apps.add(sp["suggestion_applicability"])
        key = (code.replace("clippy::", ""), s.get("file_name"), s.get("line_start"))
        out.setdefault(key, set()).update(apps)
    return out


rows = []
tot_b = tot_a = tot_m = 0
for d in sorted(p for p in ROOT.iterdir() if p.is_dir() and p.name.startswith("lane-")):
    b = diags(d / "before.json")
    a = diags(d / "after.json")
    mended = [k for k in b if k not in a]
    new = [k for k in a if k not in b]
    tot_b += len(b); tot_a += len(a); tot_m += len(mended)
    print(f"{d.name}: before {len(b)} after {len(a)} mended {len(mended)} new {len(new)}")
    for k in sorted(b):
        state = "MENDED" if k in mended else "left"
        print(f"   {state:6} {k[0]:45} {k[1]}:{k[2]} applicability={sorted(b[k]) or ['none']}")
    for k in new:
        print(f"   NEW    {k[0]:45} {k[1]}:{k[2]}")
print(f"TOTAL: before {tot_b} after {tot_a} mended {tot_m}")

# The entries of untested_by_design in docs/process/*/ident.json that no code citing the decision calls for: each test they cover stands in a
# file that only states a rule of it on Asserts lines (python3 -I entries.py <tree>). It follows `owing` and `asserts_alone` of
# rust/gate/crates/process_checks/src/checks/process_idents/tested.rs and the paths of rust/gate/crates/comments/src/test_files.rs.
import glob, json, os, re, subprocess, sys
R = sys.argv[1]
EXT = {"csv","html","json","jsonl","log","md","png","py","rs","sh","svg","toml","tsv","txt","yaml","yml"}
files = [f for f in subprocess.run(["git","-C",R,"ls-files","-z","-co","--exclude-standard"],capture_output=True,text=True).stdout.split("\0") if f and not f.startswith("specs/")]
fs = set(files)
T = {}
def text(f):
    if f not in T:
        try: T[f] = open(f"{R}/{f}", errors="replace").read()
        except OSError: T[f] = ""
    return T[f]
W = re.compile(r"[A-Za-z0-9_]+")
RU = re.compile(r"(?<![A-Za-z0-9_])([A-Z][A-Z0-9_]*)\.([a-z][a-z0-9_]*)(?![A-Za-z0-9_])")
idents = {os.path.basename(os.path.dirname(p)): p for p in glob.glob(f"{R}/docs/process/*/ident.json")}
cites, rules = {}, {}
for f in files:
    if not (f.endswith((".rs",".sh",".mk",".py",".js",".toml",".yml",".json",".jsonl",".md")) or "." not in os.path.basename(f)): continue
    t = text(f)
    for l in t.split("\n"):
        if "PROCESS:" in l:
            for w in W.findall(l.split("PROCESS:",1)[1]):
                if w in idents: cites.setdefault(w,set()).add(f)
        for n, r in RU.findall(l):
            if n in idents and r not in EXT:
                a = l.lstrip("/# ").startswith("Asserts ")
                rules.setdefault(n,{}).setdefault(f,[]).append(a)
def test_files(code):
    out = set()
    for f in code:
        if f.startswith("rust/guard/") and "src/guards/" in f:
            g = f.split("src/guards/",1)[1].split("/")[0].removesuffix(".rs").replace("_","-")
            out.add(f"tests/hooks/test-{g}.sh")
        if not f.endswith(".rs"): continue
        if "#[test]" in text(f): out.add(f)
        parent, name = os.path.split(f[:-3])
        mod = parent if name in ("mod","lib","main") else f[:-3]
        out.add(mod + "/tests.rs"); out.add(f"{parent}/tests/{name}.rs")
        out |= {x for x in rs if x.startswith(mod + "/tests/")}
    return {x for x in out if x in fs}
rs = [f for f in files if f.endswith(".rs")]
total, cand = 0, []
for n, p in sorted(idents.items()):
    ent = json.load(open(p)).get("untested_by_design") or []
    total += len(ent)
    c = cites.get(n,set()); ru = rules.get(n,{})
    owing = test_files(c | {f for f, a in ru.items() if f.endswith((".rs",".sh",".mk")) and not (all(a) and f not in c)})
    allt = test_files(c | set(ru))
    for e in ent:
        t = e["tests"]; file = t.split("::")[0]
        hit = [f for f in allt if f == file or f.startswith(file.rstrip("/") + "/")]
        if not any(f in owing for f in hit): cand.append((n, t, len(hit)))
print(f"{total} entries, {len(cand)} that no citing code calls for, in {len({c[0] for c in cand})} decisions")
for n, t, _ in cand:
    print(f"{n}: {t}")

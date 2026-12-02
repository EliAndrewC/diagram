#!/usr/bin/env python3
"""472 T07: which crates' cover-binary key (rustc/kept.rs run_key, tag cover-binary) could have stood across consecutive lane
cover runs, from git alone. The key = the instrumented binary's sha256 + every input `inputs(.., Reads::Tests, ..)` keeps after
run_key's filter: non-.rs files of the crate's own and path-depended crate dirs, the WORKSPACE files, and any path under its
declared `reads` (rs or not, dev/idle-log/ excluded). For each pair A->B it prints, per crate: input-moved (the key moves whatever
the binary does), rs-moved (an .rs file of its own or depended crates changed: the binary MAY change), or neither.
usage: 472-t07-key-inputs.py <repo> <A> <B>"""
import re, subprocess, sys, os
repo, a, b = sys.argv[1:4]
WORKSPACE = {"rust/Cargo.toml","rust/Cargo.lock",".cargo/config.toml","clippy.toml","rust/clippy.toml","rust-toolchain","rust-toolchain.toml"}
RECORDS = ("dev/idle-log/",)
def git(*args): return subprocess.run(["git","-C",repo,*args],capture_output=True,text=True,check=True).stdout
manifests = [m for m in git("ls-tree","-r","--name-only",b,"rust").split() if m.endswith("Cargo.toml") and m != "rust/Cargo.toml"]
text = {m: git("show",f"{b}:{m}") for m in manifests}
d = lambda m: os.path.dirname(m) + "/"
def declared(m):
    s = re.search(r"(?ms)^\[package\.metadata\.l7r\]\n(.*?)(?:^\[|\Z)", text[m])
    l = re.search(r"(?ms)^reads\s*=\s*\[(.*?)\]", s.group(1)) if s else None
    return re.findall(r'"([^"]*)"', l.group(1)) if l else []
def depended(m):
    found, todo = [], [m]
    while todo:
        at = todo.pop(); t = text[at]; parent = os.path.dirname(at)
        for o in manifests:
            if o != m and o not in found and f'"{os.path.relpath(os.path.dirname(o), parent)}"' in t:
                found.append(o); todo.append(o)
    return found
changed = git("diff","--name-only",a,b).split()
dirs = [d(m) for m in manifests]
owner = lambda p: max((x for x in dirs if p.startswith(x)), key=len, default=None)
under = lambda p, r: r == "." or p.startswith(r)
for m in sorted(manifests):
    mine = {d(m)} | {d(o) for o in depended(m)}
    dec = declared(m)
    moved_in, moved_rs = [], []
    for p in changed:
        own = owner(p) in mine
        indecl = any(under(p, r) for r in dec) and not p.startswith(RECORDS)
        if (own or p in WORKSPACE or indecl) and (not p.endswith(".rs") or indecl):
            moved_in.append(p)
        elif own and p.endswith(".rs"):
            moved_rs.append(p)
    kind = "input-moved" if moved_in else ("rs-moved" if moved_rs else "neither")
    print(f"{d(m)[:-1]}\t{kind}\t{len(moved_in)}\t{len(moved_rs)}\t{' '.join(moved_in[:3])}")

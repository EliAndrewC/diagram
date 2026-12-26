#!/usr/bin/env python3
"""494 T16: each workspace crate's normal dependencies on the workspace's crates, from the manifests (split.py's deps.json).
usage: deps.py <repo root> <out.json>"""
import glob, json, os, re, sys
out = {}
for f in glob.glob(os.path.join(sys.argv[1], "rust", "**", "Cargo.toml"), recursive=True):
    s = open(f).read(); n = re.search(r'(?m)^name = "([^"]+)"', s)
    if not n or "/target/" in f: continue
    d = re.search(r"(?ms)^\[dependencies\]\n(.*?)(?=^\[|\Z)", s)
    out[n.group(1)] = sorted(re.findall(r"(?m)^(l7r_\w+)", d.group(1))) if d else []
json.dump(out, open(sys.argv[2], "w"), indent=1)

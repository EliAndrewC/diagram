#!/usr/bin/env python3
"""Extract each clippy lint's declared Applicability from clippy's lint list page.

Usage: clippy-applicability.py <index.html> > clippy-applicability-1.87.json
Source page: https://rust-lang.github.io/rust-clippy/rust-1.87.0/index.html (the repo's toolchain is 1.87.0).
`cargo clippy --fix` applies only MachineApplicable suggestions; MaybeIncorrect / HasPlaceholders / Unspecified /
Unresolved ones it leaves, so those lints stay red after it.
"""
import json, re, sys

html = open(sys.argv[1], encoding="utf-8", errors="replace").read()
out = {}
arts = [m.start() for m in re.finditer(r'<article class="panel panel-default" id="', html)] + [len(html)]
for a, b in zip(arts, arts[1:]):
    seg = html[a:b]
    name = re.match(r'<article class="panel panel-default" id="([a-z0-9_]+)"', seg).group(1)
    app = re.search(r'label-applicability">([A-Za-z]+)<', seg)
    out[name] = app.group(1) if app else "Unresolved"
json.dump(out, sys.stdout, indent=0, sort_keys=True)

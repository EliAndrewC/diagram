#!/usr/bin/env python3
# Every commit of a window that made a crate of ours newly stand on another, by how many crates newly do; and the speed-ups past the line,
# each with what its landing made others compile (edit_cost.py's minutes a landing) beside the saving its task states (S2393).
#   python3 new_deps.py <tree> <since> <until>
import io, contextlib, sys
sys.argv = [sys.argv[0], *sys.argv[1:4]]
src = open(__file__.replace("new_deps.py", "crate_users.py")).read()
with contextlib.redirect_stdout(io.StringIO()): exec(src.split("speed = {}")[0])
seen = []
for line in git("log", "--no-merges", "--since", since, "--until", until, "--format=%H %cI %s", "--", "rust/**/Cargo.toml").splitlines():
    h, when, subject = line.split(" ", 2)
    now, was = at(h), at(h + "^")
    old, fresh = set(was[0].values()), set(now[0].values()) - set(was[0].values())
    for c in now[0].values():
        gained = above(now, c) - (above(was, c) if c in old else set()) - fresh
        if gained: seen.append((len(gained), len(above(now, c)), c, "new crate" if c in fresh else "", when[:16], subject[:70]))
seen.sort(reverse=True)
print(f"{len(seen)} crates newly stood on by one or more, {len({x[5] for x in seen})} commits; 10 or more: {sum(x[0] >= 10 for x in seen)}, 25: {sum(x[0] >= 25 for x in seen)}, 50: {sum(x[0] >= 50 for x in seen)}")
for x in seen[:30]: print(*x, sep=" | ")

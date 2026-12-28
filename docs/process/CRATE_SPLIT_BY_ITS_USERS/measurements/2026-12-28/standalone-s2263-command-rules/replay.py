#!/usr/bin/env python3
# One cut priced over any hours (S2263): `l7r_guard_command_rules` in two between whole guards, LOW below and the other five above.
#   python3 replay.py <tree> <git dir> <from UTC> <to UTC>
# Nothing is compiled. The model is S2237's cuts.py, whose reading of the logs and commits is run from beside this record; that
# one picks the best cut for the hours it prices, this one holds the cut fixed. Then two things cuts.py leaves out: the compiles of a
# task that edited not this crate but one that only the upper guards need, and the crates each half needs.
import collections, os, re, sys
here, args = os.path.dirname(os.path.abspath(__file__)), sys.argv[1:5]
sys.argv = ["cuts.py", *args, "10", "0"]
exec(open(os.path.join(here, "../../2026-12-27/standalone-s2237-test-programs/cuts.py")).read().split("def graph")[0])
CRATE, LOW = "l7r_guard_command_rules", {"gate_hooks", "guard_file_hooks", "make_only_hooks", "shell_check_hooks"}
SRC = dirs[CRATE] + "/src/guards/"

def half(f):
    return "low" if f[len(SRC):].split("/")[0].removesuffix(".rs") in LOW else "high"

lines, needs = collections.Counter(), {"low": set(), "high": set()}
for f in sh("git", "-C", tree, "ls-files", SRC).split():
    body = open(os.path.join(tree, f)).read()
    lines[half(f)] += body.count("\n")
    needs[half(f)] |= {c for c in re.findall(r"\b(l7r_\w+)::", re.sub(r"//.*", "", body)) if c in dirs}
total = sum(lines.values())

def below(crates):
    done, todo = set(), list(crates)
    while todo:
        c = todo.pop()
        if c in dirs and c not in done:
            done.add(c)
            toml = open(os.path.join(tree, dirs[c], "Cargo.toml")).read().split("[dev-dependencies]")[0]
            todo += [d.replace("-", "_") for d in re.findall(r"^(l7r[\w-]*) *=", toml, re.M)]
    return done

low, high = below(needs["low"]), below(needs["high"])
alone = high - low
print(f"{since} to {until}: builders' compiles {allmin:.0f} minutes; lines: low {lines['low']}, high {lines['high']}")
print(f"crates needed: low {len(low)}, high {len(high)}; by high alone: {' '.join(sorted(alone))}; by low alone: {' '.join(sorted(low - high)) or 'none'}")
was, spared, n, by_task = (collections.Counter() for _ in range(4))
for (c, t), s in spent.items():
    if c != CRATE:
        continue
    files = tasks.get(t, {"files": ()})["files"]
    parts = {half(f) for f in files if f.startswith(SRC)}
    small = t in tasks and 1 <= max(tasks[t]["n"]) <= most
    if parts:
        kind = "edits both halves" if len(parts) == 2 else f"edits {parts.copy().pop()} alone"
    else:
        own = {k for k, d in dirs.items() if any(f.startswith(d + "/src/") for f in files)}
        kind = "edits a crate high alone needs, none low needs" if own & alone and not own & low else "edits neither half"
    for x in s:
        body = max(x - FIXED, 0)
        if kind == "edits both halves":
            got = -FIXED
        elif kind == "edits low alone":
            got = body * lines["high"] / total
        elif kind == "edits neither half":
            got = 0
        else:
            got = body * lines["low"] / total - lines["low"] / 1000 * LIB
        for k in [kind, "in all"] + (["in all, 1-10 code lines"] if small and parts else []):
            was[k] += x / 60
            spared[k] += got / 60
            n[k] += 1
        by_task[t] += got / 60
for k in sorted(was):
    print(f"{k}: {n[k]} compiles, {was[k]:.1f} min, spared {spared[k]:.1f}")
print("most spared, by task: " + ", ".join(f"{t} {m:.1f}" for t, m in by_task.most_common(4)) + f"; tasks {len(by_task)}")
pct = 100 * spared["in all"] / allmin if allmin else 0
print(f"spared {pct:.2f}% of builders' compile minutes by the model; at the trial's rate of it (51 of 70) {pct * 51 / 70:.2f}%")

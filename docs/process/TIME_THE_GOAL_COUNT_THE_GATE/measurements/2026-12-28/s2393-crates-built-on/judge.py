#!/usr/bin/env python3
# The speed-ups whose edit reaches a crate that <line> or more are built on, each with what one landing of its crates makes others compile
# (edit_cost.txt's minutes a landing) beside the saving its task states; stopped soundly where that is more than a week of the saving (GUESS).
#   python3 judge.py <tree> <line>      reads crate_users.txt and edit_cost.txt beside it
import glob, os, re, sys
here, (tree, line) = os.path.dirname(os.path.abspath(__file__)), sys.argv[1:3]
cost = {}
for l in open(here + "/edit_cost.txt"):
    p = [x.strip() for x in l.split("|")]
    if len(p) == 5 and p[4][0].isdigit(): cost[p[0]] = float(p[4])
tally = {"sound": 0, "unsound": 0, "no figure": 0}
for l in open(here + "/crate_users.txt"):
    m = re.match(r"(\S+) 2026\S+ (.*?) \| ", l)
    if not m: continue
    over = [c.split()[0] for c in m[2].split(", ") if int(c.split()[1]) >= int(line)]
    if not over: continue
    f = [g for g in glob.glob(f"{tree}/specs/*/standalone-tasks/{m[1]}.md")]
    b = re.search(r"^benefit: ([\d.]+)", open(f[0]).read(), re.M) if f else None
    once = sum(cost.get(c, 0) for c in over)
    word = "no figure" if not b else "sound" if once > 7 * float(b[1]) else "unsound"
    tally[word] += 1
    print(m[1], ",".join(over), f"once {once:.0f} min; saves {b[1] if b else '?'} a day: {word}")
print(f"past {line}: {sum(tally.values())}", tally)

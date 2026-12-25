# The waits let-first.py saw: python3 count.py [HH:MM, UTC, the last start counted]. A wait runs from `priorities waiting` to `no priority
# waits`; it found another builder's build to hold back where a `paused` line stands between.
import pathlib
import re
import sys

last = sys.argv[1] if len(sys.argv) > 1 else "24:00"
waits = []
for i in range(1, 6):
    start = None
    for line in pathlib.Path(__file__).with_name(f"let-first-{i}.txt").read_text(errors="replace").splitlines():
        m = re.match(r"((\d\d):(\d\d)):(\d\d) (.*)", line)
        if not m:
            continue
        at = int(m[2]) * 3600 + int(m[3]) * 60 + int(m[4])
        if m[5].startswith("priorities waiting") and start is None:
            start, paused, said = at, False, m[1]
        elif m[5].startswith("paused"):
            paused = True
        elif m[5].startswith("no priority waits") and start is not None:
            if said < last:
                waits.append((at - start, paused))
            start = None
held = [s for s, p in waits if p]
print(f"{len(waits)} waits, {sum(s for s, _ in waits)} s; {len(held)} with a build paused, {sum(held)} s")

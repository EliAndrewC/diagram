"""passers.py on made-up waits whose answer is known: `python3 case.py` prints each reason wanted and got, exit 1 where they differ."""
import json, os, subprocess, sys, tempfile
from datetime import datetime, timedelta, timezone
start = datetime(2026, 1, 1, tzinfo=timezone.utc)
stamp = lambda m: (start + timedelta(minutes=m)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
# The minutes a wait began, joined its line and ended, its ticket and any other fields.
def wait(tree, t0, joined, t1, line, ticket, **more):
    since = (start + timedelta(minutes=joined)).timestamp()
    return {"ev": "Phase", "step": "slot-wait", "t0": stamp(t0), "t1": stamp(t1), "clone": f"/c/.worktrees/{tree}",
            "line": line, "places": 8, "ticket": ticket, "line_since": since, **more}
LONG, SHORT, FIVE = "0-4-2-8-111", "1-4-2-8-111", "0-4-2-5-111"
old = wait("b1", 0, 0, 40, "ordinary", LONG)
CASES = [
    ("a later build of its own line", [old, wait("b2", 5, 5, 15, "ordinary", LONG)], {"IN THE SAME LINE": 1}),
    ("the same, the long one begun under another count and moved", [{**old, "ticket": FIVE, "ticket_end": LONG}, wait("b2", 5, 5, 15, "ordinary", LONG)], {"IN THE SAME LINE": 1}),
    ("a short one", [old, wait("b2", 5, 5, 15, "short", SHORT)], {"another line: short": 1}),
    ("the same line, but the long one joined it later, after a build slot", [wait("b1", 0, 10, 40, "ordinary", LONG), wait("b2", 5, 5, 15, "ordinary", LONG)], {}),
    ("the same line, the later one's span the older", [wait("b1", 5, 5, 40, "ordinary", LONG), wait("b2", 0, 10, 15, "ordinary", LONG)], {"IN THE SAME LINE": 1}),
    ("the long one out of the line for its directory", [{**old, "left_line": True}, wait("b2", 5, 5, 15, "ordinary", LONG)], {"the long wait left the line for its directory": 1}),
    ("a wait that names no line", [old, {k: v for k, v in wait("b2", 5, 5, 15, "", "").items() if k not in ("line", "places", "ticket", "line_since")}], {"the same count, no reason in the marks": 1}),
]
red = 0
for name, waits, want in CASES:
    with tempfile.TemporaryDirectory() as d:
        marks = os.path.join(d, ".cache/l7r-build-slots")
        os.makedirs(marks)
        for f in ("holds.jsonl", "holds.1.jsonl"): open(os.path.join(marks, f), "w").close()
        with open(os.path.join(d, "e.jsonl"), "w") as fh: fh.writelines(json.dumps(x) + "\n" for x in waits)
        script = os.path.join(os.path.dirname(os.path.abspath(__file__)), "passers.py")
        out = subprocess.run([sys.executable, script, stamp(0), stamp(60)], env={**os.environ, "HOME": d, "PASSERS_EVENTS": d}, capture_output=True, text=True, check=True).stdout
        got = out.strip().splitlines()[-1].split("passes by reason: ")[1]
        red |= got != str(want)
        print("ok  " if got == str(want) else "FAIL", f"{name}: wanted {want}, got {got}")
sys.exit(red)

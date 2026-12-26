# 497 T93: each manifest naming l7r_queue: does its crate still name the queue, and does it name the event log - in library code, tests
import os, re, sys, glob
R = sys.argv[1]
WRITE = len(sys.argv) > 2
is_test = lambda p: bool(re.search(r"(^|/)(tests?|testkit)(/|\.rs$)|_tests?(/|\.rs$)", p))
for m in sorted(glob.glob(f"{R}/rust/**/Cargo.toml", recursive=True)):
    t = open(m).read()
    if not re.search(r"(?m)^l7r_queue\s*=", t) or m.endswith("shared/queue/Cargo.toml"):
        continue
    d = os.path.dirname(m)
    use = {"q": [False, False], "e": [False, False]}
    for b, _, fs in os.walk(d + "/src"):
        for f in fs:
            if f.endswith(".rs"):
                p = os.path.join(b, f)
                s = re.sub(r"(?m)//.*$", "", open(p).read())
                k = 1 if is_test(os.path.relpath(p, d)) else 0
                if "l7r_queue::" in s:
                    use["q"][k] = True
                if "l7r_event_log::" in s:
                    use["e"][k] = True
    rel = os.path.relpath(m, R)
    print(rel, "queue lib/test", use["q"], "event_log lib/test", use["e"])
    if not WRITE:
        continue
    lines = t.split("\n")
    out = []
    for l in lines:
        mm = re.match(r"^l7r_queue(\s*=\s*\{\s*path\s*=\s*\")([^\"]*)queue(\".*)$", l)
        if mm:
            dev = "[dev-dependencies]" in "\n".join(out)
            ev_line = f"l7r_event_log{mm.group(1)}{mm.group(2)}event_log{mm.group(3)}"
            want_e = use["e"][0] or (dev and use["e"][1])
            want_q = use["q"][0] or (dev and use["q"][1])
            if want_q:
                out.append(l)
            if want_e:
                out.append(ev_line)
            continue
        out.append(l)
    open(m, "w").write("\n".join(out))

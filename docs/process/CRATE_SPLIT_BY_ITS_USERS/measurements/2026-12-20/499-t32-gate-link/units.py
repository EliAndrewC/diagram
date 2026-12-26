# 499 T32: a cargo --timings report's units - each rebuilt crate's rustc seconds, the binary's unit (its main.rs and the link), the wall
import json, sys, re
def units(path):
    s = open(path).read()
    i = s.find('const UNIT_DATA = ') + len('const UNIT_DATA = ')
    j = s.find('];', i) + 1
    return json.loads(s[i:j]), s
for path in sys.argv[1:]:
    us, s = units(path)
    m = re.search(r'<td>Total time:</td><td>([0-9.]+)s', s)
    bins = [u for u in us if u['target'].strip().startswith('bin')]
    libs = [u for u in us if not u['target'].strip().startswith('bin')]
    end = max((u['start'] + u['duration'] for u in us), default=0)
    print(f"{path.split('/')[-1]}\twall={m.group(1) if m else '?'}\tunits={len(us)}\tlib_rustc={sum(u['duration'] for u in libs):.2f}\t"
          + "bin=" + ",".join(f"{u['target'].strip()}:{u['duration']:.2f}@{u['start']:.2f}" for u in bins)
          + "\t" + " ".join(f"{u['name']}:{u['duration']:.2f}" for u in sorted(libs, key=lambda u: -u['duration'])))

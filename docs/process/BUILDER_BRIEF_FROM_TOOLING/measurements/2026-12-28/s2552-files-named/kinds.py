# S2552: the never-edited code the drawn tasks' builders read, by the form of the command and by where the file stands to those edited.
# usage: kinds.py <dir of trial.py's S*.json>. Takes reads.py's reading of a transcript, so it runs from beside it.
import sys, re, collections as C, os
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'reads.py')).read()
src = src.replace("                r['other_k'] += v;", "                note(p, v, srch, size, E); r['other_k'] += v;")
form, place = C.Counter(), C.Counter()
def crate(p): return p.split('/src/')[0]
def note(p, v, srch, size, E):
    form['a search or listing' if srch else 'read'] += v
    place['of a crate edited' if any(crate(p) == crate(e) for e in E) else 'of another crate, or a short path'] += v
    place['a test' if 'test' in p else 'no test'] += v
exec(compile(src, 'reads.py', 'exec'))
for c in (form, place): print({k: round(v / 1000) for k, v in c.items()})

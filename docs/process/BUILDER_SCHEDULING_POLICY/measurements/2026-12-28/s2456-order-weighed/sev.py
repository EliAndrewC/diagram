# A bug's severity as a program can read it from its filing text: B lost work or a wrong result unseen, D theoretical, else C.
import re
LOST=re.compile(r"\b(lost|loses?|silently|unseen|nobody (read|was told|is told|sees)|says nothing|nothing said|nothing says|said nothing|ticks nothing|overwr\w+|counts? \w+ \w* ?twice|wrong (figure|count|number|result|build))\b",re.I)
THEORY=re.compile(r"(found by reading|by reading in|read from the code|read in \S+ \S+ and not run|not run\)|not seen|never seen|no case seen|seen by \S+ T\d+; |\bmay\b|\bcould\b|\bcan (still )?(be|read|mark|pass)\b|passes? the \w+ guard)",re.I)
def sev(t):
    if THEORY.search(t) and not re.search(r'\bseen on\b|\bseen 2026|\bobserved\b',t): return 'D'
    return 'B' if LOST.search(t) else 'C'
if __name__=='__main__':
    import json,collections
    R=json.load(open('rows.json')); M=json.load(open('mine.json'))['sev']
    print('mine,program',collections.Counter((m,sev(R[s]['title'])) for s,m in M.items()))
    print('all bugs',collections.Counter(sev(x['title']) for x in R.values() if x['bugfix']))

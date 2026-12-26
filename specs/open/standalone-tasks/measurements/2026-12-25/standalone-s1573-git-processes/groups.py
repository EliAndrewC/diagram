# S1573: the same rows gathered into the tools of results.md's table, and a few words counted over every program.
# usage: python3 -I groups.py w1.tsv w2.tsv w3.tsv
import sys, re, os, runpy, collections
m = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'who.py')); N = collections.Counter
G = [('tests\' own runs', r'^test:|^unshare'), ('lane worker (lane --work)', r'lane --work'), ('scripts a session wrote', r'^python3|^standalone-|^perl|^node'),
     ('make file-staged', r'--file-staged'), ('make builder-done (land --hand-in)', r'--hand-in'), ('make builder-brief', r'builder-brief'), ('the checks\' follower (last-run.sh)', r'^last-run'),
     ('make task-add', r'task-add'), ('lane watchdog', r'lane watchdog'), ('builder-checks\' format', r'format --changed'), ('claude itself and its sessions\' own commands', r'^claude'),
     ('l7r-gate.sh and what it starts', r'^l7r-gate.sh|^l7r-gate$|^exe$'), ('make impl-check', r'impl-check'), ('process-idents check', r'process-idents'), ('hooks (l7r-guard)', r'^l7r-guard')]
def main():
    n, cpu, win, w = N(), N(), collections.defaultdict(N), N(); th = N(); runs = collections.defaultdict(lambda: collections.defaultdict(list)); same = N(); samecpu = N()
    for f in sys.argv[1:]:
        S, P, E = m['load'](f)
        for r, c in m['chains'](S, P):
            g = m['git_words'](r['cmd'])
            if not g: th['threads of others'] += r['thr'] - 1; continue
            if any(x['pid'] == r['pid'] for x in c) or any(x['pid'] == m['OWN'] or 'standalone-s1573' in x['cmd'] or 'hist.sh' in x['cmd'] for x in [r] + c): continue
            th['threads of git'] += max(r['thr'] - 1, 0)
            o = [x for x in c if not m['git_words'](x['cmd'])]
            t = next((x for x in o if '/deps/' in x['cmd'].split(' ')[0]), None) or next((x for x in o if m['name'](x)), None)
            p = m['name'](t) if t else 'nothing'
            k = next((a for a, b in G if re.search(b, p)), 'the rest')
            n[k] += 1; cpu[k] += r['cpu']; win[k][f] += 1; runs[k][f, t['pid'] if t else 0].append(' '.join(g))
            q = ' '.join(g)
            z = 'the queue\'s look at a branch' if re.fullmatch(r'rev-parse (--verify --quiet refs/heads/(staging|develop):specs|-q --verify refs/heads/(staging|develop)(\^\{commit\})?)', q) else None
            if z: same[z, k] += 1; samecpu[z] += r['cpu']
    s = sum(n.values()); print(s, dict(th))
    for k, v in n.most_common():
        ws = [N(x for x in q if not x.startswith('cat-file --batch')) for q in runs[k].values()]; ag = sum(sum(x.values()) - len(x) for x in ws)
        print(f'{v:7d} {100*v/s:5.1f}% {cpu[k]:7.0f} cpu-s  again {100*ag/v:3.0f}%  windows {[win[k][f] for f in sys.argv[1:]]}  {k}')
    for k, v in same.most_common(12): print(v, k)
    print(sum(same.values()), dict(samecpu))
main()

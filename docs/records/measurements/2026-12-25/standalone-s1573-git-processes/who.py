# S1573: the sampler's rows of one or more windows -> git by command, by the program that starts it, and where it works.
# usage: python3 -I who.py w1.tsv [w2.tsv ...]
OWN = 1222438  # the measurement's own session, left out
import sys, re, collections, os
def load(f):
    S, P, E = {}, [], ''
    for l in open(f, errors='replace'):
        a = l.rstrip('\n').split('\t')
        if a[0] == 'E': E = a[1]; continue
        if len(a) < 11: continue
        r = dict(k=a[0], pid=int(a[1]), ppid=int(a[2]), t=float(a[3]), life=float(a[4]), cpu=float(a[5]), thr=int(a[7]), comm=a[8], cwd=a[9], cmd=a[10].strip())
        if a[0] == 'S': S[r['pid']] = r
        else: P.append(r)
    return S, P, dict(x.split('=') for x in E.split())
OPT = {'-C', '-c', '--git-dir', '--work-tree', '--namespace', '--exec-path'}
def git_words(cmd):
    w = cmd.split(' ')
    if not w or os.path.basename(w[0]) not in ('git', 'git-upload-pack', 'git-receive-pack'): return None
    if os.path.basename(w[0]) != 'git': return [os.path.basename(w[0])[4:]]
    if 'protocol.ext.allow' in cmd: return ['(the claude program\'s own; its words cut off)']
    i = 1
    while i < len(w) and w[i].startswith('-'): i += 2 if w[i] in OPT else 1
    return w[i:] or ['(none)']
SKIP = {'make', 'env', 'timeout', 'nice', 'setsid', 'xargs', 'tail', 'head', 'cut', 'grep', 'nohup', 'flock', 'ionice', 'sudo', 'time'}
ID = re.compile(r'^(S\d+|T\d+|[TF]=.*|\d+|[0-9a-f]{7,40}|.*/.*)$')
def name(r):
    # what a process is called here; '' for a shell with no script of its own, a make or a wrapper, which stand for what is above them
    if not r['cmd']: return '' if r['comm'] in SKIP | {'sh', 'bash'} else r['comm']
    w = [x for x in r['cmd'].split(' ') if x]; b = os.path.basename(w[0])
    if '/deps/' in w[0]: return 'test:' + re.sub(r'-[0-9a-f]{16}$', '', b)
    if b in SKIP: return ''
    if b == 'exe': b = 'l7r (its own copy)'
    if b.startswith('l7r'): return ' '.join([b] + [y for y in w[1:5] if not ID.match(y)][:2])
    if b in ('sh', 'bash', 'dash'):
        f = next((x for x in w[1:] if not x.startswith('-')), '')
        return os.path.basename(f) if len(w) > 1 and not w[1].startswith('-c') and re.search(r'[\w-]+$', f) and '/' in f + '/' and 'source' not in f and '\\' not in f else ''
    if b in ('python3', 'node', 'perl') and len(w) > 1: return b + ' ' + next((os.path.basename(x) for x in w[1:] if not x.startswith('-')), '')
    return b[:40]
def chains(S, P):
    by = collections.defaultdict(list)
    for r in P: by[r['pid']].append(r)
    def up(r):
        c = [x for x in by.get(r['ppid'], []) if x['t'] <= r['t'] + .01]
        return c[-1] if c else S.get(r['ppid'])
    for r in P:
        c, x = [], up(r)
        while x and len(c) < 25: c.append(x); x = up(x)
        yield r, c
def main():
    N = collections.Counter
    cmd, ccpu, who, wcpu, pair, pcpu, job, place, plc, jcpu = [N() for _ in range(10)]
    inst = collections.defaultdict(N); words = collections.defaultdict(N); allp = N(); allc = N(); tot = N(); ex = {}; life = collections.defaultdict(list)
    for f in sys.argv[1:]:
        S, P, E = load(f); print(f, E)
        for k in ('pids', 'seen', 'threads', 'missed', 'hostforks', 'gitopens'): tot[k] += int(E.get(k, 0))
        tot['secs'] += float(E['secs']) if E else 0
        for r, c in chains(S, P):
            g = git_words(r['cmd']); allp[r['comm'] if not g else 'git'] += 1; allc[r['comm'] if not g else 'git'] += r['cpu']
            if not g: continue
            if any(x['pid'] == r['pid'] for x in c): continue
            if any(x['pid'] == OWN or 'standalone-s1573' in x['cmd'] or 'hist.sh' in x['cmd'] for x in [r] + c): tot['own'] += 1; continue
            k = g[0]
            outer = [x for x in c if not git_words(x['cmd'])]
            inner = len(outer) < len(c)
            prog = next((n for n in map(name, outer) if n), 'nothing seen above it')
            test = next((x for x in outer if '/deps/' in x['cmd'].split(' ')[0]), None)
            p = name(test) if test else prog
            t = ' '.join(re.sub(r'[0-9a-f]{7,40}', '<sha>', x) for x in g[:4])[:90]
            top = next((x for x in outer if name(x)), None) if not test else test
            if top: inst[p][f, top['pid']] += 1; words[p][k + ' ' + ' '.join(t.split(' ')[1:4])] += 1
            tot['git'] += 1; tot['gitcpu'] += r['cpu']; tot['inner'] += inner
            cmd[k] += 1; ccpu[k] += r['cpu']; who[p] += 1; wcpu[p] += r['cpu']; pair[p, k] += 1; pcpu[p, k] += r['cpu']
            life[p, k].append(r['life']); ex.setdefault((p, k), []).append(t)
            w = 'a test\'s own repository' if test else 'elsewhere' if not r['cwd'].startswith('/diagram') else 'the project'
            mk = next((' '.join(['make'] + [y for y in x['cmd'].split(' ')[1:] if y and y[0] != '-' and '=' not in y and '/' not in y][:1]) for x in outer if os.path.basename(x['cmd'].split(' ')[0]) == 'make'), 'no make'); job[mk] += 1; jcpu[mk] += r['cpu']; place[w] += 1; plc[w] += r['cpu']
    s = tot['secs']; print(dict(tot))
    def table(h, c, u, n):
        print('\n## ' + h)
        for k, v in c.most_common(n): print(f"{v:8d} {v/s:7.1f}/s {100*v/sum(c.values()):5.1f}% {u[k]:8.1f} cpu-s  {k if isinstance(k, str) else ' | '.join(k)}")
    table('every process, by its last name', allp, allc, 25); table('git by command', cmd, ccpu, 30); table('git by place', place, plc, 9)
    table('git by the make target nearest above it', job, jcpu, 25)
    table('git by the program that starts it', who, wcpu, 40); table('git by cpu of the program', N({k: int(v*1000) for k, v in wcpu.items()}), wcpu, 25)
    print('\n## git calls a run of the program: runs seen, the middle run, the largest; then its commonest words')
    for p, v in who.most_common(32):
        q = sorted(inst[p].values()) or [0]
        print(f"{v:8d} in {len(q)} runs, middle {q[len(q)//2]}, largest {q[-1]} : {p}\n        " + '; '.join(f'{n}x {w}' for w, n in words[p].most_common(7)))
    table('program and command', pair, pcpu, 60)
    print('\n## the words of the largest pairs')
    for k, v in pair.most_common(40): print(' | '.join(k), '::', '; '.join(f'{n}x {a}' for a, n in N(ex[k]).most_common(5)))
if __name__ == '__main__': main()

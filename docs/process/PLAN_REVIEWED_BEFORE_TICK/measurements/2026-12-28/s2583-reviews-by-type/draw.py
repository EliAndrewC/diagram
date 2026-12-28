# S2583: the reviews read: of each type 5 blocked and 5 clear, evenly spaced in time; S2565's 32 tasks left out. usage: draw.py <verdicts.jsonl> <SINCE> <UNTIL> <type> <characters>
import sys, re, json, datetime, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rows
S2565 = 'S1577 S2345 S2348 S2091 S2442 S1776 S2187 S1304 S1564 S1608 S1610 S1662 S1676 S2088 S2195 S2202 S2288 S2425 S1330 S1335 S1389 S1447 S1448 S1466 S2048 S2077 S2092 S2093 S2117'.split()
OLD = {'standalone ' + x for x in S2565} | {'503 T77', '530 T12', '503 T74'}
def group(t): k = rows.row(t).split(',')[0]; return 'Rule text and Move' if k in ('Rule text', 'Move') else k
def edits(f, a, b):
    out = []
    for l in open(f, errors='replace'):
        if '"tool_use"' not in l: continue
        d = json.loads(l); t = d.get('timestamp', '')[:19]
        if not a < t < b: continue
        for x in (d.get('message') or {}).get('content') or []:
            if x.get('type') != 'tool_use': continue
            p = x['input']; n = lambda s: re.sub(r'\s+', ' ', s)
            if x['name'] in ('Edit', 'Write'): out.append(re.sub(r'^/diagram/(.worktrees/[^/]+/)?', '', p.get('file_path', '')) + ' << ' + n(p.get('new_string') or p.get('content') or '')[:170])
            elif x['name'] == 'Bash' and re.search(r'sed -i|<<|git rm|git mv|git checkout', p.get('command', '')): out.append('SH ' + n(p['command'])[:240])
    return out
def drawn(T, R, g):
    P = [r for r in R if r['review'] in ('plan', 'rule alone') and r['tasks'] and r['tasks'][0] in T and r['tasks'][0] not in OLD and group(T[r['tasks'][0]]) == g and r['verdict']]
    out = []
    for b in (True, False):
        L = sorted((r for r in P if bool(r['blocked']) == b), key=lambda r: r['t0']); n = min(5, len(L))
        out += [L[int((i + .5) * len(L) / n)] for i in range(n)]
    return out
if __name__ == '__main__':
    T, R = rows.load(*sys.argv[1:4]); n = int(sys.argv[5])
    for r in drawn(T, R, sys.argv[4]):
        i = r['tasks'][0]; same = sorted(x['t0'] for x in R if x['review'] and x['tasks'][:1] == [i] and x['t0'] > r['t0'])
        end = same[0] if same else (datetime.datetime.fromisoformat(r['t1']) + datetime.timedelta(minutes=40)).isoformat()
        par = r['f'].split('/subagents/')[0] + '.jsonl'; w = re.sub(r'\s+', ' ', r['words'])
        print('\n####', i, rows.row(T[i]), r['review'], r['verdict'], 'round', sum(x['t0'] <= r['t0'] for x in R if x['review'] and x['tasks'][:1] == [i]), round(r['price'] / 1e3), 'k |', T[i]['title'][:170])
        print('>>', w[:n] if r['blocked'] else w[:150] + ' ... ' + w[-int(n * .5):])
        e = edits(par, r['t1'], end) if os.path.exists(par) else ['NO PARENT']
        e = [x for x in e if not x.startswith('SH cat > /tmp')]; print('-- edits', len(e), *e[:7 if r['blocked'] else 5], sep='\n   ')

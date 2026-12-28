# S2536: every agent run's price, split by what brought each token into its context. Read-only.
# usage: split.py <SINCE iso> <UNTIL iso> <out.jsonl>   (one line a run; tables.py reads it)
# Price in fresh tokens of claude-opus-5-5, by PRICES of usage_log/report.rs: a cached token read .05, written 1.25 (5 minutes) or 2 (an
# hour), fresh 1, output 5; a sonnet call half of it, a haiku call a fortieth.
# Each block that enters a context pays its writing once and its reading in every later call of the run.
import sys, os, re, json, glob
from multiprocessing import Pool
since, until, out = sys.argv[1:4]
P = os.path.expanduser('~/.claude/projects')
RULES = [
 ('rules and brief', r'docs/instructions|plan-section|builder-brief'),
 ('hand-in', r'make (-\S+ )*builder-done|l7r-reports'),
 ('plan review', r'wait-reply|plan-delta'),
 ('make decide', r'make (-\S+ )*decide'),
 ('guard messages', r'guard-messages'),
 ('checks and tests', r'builder-checks|rust-test|crate-checks|\bcargo\b|tail --pid'),
 ('task-add', r'make (-\S+ )*task-add'),
 ('process pages', r'docs/process|rule-history|process-'),
 ('specs', r'specs/'),
 ('git', r'\bgit (-C \S+ )?(log|show|diff|status|grep|blame)'),
 ('code', r'rust/|\.rs\b|scripts/|\.claude/'),
]
def cls(name, inp):
    if name == 'Agent' or name == 'SendMessage': return 'plan review' if 'review' in json.dumps(inp)[:4000].lower() else 'other agent'
    if name in ('Edit', 'Write', 'NotebookEdit'): return 'editing'
    s = inp.get('command') or inp.get('file_path') or json.dumps(inp)
    if name == 'Bash' and re.search(r"sed -i|<<\s*'?\w+|git apply|patch ", s) and not re.search(r'builder-done', s): return 'editing'
    for k, r in RULES:
        if re.search(r, s): return k
    return 'other command'
def rate(m): return .5 if 'sonnet' in m else .025 if 'haiku' in m else 1
def size(c):
    if isinstance(c, str): return len(c)
    return sum(len(x.get('text', '')) if x.get('type') == 'text' else 0 for x in c or [] if isinstance(x, dict))
def run(f):
    calls, order, res, who, brief, cwd, first, errs = {}, [], {}, None, '', '', '', {}
    mf = f[:-6] + '.meta.json'
    if '/subagents/' in f and os.path.exists(mf):
        try: who = json.load(open(mf)).get('agentType')
        except ValueError: pass
    last = ''
    try: h = open(f, errors='replace')
    except FileNotFoundError: return None
    for l in h:
        try: d = json.loads(l)
        except ValueError: continue
        t = d.get('type')
        if t == 'agent-setting' and not who: who = d.get('agentSetting')
        m = d.get('message') or {}
        if t == 'user':
            c = m.get('content')
            if not first and not d.get('isMeta'): first = c if isinstance(c, str) else ' '.join(x.get('text', '') for x in c or [] if isinstance(x, dict))
            if isinstance(c, list):
                for x in c:
                    if isinstance(x, dict) and x.get('type') == 'tool_result':
                        res[x.get('tool_use_id')] = size(x.get('content')); errs[x.get('tool_use_id')] = bool(x.get('is_error'))
        elif t == 'assistant':
            u, i = m.get('usage') or {}, m.get('id')
            if not i or m.get('model') == '<synthetic>': continue
            if i not in calls:
                cc = u.get('cache_creation') or {}
                w1 = cc.get('ephemeral_1h_input_tokens', 0); w = u.get('cache_creation_input_tokens', 0)
                calls[i] = dict(t=d.get('timestamp', ''), model=m.get('model'), fresh=u.get('input_tokens', 0), w1=w1, w5=w - w1, r=u.get('cache_read_input_tokens', 0), o=0, tools=[], words=0)
                order.append(i)
            k = calls[i]; k['o'] = max(k['o'], u.get('output_tokens', 0))
            for x in m.get('content') or []:
                if x.get('type') == 'tool_use':
                    k['tools'].append((x['id'], cls(x['name'], x.get('input') or {}), x['name'], (x.get('input') or {}).get('command') or (x.get('input') or {}).get('file_path') or ''))
                elif x.get('type') == 'text': last = x['text']; k['words'] += len(x['text'])
    order = [i for i in order if calls[i]['t']]
    if not order or not (since <= calls[order[0]]['t'][:19] < until): return None
    # who brought what: parts[name] = [write price, read price, tokens entered]; live = what stands in the context now
    live, parts, turns, n, tot = {}, {}, {}, 0, dict(fresh=0, w1=0, w5=0, r=0, o=0)
    prev = 0; pend = {'opening': 1}; outp = again = reads = writes = full = big = 0.0
    seq = []; bad = False
    for i in order:
        k = calls[i]; ctx = k['fresh'] + k['w1'] + k['w5'] + k['r']
        grow = ctx - prev
        if grow >= 0:
            own = min(pend.pop('own words', 0), grow); rest = grow - own; s = sum(pend.values()) or 1
            new = {a: rest * b / s for a, b in pend.items()}
            if not pend and rest: new['notes of the harness'] = rest
            if own: new['own words'] = new.get('own words', 0) + own
            for a, b in new.items(): live[a] = live.get(a, 0) + b; parts.setdefault(a, [0, 0, 0])[2] += b
        elif prev:
            for a in live: live[a] *= ctx / prev
        s = sum(live.values()) or 1; z = rate(k['model']); read, wrote = z * k['r'] * .05, z * (k['fresh'] + k['w5'] * 1.25 + k['w1'] * 2)
        w = k['fresh'] + k['w5'] + k['w1']; over = wrote * max(0, w - max(grow, 0)) / w if w and prev else 0
        again += over; wrote -= over; k5 = z * k['o'] * 5; reads += read; writes += wrote
        newtok = {} if grow < 0 else new
        ns = sum(newtok.values())
        for a in live: parts.setdefault(a, [0, 0, 0])[1] += read * live[a] / s
        if ns and wrote:
            for a, b in newtok.items(): parts[a][0] += wrote * b / ns
        elif wrote:
            for a in live: parts[a][0] += wrote * live[a] / s
        price = read + wrote + over + k5
        outp += k5; full += price; big += price if ctx > 150000 else 0
        c = 'after a refusal' if bad else (k['tools'][0][1] if k['tools'] else 'words alone')
        x = turns.setdefault(c, [0, 0]); x[0] += 1; x[1] += price
        for a in tot: tot[a] += k[a]
        seq.append([k['t'][:19], ctx, k['o'], round(price), [[a[1], a[2], a[3][:300], res.get(a[0], 0), errs.get(a[0], False)] for a in k['tools']]])
        bad = any(errs.get(a[0]) for a in k['tools'])
        pend = {'own words': k['o']}
        for a in k['tools']: pend[a[1]] = pend.get(a[1], 0) + res.get(a[0], 0) + 40
        prev = ctx
    m = re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\S+)', first)
    return dict(f=f, who=who or ('session ' + os.path.basename(os.path.dirname(f))), task=m and [m[1], m[2], m[3]], t0=calls[order[0]]['t'][:19], t1=calls[order[-1]]['t'][:19], model=calls[order[0]]['model'], n=len(order), price=full, reads=reads, writes=writes, again=again, big=big, tot=tot, out=outp, parts=parts, turns=turns, seq=seq, first=first[:1500], last=last[-2500:])
if __name__ == '__main__':
    import calendar, time
    cut = calendar.timegm(time.strptime(since, '%Y-%m-%dT%H:%M:%S'))
    fs = []
    for f in glob.glob(P + '/*/**/*.jsonl', recursive=True):
        try:
            if os.path.getmtime(f) >= cut: fs.append(f)
        except FileNotFoundError: pass
    with Pool(4) as p, open(out, 'w') as h:
        for r in p.imap_unordered(run, fs, 4):
            if r: h.write(json.dumps(r) + '\n')
    print(len(fs), 'files read')

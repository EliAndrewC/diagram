# Why a first model call read little or nothing from the prompt cache: python3 -I firstcalls.py <from UTC> <to UTC> [kind to list]
# Every agent's and headless session's calls of this project's transcripts, by agent type, how it was launched, and model. A start is
# cold where its first call reads under half of what the group's upper quarter reads. Why, the first that fits:
#   wave     another of the group, its opening as long (to 1%), had started and had not answered yet
#   lapsed   the group made no call in the cache's life before it (5 minutes, or an hour where the start writes for an hour)
#   differs  the group did: so its opening was another text (another prompt, a tree with another version of the agent's file)
import json, glob, os, sys, collections as C, datetime as D
P = lambda s: D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
lo, hi = P(sys.argv[1]), P(sys.argv[2]); show = sys.argv[3] if len(sys.argv) > 3 else None
runs = C.defaultdict(list)
for f in glob.glob('/home/agent/.claude/projects/-diagram*/**/*.jsonl', recursive=True):
    if os.path.getmtime(f) < lo - 3600: continue
    kind = t0 = None; calls = []; seen = set(); m = f[:-6] + '.meta.json'
    if os.path.exists(m):
        try: kind = json.load(open(m)).get('agentType')
        except ValueError: pass
    for l in open(f, errors='ignore'):
        try: d = json.loads(l)
        except ValueError: continue
        t = d.get('timestamp')
        if t0 is None and t: t0 = P(t)
        if kind is None: kind = (d.get('agentSetting') if d.get('type') == 'agent-setting' else None) or d.get('agentName')
        g = d.get('message') if d.get('type') == 'assistant' else None
        if g and g.get('usage') and g.get('id') not in seen and g.get('model') != '<synthetic>':
            seen.add(g.get('id')); u = g['usage']; c = u.get('cache_creation') or {}
            calls.append((P(t), u.get('cache_read_input_tokens', 0), u.get('cache_creation_input_tokens', 0), g['model'], c.get('ephemeral_1h_input_tokens', 0) > 0))
    if calls and t0 >= lo - 3600: runs[((kind or 'session') + (' (subagent)' if '/subagents/' in f else ' (headless)'), calls[0][3])].append((t0, calls, f))
tot = C.Counter()
for k, v in sorted(runs.items(), key=lambda x: -len(x[1])):
    v.sort(key=lambda r: r[0]); now = [r for r in v if lo <= r[0] < hi]
    if len(now) < 4: continue
    r1 = sorted(r[1][0][1] for r in now); full = r1[len(r1) * 3 // 4]; why = C.Counter(); lost = C.Counter()
    for r in now:
        read, wrote = r[1][0][1], r[1][0][2]
        if read * 2 >= full and read: why['warm'] += 1; continue
        life = 3600 if any(c[4] for c in r[1]) else 300
        size = read + wrote
        wave = any(q is not r and (q[0], q[2]) < (r[0], r[2]) and r[0] < q[1][0][0] and abs(q[1][0][1] + q[1][0][2] - size) * 100 <= size for q in v)
        done = [q for q in v if q is not r and any(r[0] - life <= c[0] < r[0] for c in q[1])]
        w = 'wave' if wave else 'differs' if done else 'lapsed'
        why[w] += 1; lost[w] += max(full - read, 0)
        if show == k[0]: print(D.datetime.fromtimestamp(r[0], D.timezone.utc).strftime('%d %H:%M:%S'), w, 'read', read, 'wrote', wrote, r[2][-70:], [round(r[0] - max(c[0] for c in q[1] if c[0] < r[0])) for q in done][:3])
    tot.update(why); print(*k, len(now), 'starts; full read', full, dict(why), 'tokens written again', dict(lost), 'share of openings read %.0f%%' % (100 * sum(r[1][0][1] for r in now) / max(1, sum(r[1][0][1] + r[1][0][2] for r in now))))
print('all', dict(tot))

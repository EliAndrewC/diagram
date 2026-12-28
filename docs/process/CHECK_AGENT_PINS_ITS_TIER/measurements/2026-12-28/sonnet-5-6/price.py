# S2582: price of runs in k of fresh Opus tokens, every cache write counted at the 5-minute rate, so that a recorded subagent and a replayed
# session compare. Weights are S2536's: read .05, written 1.25, fresh 1, output 5; Sonnet at half. usage: price.py <run.json or transcript.jsonl>...
import json, sys, statistics as st
def of(f):
    if f.endswith('.jsonl'):
        c = {}
        for l in open(f):
            try: d = json.loads(l)
            except ValueError: continue
            m = d.get('message') or {}
            if d.get('type') != 'assistant' or not m.get('id'): continue
            u = m['usage']; k = c.setdefault(m['id'], [0, 0, m['model']])
            k[0] = u.get('input_tokens', 0) + 1.25 * u.get('cache_creation_input_tokens', 0) + .05 * u.get('cache_read_input_tokens', 0)
            k[1] = max(k[1], 5 * u.get('output_tokens', 0))
        return sum((a + b) * (.5 if 'sonnet' in m else 1) for a, b, m in c.values()) / 1000
    r = json.load(open(f))
    return sum((.5 if 'sonnet' in m else 1) * (u['inputTokens'] + 1.25 * u['cacheCreationInputTokens'] + .05 * u['cacheReadInputTokens'] + 5 * u['outputTokens'])
               for m, u in r['modelUsage'].items() if 'haiku' not in m) / 1000
if __name__ == '__main__':
    p = [of(f) for f in sys.argv[1:]]
    print(*(round(x) for x in p), '| middle', round(st.median(p)), 'mean', round(st.mean(p)))

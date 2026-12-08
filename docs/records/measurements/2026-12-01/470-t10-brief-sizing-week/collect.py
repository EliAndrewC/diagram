# Collect every builder dispatch prompt (first user message of a subagent transcript) carrying a BUILDER-BRIEF marker line,
# expanding a pointer to its brief file where the file still holds the same marker.
import json, os, re, sys, glob
D = os.path.expanduser('~/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/subagents')
out = []
for p in glob.glob(D + '/*.jsonl'):
    try:
        with open(p) as f:
            for line in f:
                d = json.loads(line)
                if d.get('type') != 'user':
                    continue
                c = d['message']['content']
                text = c if isinstance(c, str) else ' '.join(x.get('text', '') for x in c if isinstance(x, dict))
                ts = d.get('timestamp', '')
                break
            else:
                continue
    except Exception:
        continue
    m = re.search(r'(?m)^BUILDER-BRIEF (\S+) (\S+) KIND=(\S+) JOBS=(\d+)', text)
    if not m:
        continue
    ptr = re.search(r'Your full brief is at (\S+?\.txt)', text)
    full = text
    inline = True
    if ptr and os.path.exists(ptr.group(1)):
        body = open(ptr.group(1)).read()
        if m.group(0) in body:
            full = text + '\n' + body
        inline = False
    elif ptr:
        inline = False
    out.append(dict(file=os.path.basename(p), ts=ts, feature=m.group(1), task=m.group(2), kind=m.group(3), jobs=int(m.group(4)),
                    inline=inline, prompt_len=len(text), prompt=text, full=full))
json.dump(out, open(sys.argv[1], 'w'))
print(len(out), min(o['ts'] for o in out), max(o['ts'] for o in out))

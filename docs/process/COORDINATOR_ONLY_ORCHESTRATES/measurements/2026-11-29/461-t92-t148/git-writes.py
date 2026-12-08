import json, re, sys
path = sys.argv[1]; since = sys.argv[2]
verb = re.compile(r'git(?:\s+-C\s+(\S+))?\s+(apply|checkout|restore|cherry-pick|merge|stash\s+pop|stash\s+apply|am)\b([^|;&\n]*)')
n=0; rows=[]
for line in open(path, encoding='utf-8', errors='replace'):
    if '"tool_use"' not in line: continue
    try: d = json.loads(line)
    except Exception: continue
    if d.get('isSidechain'): continue
    t = d.get('timestamp', '')
    if t < since: continue
    for c in (d.get('message') or {}).get('content') or []:
        if not isinstance(c, dict) or c.get('type') != 'tool_use' or c.get('name') != 'Bash': continue
        n+=1
        cmd = c['input'].get('command', '')
        cds = re.findall(r'\bcd\s+(\S+)', cmd)
        esc = 'EDIT_OK' if 'COORDINATOR_EDIT_OK' in cmd else ('CARRY_OK' if 'CARRY_HERE_OK' in cmd else '-')
        for m in verb.finditer(cmd):
            v=m.group(2); args=m.group(3).strip()
            if v=='merge' and re.match(r'(-base|-file|--abort|-tree)', args): continue
            if v=='cherry-pick' and re.match(r'--abort', args): continue
            if v=='checkout' and re.match(r'(-q\s+)?(--detach|-b|-f)\b', args) : kind='checkout-tree'
            else: kind=v
            tree = m.group(1) or (cds[0] if cds else d.get('cwd'))
            rows.append((t[:19], c['id'][-6:], esc, tree.strip('"'), kind, args[:120]))
print('# main-session Bash calls since', since, ':', n)
for r in rows: print('\t'.join(r))

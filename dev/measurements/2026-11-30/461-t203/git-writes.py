import json, re, sys
path = sys.argv[1]; since = sys.argv[2]
verb = re.compile(r'git(?:\s+-C\s+(\S+))?\s+(pull|reset|revert|clean|checkout|apply|stash\s+pop|stash\s+apply|switch)\b([^|;&\n]*)')
n=0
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
        esc = 'EDIT_OK' if 'COORDINATOR_EDIT_OK' in cmd else '-'
        for m in verb.finditer(cmd):
            v=m.group(2); args=m.group(3).strip()
            if v=='checkout' and ' -- ' not in ' '+args+' ' and not re.match(r'(\.|-f|--force|--detach|-B)\b', args):
                kind='checkout-rev'
            else: kind=v
            if v=='apply':
                pre = cmd[:m.start()]
                kind = 'apply-stdin' if (pre.rstrip().endswith('|') or args.strip() in ('','-') or args.endswith(' -')) else 'apply'
            tree = m.group(1) or (cds[0] if cds else d.get('cwd'))
            print('\t'.join((t[:19], c['id'][-6:], esc, tree.strip('"'), kind, args[:110])))
print('# main-session Bash calls since', since, ':', n, file=sys.stderr)

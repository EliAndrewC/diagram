# The refused and failed results extract.py wrote, by cause: results, tasks, recovery turns and their tokens (a turn after
# several results is shared among them equally), then the parts of the largest causes. Run: python3 causes.py <extract's json>
import json,re,sys,collections
o=json.load(open(sys.argv[1]))
HOOK=[('plan read refused (builder-confine)','read your plan sections with'),('write outside the tree refused (builder-confine)','writes only in its tree'),
 ('write with no tree held refused (builder-confine)','no pool tree is held'),('wrap-up band refused (context cap)','in its wrap-up band'),
 ('context cap refused','past the cap of'),('guard file from the shell refused (make-only)','a GUARD FILE written'),
 ('conflict marker refused','merge conflict'),('wait or background job refused (no-poll)','BLOCKED (no-poll)')]
def cause(x):
    t=re.sub(r'\x1b\[[0-9;]*m','',x['text'])
    if 'hook error' in t[:80]:
        return next((k for k,s in HOOK if s in t),'another hook refusal')
    if 'No one answered this permission prompt' in t: return 'permission prompt unanswered'
    if 'decide: refused' in t[:500]: return 'make decide refused'
    if re.search(r'^(?!.*format!).*hand-in: (refused|STOPPED|NOT VERIFIED)',t[:700],re.M) : return 'make builder-done refused or stopped'
    if not x['err']: return 'NO FAULT: the words stood in text read'
    if x['tool'] in('Edit','Write','Read'): return 'failed edit (file tool)'
    if re.search(r'^Exit code 1(24|43)',t): return "call cut by its own timeout"
    if re.search(r'test result: FAILED|panicked at',t): return 'red test'
    if re.search(r'error\[E\d+\]|could not compile',t): return 'compile error'
    if re.search(r'make: \*\*\*',t): return 'another make target failed'
    if re.search(r'Traceback|AssertionError|SyntaxError',t): return 'failed edit or script'
    return 'shell exit status of a search or chain'
n=collections.Counter();tasks=collections.defaultdict(set);tn=collections.Counter();tk=collections.Counter();real=[0,0]
for r in o:
    cs=[cause(x) for x in r['results']]
    live=[c for c in cs if not c.startswith('NO FAULT')]
    if live: real[0]+=1;real[1]+=r['tok']
    for c in cs: n[c]+=1;tasks[c].add(r['task'])
    for c in live or cs: tn[c]+=1/len(live or cs);tk[c]+=r['tok']/len(live or cs)
print(f'{len(o)} turns after {sum(n.values())} flagged results; {real[0]} turns and {real[1]/1e6:.1f}M tokens after a true refusal or failure')
print('results\ttasks\tturns\ttokens M\tcause')
for c,k in n.most_common(): print(f'{k}\t{len(tasks[c])}\t{tn[c]:.1f}\t{tk[c]/1e6:.1f}\t{c}')
def of(c): return [(r,x) for r in o for x in r['results'] if cause(x)==c]
print('\nPLAN READS, what was asked')
p=collections.Counter()
for r,x in of(HOOK[0][0]):
    c=json.dumps(x['inp']);own=r['task'].split()[1];seg=' '.join(re.findall(r'[^;&|\n]*specs/[^;&|\n]*',c))
    if re.search(r'plan/(m\d|map-|decisions|d\d+-)|\.tsv',seg): k='a plan file of no task section (a map, a design part)'
    elif re.search(r'archive/plan-done',seg): k='an archived section of a done task'
    elif re.search(r'grep -\w*r\w* [^;]*specs/',seg) or re.search(r"specs/[\w*-]+/? ",seg) and 'grep' in seg and 'plan' not in seg: k='a recursive search of specs/'
    elif re.search(own+r'\b',seg) or re.search(r'plan/\d+-t',seg): k='its own section or stub, or the part holding it'
    else: k='plan.md otherwise'
    p[k]+=1
for k,v in p.most_common(): print(f'{v}\t{k}')
print('\nWRITES OUTSIDE, where')
p=collections.Counter()
for r,x in of(HOOK[1][0]):
    t=x['text'].split('Outside it:')[-1].split('A builder')[0];f,n_=r['task'].lower().split()
    ps=re.findall(r'^  (/\S+)',t,re.M)
    p['/tmp/<its own feature-task prefix>' if ps and all(q.startswith(f'/tmp/{f}-{n_}') for q in ps) else 'elsewhere']+=1
for k,v in p.most_common(): print(f'{v}\t{k}')
print('\nWRAP-UP BAND, what was refused')
p=collections.Counter()
for r,x in of(HOOK[3][0]):
    m=re.search(r'Refused: (.*?)\.?\n',x['text']);w=m.group(1).strip('`') if m else '?'
    p['make '+w.split()[1] if w.startswith('make ') else ' '.join(w.split()[:3 if w.startswith('an ') else 1])]+=1
print('; '.join(f'{k} {v}' for k,v in p.most_common()))
print('\nDECIDE, findings by kind')
p=collections.Counter()
for r,x in of('make decide refused'):
    for f in re.findall(r'\(\d+\) (.{0,110})',x['text']): p[re.sub(r'\bT\d+','T<n>',re.sub(r'item\(s\) [\d, ]+','item(s) <n>',f))[:80]]+=1
for k,v in p.most_common(14): print(f'{v}\t{k}')

# Slots held by compiler-cache programs in the sampler's samples (its five largest names, `pid_top`): by day, and at samples past 1,433.
import json,glob,collections
S=collections.defaultdict(list)
for f in sorted(glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl')):
    for l in open(f,errors='replace'):
        try:d=json.loads(l)
        except ValueError:continue
        if 'pids' not in d:continue
        n=sum(x['threads'] for x in d.get('pid_top') or [] if x['comm']=='sccache')
        S[d['utc'][:10]].append((n,d['pids']['current']))
for d in sorted(S):
    v=sorted(n for n,_ in S[d]);print(d,'samples',len(v),'sccache threads: middle',v[len(v)//2],'nine in ten',v[int(len(v)*.9)],'most',v[-1],'| all slots: middle',sorted(c for _,c in S[d])[len(v)//2],'| over 1433:',sum(c>1433 for _,c in S[d]),'without sccache:',sum(c-n>1433 for n,c in S[d]))

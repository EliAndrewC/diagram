# a run's turns: what each cost, what it brought in and that text's price to the end of the run (writing once, reading in each later call)
import json,sys
import os; W=os.environ['OUT']+'/'
R={r['f']:r for r in map(json.loads,open(W+'runs.jsonl'))}
def show(r,wid=230):
    s=r['seq'];n=len(s)
    print('\n#',r['f'].split('projects/')[1],r['who'],r['model'],r['t0'],r['t1'],'turns',n,'price k',round(r['price']/1e3),'out k',round(r['out']/1e3),'reads',round(r['reads']/1e3),'writes',round(r['writes']/1e3),'again',round(r['again']/1e3))
    print('  parts', {a:[round(x/1e3) for x in b] for a,b in sorted(r['parts'].items(),key=lambda z:-z[1][0]-z[1][1])})
    print('  turns', {a:[b[0],round(b[1]/1e3)] for a,b in sorted(r['turns'].items(),key=lambda z:-z[1][1])})
    for i,(t,ctx,o,p,tools) in enumerate(s):
        nxt=s[i+1][1]-ctx if i+1<n else 0
        life=(max(0,nxt-o))*(2+.05*(n-i-2))/1e3
        print(f"{i+1:3} {t[11:]} ctx {ctx//1000}k out {o} price {p/1e3:.1f}k; brought {max(0,nxt-o)} life {life:.0f}k")
        for c in tools: print(f"      [{c[3]}{'!' if c[4] else ''}] {c[1]} {' '.join(c[2].replace('/diagram/.worktrees/','').split())[:wid]}")
if __name__=='__main__':
    k=sys.argv[1]
    for row in json.load(open(W+'tasks.json')):
        if row[1]==k:
            for f in sorted(row[8],key=lambda f:R[f]['t0']): show(R[f])

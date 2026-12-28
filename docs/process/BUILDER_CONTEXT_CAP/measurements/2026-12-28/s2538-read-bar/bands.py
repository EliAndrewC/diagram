# S2538: the price by the bytes asked. Reads after.jsonl (read back within 5 calls) and after-all.jsonl (999), bar.py's rows from 2026-12-28T02:11
import json
K=3.3
for nm in('after','after-all'):
    R=[r for r in map(json.loads,open(nm+'.jsonl')) if r['kind']=='fix' and r['n']>=15]
    print(nm,len(R),'builders: by the bytes asked; price in k a builder')
    for bar in(8000,24000):
        for lo,hi in((8000,10000),(10000,12000),(12000,16000),(16000,24000),(24000,30000),(30000,45000),(45000,1e9)):
            S=[x for r in R for x in r['ref'] if x['bar']==bar and lo<x['ask']<=hi]
            if not S: continue
            kept=sum((min(x['ask'],30000)-x['back'])/K*(2+.05*x['left']) for x in S)
            cost=sum((x['msg']+x['cmd'])/K*(2+.05*x['left'])+x['cmd']/K*5+(x['ctx']*.05 if x['whole'] else 0) for x in S)
            print(f"  bar {bar} asked {lo}-{hi:.0f}: {len(S)}, back {sum(x['back'] for x in S)/sum(min(x['ask'],30000) for x in S):.0%}, kept out {kept/1e3/len(R):.2f}, cost {cost/1e3/len(R):.2f}, whole {sum(x['whole'] for x in S)}")

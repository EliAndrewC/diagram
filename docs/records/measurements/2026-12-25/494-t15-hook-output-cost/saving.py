# what each proposed rewrite saves: the same instance before and after, its share applied to the message's words a day
import re,sys; sys.argv=['x','2026-12-15','2026-12-25','0']
exec(open('/tmp/494-t15-rank.py').read().split("if __name__")[0])
P=re.split(r'^@@ (.*)\n',open('/tmp/494-t15-rewrites.txt').read(),flags=re.M)[1:]
T=[0,0,0]
print('| # | message | firings/day (last 3 days) | alone in the turn | next turn kTok/day | total kTok/day | chars before | after | cut | words saved, weighted Tok/day | after it |')
for i in range(0,len(P),2):
    w,new=P[i],P[i+1].strip()
    v=[x for k,z in R.items() if w in k[2] for x in z]; r=row(v); old=max(v,key=lambda x:x['d'])['text']
    words=r['tok']*1.25+r['carry']*.1; cut=1-len(new)/len(old); T[0]+=words;T[1]+=words*cut;T[2]+=r['we']
    print(f"| {i//2+1} | {w} | {r['n']:.1f} ({r['r3']:.0f}) | {r['forced']:.1f} | {r['fr']/1e3:.0f} | {r['total']/1e3:.0f} | {len(old)} | {len(new)} | {cut:.0%} | {words*cut:.0f} | {r['c']} |")
print('words/day weighted',T[0],'saved',T[1],'of total weighted',T[2])

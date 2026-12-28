import re,runpy
s=open('/tmp/s2256ask.py').read()
s=s.replace(r"[^\n]*(?:\n  [^\n]*)*',t,re.M)",r".*?(?=\nhand-in: |\Z)',t,re.M|re.S)")
i=s.index("            for mm in"); j=s.index("print(C);print(T)")
s=s[:i]+r'''            for mm in re.finditer(r'^hand-in: refused by the (first pass|tick)(.*)',t,re.M|re.S):
                body=mm.group(2)[:9000]
                w=mm.group(1); hit=[]
                P={'process_exits':r'which rule of it does it add or change','finished_owed':r'is a change to our process by its field','completes':r'accounts for no task|names no open task its rest','review_again':r'owes its review again|procedure.s close-out again','decisions':r'carries no Decisions: list','wording/small':r'small change, but|says small change|wording only|Wording only|changes no code|filing checklist','questions':r'questions are not all answered','plan review':r'plan review|PLAN_REVIEW|BLOCKED|verdict','cannot ask':r'cannot be asked|could not be asked','report':r'report could not','approach':r'Approach. block'}
                for n,p in P.items():
                    if re.search(p,body): hit.append(n)
                h=(w,'+'.join(hit) if hit else 'OTHER')
                k=(f,ts[:15],h)
                if k in S: continue
                S.add(k); T[h]+=1
                days[(ts[:10],w)]+=1
                if len(ex[h])<3: ex[h].append(re.sub(r'\s+',' ',body[body.find('):\n'):])[:380])
'''+s[j:]+"\nprint(days)\n"
open('/tmp/s2256c.py','w').write(s)

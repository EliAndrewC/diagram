import math,random,statistics as s
r=[l.split() for l in open('said_came.tsv')]; a=[float(x[1]) for x in r]; b=[float(x[2]) for x in r]
def rk(v):
    o=sorted(v); return [(o.index(x)+len(o)-1-o[::-1].index(x))/2 for x in v]
def cor(x,y): 
    mx,my=s.mean(x),s.mean(y); return sum((i-mx)*(j-my) for i,j in zip(x,y))/math.sqrt(sum((i-mx)**2 for i in x)*sum((j-my)**2 for j in y))
rho=cor(rk(a),rk(b)); q=[math.log(j/i) for i,j in zip(a,b)]
random.seed(1); boot=sorted(cor(rk([a[i] for i in k]),rk([b[i] for i in k])) for k in ([random.randrange(len(a)) for _ in a] for _ in range(2000)))
print('n',len(a),'median came/said',round(math.exp(s.median(q)),2),'within 2x',sum(abs(x)<=math.log(2) for x in q),'over-said >2x',sum(x<-math.log(2) for x in q),'under >2x',sum(x>math.log(2) for x in q),'sd of ln',round(s.stdev(q),2))
print('rank correlation',round(rho,2),'90%',round(boot[100],2),round(boot[1900],2),'sum said',sum(a),'sum came',sum(b))
for lo,hi in((0,20),(20,60),(60,1e9)):
    v=[j for i,j in zip(a,b) if lo<=i<hi]; print('said',lo,hi,'n',len(v),'came median',s.median(v),'mean',round(s.mean(v)))

"""Kick et 808 ensemble, appels de snare, ce qui change entre les cellules. Usage : python cond.py <tresi-sources>"""
import os,sys,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(sys.argv[0])))
S=sys.argv[1]; sys.argv=[sys.argv[0],S,'dream']
from mes import build,bars,q
C=collections.Counter
def st(t,rs): return {q(e[0]) for r in rs if r in t for e in t[r]['ev'] if q(e[0])<128}
for kits in(['dream','billboard'],['uzi']):
    D=[d for d in build(S,kits)]; J=[d for d in D if 'kick' in d[3] and '808' in d[3]]
    print('=====',kits,'morceaux avec kick et 808 :',len(J))
    nk=C();nbk=C();nb0=C();n=0;gap=C();cnt=C();keep=0;ab=0;chg=C();sz=[]
    for _,name,_,t in J:
        K,B=st(t,['kick']),st(t,['808'])
        for c in range(4):
            n+=1;k={s-32*c for s in K if 32*c<=s<32*c+32};b={s-32*c for s in B if 32*c<=s<32*c+32}; cnt[(len(k),len(b))]+=1
            for s in k: nk[s]+=1; nbk[s]+= s in b
            for s in b-k: nb0[s]+=1
            o=sorted(k); [gap.update([y-x]) for x,y in zip(o,o[1:])]
    print('kick%',{int(s):round(100*v/n) for s,v in sorted(nk.items()) if v/n>.03})
    print('808|kick%',{int(s):round(100*nbk[s]/nk[s]) for s,v in sorted(nk.items()) if v/n>.03})
    print('808|sans kick%',{int(s):round(100*v/max(1,(n-nk[s]))) for s,v in sorted(nb0.items()) if v/n>.03})
    print('écarts kick',gap.most_common(10)); print('nb (k,b)',cnt.most_common(12))
    ex=C();m=0;last=C()
    for _,name,_,t in D:
        if not({'clap','snare'}&set(t)): continue
        b=[x|y for x,y in zip(*[bars(t,r,2) if r in t else [frozenset()]*4 for r in('clap','snare')])]
        for i,c in enumerate(b): m+=1; ex[tuple(int(s) if s==int(s) else s for s in sorted(c-{8,24}))]+=1
        last[tuple(sorted(s-16 for s in b[3]-b[1] if s>=16))]+=1
    print('appels par cellule',[(k,round(100*v/m)) for k,v in ex.most_common(14)]); print('ajouts mes 8 snare/clap',last.most_common(8))
    for r in(['kick'],['808'],['clap','snare'],['hat'],['open'],['perc']):
        T=[d for d in D if any(x in d[3] for x in r)]; a=b=c=d_=0;frac=[]
        for _,_,_,t in T:
            f=lambda z:[tuple(x) for x in zip(*[bars(t,x,z) for x in r if x in t])]
            b2,b1=f(2),f(1); a+=b2[0]!=b2[1]; b+=b2[0]!=b2[1] and b1[0]==b1[2]; c+=b2[1]!=b2[3] ; d_+=b2[0]!=b2[2]
            if b2[0]!=b2[1]: frac.append(sum(len(x^y) for x,y in zip(b2[0],b2[1]))/max(1,sum(map(len,b2[0]))))
        frac.sort(); print(r,len(T),'B≠A %d%%, dont 1re mesure gardée %d ; D≠B %d%% ; C≠A %d%% ; part changée méd %.2f'%(100*a/len(T),b,100*c/len(T),100*d_/len(T),frac[len(frac)//2] if frac else 0))

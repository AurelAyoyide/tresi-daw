"""Positions, roulements, hauteurs et forces par style. Usage : python tab.py <tresi-sources>"""
import os,sys,collections
sys.argv=[sys.argv[0],sys.argv[1],'dream']
sys.path.insert(0,os.path.dirname(os.path.abspath(sys.argv[0])))
import io,contextlib
with contextlib.redirect_stdout(io.StringIO()):
    import mes
from mes import build,bars,q
C=collections.Counter
S=sys.argv[1]
def steps(t,r): return sorted({q(e[0]) for e in t[r]['ev'] if q(e[0])<128})
for kits in(['dream','billboard'],['uzi']):
    D=build(S,kits); print('\n=====',kits,len(D))
    for r in('kick','808','snare','clap','open','perc'):
        c=C();n=0;per=C();pres=0
        for _,_,_,t in D:
            if r not in t: continue
            pres+=1
            for k in range(4):
                n+=1; x=[s for s in steps(t,r) if k*32<=s<k*32+32]; per[len(x)]+=1
                for s in x: c[s%32]+=1
        print(r,'présent',pres,'/',len(D),'| cellules',n,'| par cellule',dict(sorted(per.items())))
        print('   ',' '.join(f'{int(s) if s==int(s) else s}:{v/n:.2f}' for s,v in sorted(c.items()) if v/n>=.04))
    # charleston : manière, doubles croches, roulements
    man=C();rl=C();land=C();typ=C();spans=C();nb=0;per8=[];odd=C()
    for _,name,_,t in D:
        if 'hat' not in t: continue
        ev=sorted({round(e[0]*12)/12 for e in t['hat']['ev'] if e[0]<128}); nb+=8
        g=[s for s in ev if abs(s-round(s))<.02]; 
        d=len(ev)/8; man['noires' if d<5.5 else 'croches' if d<9 else 'dense' if d<13 else 'très dense']+=1
        i=0;k=0
        while i<len(ev):
            j=i
            while j+1<len(ev) and ev[j+1]-ev[i if j==i else j]<.8: j+=1
            if j>i:
                gap=round((ev[j]-ev[i])/(j-i),2); e=ev[j]+gap; k+=1; typ[gap]+=1; rl[round(ev[i]%16,1)]+=1; land[round(e%16)]+=1; spans[round(e-ev[i],1)]+=1
            i=j+1
        per8.append(k)
        for s in g:
            if round(s)%2: odd[round(s)%16]+=1
    print('hat manières',dict(man),'| roulements par 8 mes',sorted(per8),'\n   départ',rl.most_common(10),'\n   retombe',land.most_common(8),'\n   écart',typ.most_common(6),'durée',spans.most_common(8),'\n   doubles impaires/mes',{k:round(v/nb,2) for k,v in sorted(odd.items())})
    # 808 : hauteurs
    iv=C();ln=[]
    for _,_,_,t in D:
        if '808' not in t: continue
        ps=[e[1] for e in t['808']['ev']]; root=C(ps).most_common(1)[0][0]
        for p in ps: iv[p-root]+=1
        ln+=[e[3] for e in t['808']['ev']]
    tot=sum(iv.values()); print('808 hauteurs',[(k,round(100*v/tot)) for k,v in iv.most_common(10)],'durée méd',sorted(ln)[len(ln)//2])
    # vélocités
    for r in('kick','clap','snare','hat','808','open'):
        v=[e[2] for _,_,_,t in D if r in t for e in t[r]['ev']]; fl=sum(1 for _,_,_,t in D if r in t and len({e[2] for e in t[r]['ev']})==1); 
        v.sort(); print('vel',r,v[len(v)//10],v[len(v)//2],v[9*len(v)//10],'plates',fl)

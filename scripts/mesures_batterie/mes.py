"""Formes, changements et liens, kit par kit. Usage : python mes.py <tresi-sources> dream|uzi|billboard|utopia,nudy"""
import os,sys,collections,random
sys.path.insert(0,os.path.dirname(os.path.abspath(sys.argv[0])))
from songs import songs
C=collections.Counter
NOT_TRAP={'billboard':['Dior','Mr. Jones','GATTI','ZAZA','Vamp','Miss The Rage','Godzilla','Cardi','Industry','Tyler Herro','Calling My Phone','Rockstar','Goodbyes']}
def build(S,kits):
    out=[]
    for kit,name,tempo,tr in songs(S):
        if kit not in kits: continue
        if any(w in name for w in NOT_TRAP.get(kit,[])): continue
        parts=C(p for r,p,f,n in tr if p)
        best=None
        for p in (list(parts) or ['']):
            t={}
            for r,q,f,n in tr:
                if q not in('',p): continue
                f=2 if tempo and tempo<100 else 1
                a=int(n[0][0]*f//16) if kit=='billboard' else 0
                ev=[(x[0]*f-a*16,x[2],x[3],x[1]*f) for x in n if x[0]*f-a*16<128]
                if not ev: continue
                L=max(e[0] for e in ev)/16; L=next(k for k in(1,2,4,8) if L<k+1e-6)
                if kit!='billboard' and L<8 and ev[0][0]>=16 : L=8
                full=[(e[0]+k*16*L,)+e[1:] for k in range(8//L) for e in ev]
                d=t.setdefault(r,{'ev':[],'L':0}); d['ev']+=full; d['L']=max(d['L'],L)
            if best is None or len(t)>len(best): best=t
        out.append((kit,name,tempo,best))
    return out
def q(x): return round(x*4)/4
def bars(t,r,size=1):
    s=[set() for _ in range(8//size)]
    for e in t[r]['ev']:
        x=q(e[0])
        if x<128: s[int(x//(16*size))].add(x%(16*size))
    return [frozenset(b) for b in s]
def letters(seq):
    m={};return ''.join(m.setdefault(b,'ABCDEFGH'[len(m)]) for b in seq)
def main():
    kits=sys.argv[2].split(','); data=build(sys.argv[1],kits)
    print('morceaux',len(data),C(d[0] for d in data))
    for r in('kick','808','cs','hat','open','perc','kit'):
        s1,s2,s4=C(),C(),C();chg=[];n8=0;dens=[];half=0;lastnew=0;c8=0
        for kit,name,tempo,t in data:
            rs={'cs':['clap','snare'],'kit':['kick','clap','snare','hat','open','perc']}.get(r,[r])
            rs=[x for x in rs if x in t]
            if not rs: continue
            if r=='kit' and len(rs)<3: continue
            def comb(size): 
                cs=[bars(t,x,size) for x in rs]; return [tuple(c[i] for c in cs) for i in range(8//size)]
            dens.append(sum(len(b) for x in rs for b in bars(t,x))/8)
            if max(t[x]['L'] for x in rs)==8 or kit!='billboard':
                n8+=1; b1,b2,b4=map(comb,(1,2,4))
                s1[letters(b1)]+=1; s2[letters(b2)]+=1; s4[letters(b4)]+=1
                diff=lambda a,b:sum(len(x^y) for x,y in zip(a,b)); tot=lambda a:sum(map(len,a))
                chg.append((diff(b2[0],b2[1]),diff(b2[0],b2[2]),diff(b2[1],b2[3]),tot(b2[0])))
                lastnew+= b1[7] not in b1[:7]
        dens.sort()
        if not n8: continue
        m=lambda i:sum(c[i] for c in chg)/max(1,sum(c[3] for c in chg))
        print(f'\n[{r}] boucles 8 mes {n8} | densité/mes méd {dens[len(dens)//2]:.1f} (q {dens[len(dens)//4]:.1f}-{dens[3*len(dens)//4]:.1f})')
        print('  2 mes:',s2.most_common(9)); print('  4 mes:',dict(s4)); print('  1 mes:',s1.most_common(9))
        print('  coups changés c1/c2 %.0f%% c1/c3 %.0f%% c2/c4 %.0f%% | mesure 8 inédite %d/%d'%(100*m(0),100*m(1),100*m(2),lastnew,n8))
    # ce qui change entre les moitiés, par pas et par mesure
    for r in('kick','808','cs','hat','open','perc'):
        add=C();rem=C();nb=C()
        for kit,name,tempo,t in data:
            for x in({'cs':['clap','snare']}.get(r,[r])):
                if x not in t or kit=='billboard': continue
                b=bars(t,x)
                for i in range(4,8):
                    for s in b[i]-b[i-4]: add[int(s)]+=1; nb[i+1]+=1
                    for s in b[i-4]-b[i]: rem[int(s)]+=1; nb[i+1]+=1
        print('moitié 2 vs 1',r,'ajouts',sorted(add.items(),key=lambda z:-z[1])[:7],'retraits',sorted(rem.items(),key=lambda z:-z[1])[:7],'mesures',dict(sorted(nb.items())))
    # liens : coïncidences observées / attendues si on prend la piste d'un autre morceau
    print('\nliens (coïncidences par boucle ; attendu = piste d’un autre morceau)')
    pairs=[('kick','808'),('kick','clap'),('kick','snare'),('kick','hat'),('kick','open'),('kick','perc'),('clap','perc'),('snare','perc'),('808','perc'),('hat','open'),('808','clap'),('hatfill','kick'),('hatfill','perc'),('hatfill','808'),('hatfill','snare')]
    def st(t,r):
        if r=='hatfill':
            if 'hat' not in t:return None
            return {int(q(e[0])) for e in t['hat']['ev'] if q(e[0])%2!=0 and q(e[0])<128}
        if r not in t:return None
        return {int(q(e[0])) for e in t[r]['ev'] if q(e[0])<128}
    rnd=random.Random(1)
    for a,b in pairs:
        L=[(st(t,a),st(t,b)) for _,_,_,t in data]; L=[(x,y) for x,y in L if x and y]
        if len(L)<6: print(a,b,'trop peu',len(L)); continue
        obs=sum(len(x&y) for x,y in L); base=sum(len(x&y2) for i,(x,_) in enumerate(L) for j,(_,y2) in enumerate(L) if i!=j)/(len(L)-1)
        ge=le=0
        for _ in range(2000):
            p=list(range(len(L))); rnd.shuffle(p); v=sum(len(L[i][0]&L[p[i]][1]) for i in range(len(L))); ge+=v>=obs; le+=v<=obs
        na=sum(len(x) for x,_ in L); nb=sum(len(y) for _,y in L)
        print(f'{a:8}{b:7} n={len(L):3} obs {obs} attendu {base:.0f} rapport {obs/max(base,.1):.2f} p={min(ge,le)/2000:.3f} | {100*obs/na:.0f}% des {a} avec {b}, {100*obs/nb:.0f}% des {b} avec {a}')
if __name__=="__main__": main()

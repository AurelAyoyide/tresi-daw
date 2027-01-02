"""Inventaire des morceaux à pistes séparées : rôle de chaque fichier, tempo, place du contretemps.

Usage : python songs.py <dossier tresi-sources>"""
import os,sys,re
sys.path.insert(0,os.path.dirname(os.path.abspath(sys.argv[0])))
from lire import load
KITS={'billboard':'billboard-drum-kit','dream':'babyxprod-american-dream','uzi':'uzi-ultimate-midi','utopia':'babyxprod-utopia','nudy':'young-nudy-ea'}
def role(f):
    f=f.lower()
    if re.search(r'op(en)? ?hat|op hat',f):return 'open'
    if re.search(r'hi-?hat|hat\b|hats|hh|hat ',f):return 'hat'
    if 'kick' in f and '808' not in f:return 'kick'
    if 'snclap' in f or 'clap' in f:return 'clap'
    if 'snap' in f:return 'clap'
    if 'snare' in f or 'rim' in f:return 'snare'
    if '808' in f or re.search(r'\bsub\b',f):return '808'
    if 'perc' in f or 'tom' in f or 'shaker' in f or 'cowbell' in f:return 'perc'
    return None
def part(f):
    m=re.search(r'part #?(\d)|pt_(\d)|section ([a-z])|(chrous)',f.lower()); return next((g for g in m.groups() if g),'') if m else ''
def songs(S):
    for kit,d in KITS.items():
        for root,_,fs in os.walk(os.path.join(S,d)):
            fs=[f for f in fs if f.lower().endswith('.mid') and role(f)]
            if len(fs)<3: continue
            name=os.path.basename(os.path.dirname(root) if kit=='billboard' else root)
            if kit=='uzi' and len(fs)>40: continue
            tr=[];tempo=None
            for f in sorted(fs):
                try: t,n=load(os.path.join(root,f))
                except Exception: continue
                if n: tr.append((role(f),part(f),f,n)); tempo=tempo or t
            yield kit,name.encode('ascii','ignore').decode().strip(),tempo,tr
if __name__=='__main__':
    for kit,name,tempo,tr in songs(sys.argv[1]):
        print('##',kit,name,tempo)
        bb={}
        for r,p,f,n in tr:
            a=int(n[0][0]//16); L=n[-1][0]/16-a
            print('   %-5s %-2s %-34s n%3d b%3d L%.1f'%(r,p,f[-44:].encode('ascii','ignore').decode()[:34],len(n),a,L), ' '.join(str(round(x[0]%16*2)/2).replace('.0','') for x in n[:12]) if r in('clap','snare','kick') else '')

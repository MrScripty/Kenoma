from state import *
import json,sys,collections,os
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
for d in ('dump','dump4'):
    D,c=load(f'{d}/brachialis-90-0.01.json'); D1,_=load(f'{d}/brachialis-90-0.5916.json'); cells=D['cells']; R=np.array(D['reference']); reg=[x['region'] for x in cells]
    X0=np.array(D['now']);X1=np.array(D1['now'])
    It=[i for i,r in enumerate(reg) if r=='InternalTendon']; Tn=[i for i,r in enumerate(reg) if r=='InsertionTendon']
    nT=set(n for i in Tn for n in cells[i]['nodes']); 
    byn=collections.defaultdict(list)
    for i in It:
        for n in cells[i]['nodes']: byn[n].append(i)
    # connected pieces of the sheet by shared faces (4 nodes)
    left=set(It); comps=[]
    while left:
        st=[left.pop()]; comp=st[:]
        while st:
            i=st.pop(); cnt=collections.Counter(j for n in cells[i]['nodes'] for j in byn[n] if j in left)
            for j,k in cnt.items():
                if k>=4 and j in left: left.remove(j); st.append(j); comp.append(j)
        comps.append(comp)
    h=np.ptp(R[cells[0]['nodes']],axis=0)[0]; cT=np.array([R[cells[i]['nodes']].mean(0) for i in Tn])
    print('==',d,'sheet cubes',len(It),'tissue cm3',round(sum(cells[i]['fill'] for i in It)*h**3*1e6,2),'tendon cubes',len(Tn))
    for comp in sorted(comps,key=len,reverse=True):
        shared=max(len(nT&set(cells[i]['nodes'])) for i in comp); p=np.array([R[cells[i]['nodes']].mean(0) for i in comp]); up=(E-p)@ax*1e3
        gap=min(np.linalg.norm(cT-q,axis=1).min() for q in p)*1e3
        u=np.mean([np.linalg.norm((X1-X0)[cells[i]['nodes']].mean(0)) for i in comp])*1e3
        print(f'   piece of {len(comp)} cubes, {up.min():.0f} to {up.max():.0f} mm up; most corners shared with the tendon by one cube {shared} (4 = a face); centre to nearest tendon centre {gap:.0f} mm; moves {u:.0f} mm; fill mean {np.mean([cells[i]["fill"] for i in comp]):.2f}')

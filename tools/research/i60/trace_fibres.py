from state import *
import collections
def run(rel,act):
    d0,a=load(rel); d1,b=load(act); R=np.array(d0['reference']); X0=np.array(d0['now']); X1=np.array(d1['now'])
    cells=d0['cells']; lo=R.min(0); h=np.ptp(R[cells[0]['nodes']],axis=0)[0]
    corner=np.array([R[c['nodes']].min(0) for c in cells]); idx={tuple(np.round((q-lo)/h).astype(int)):i for i,q in enumerate(corner)}
    orig=set(d0['origin']); ins=set(d0['insertion'])
    def cell(p): return idx.get(tuple(np.floor((p-lo)/h+1e-9).astype(int)))
    def mapped(p,i,X):
        n=np.array(cells[i]['nodes']); r=R[n]; t=(p-corner[i])/h
        w=np.prod(np.where(r-corner[i]>h/2,t,1-t),axis=1); return w@X[n]
    def go(p,i,s):
        path=[(p,i)]; 
        for _ in range(2000):
            f=s*np.array(cells[i]['fibre']); q=p+f/np.linalg.norm(f)*h*0.1; j=cell(q)
            if j is None:
                # step sideways onto the next cube, up to one cube off, if it lies ahead
                k=np.floor((p-lo)/h+1e-9).astype(int); u=f/np.linalg.norm(f); best=None
                for d in np.ndindex(3,3,3):
                    d=np.array(d)-1; m=idx.get(tuple(k+d))
                    if m is None or not d.any(): continue
                    ahead=d@u/np.linalg.norm(d)
                    if ahead>0.5 and (best is None or ahead>best[0]): best=(ahead,m)
                if best is None: return path,'free surface'
                j=best[1]; q=np.clip(q,corner[j]+1e-6,corner[j]+h-1e-6)
            if cells[j]['region']!='Muscle': return path+[(q,j)],cells[j]['region']
            p,i=q,j; path.append((p,i))
        return path,'loop'
    tally=collections.Counter(); L=collections.defaultdict(list)
    for i,c in enumerate(cells):
        if c['region']!='Muscle' or c['fill']<.02: continue
        p=corner[i]+h/2; v=c['fill']*h**3*1e6
        fwd,e1=go(p,i,1); back,e0=go(p,i,-1)
        # origin end: is the last cell touching a bound origin node?
        near=min((np.linalg.norm(back[-1][0]-R[n]) for n in orig),default=9)
        e0='bound origin' if near<1.0*h else 'not at a bound node'
        path=back[::-1]+fwd[1:]
        def length(X):
            q=np.array([mapped(p,i,X) for p,i in path]); return np.linalg.norm(np.diff(q,axis=0),axis=1).sum(),np.linalg.norm(q[-1]-q[0])
        l=(length(R),length(X0),length(X1)); tally[(e0,e1)]+=v; L[(e0,e1)].append((v,l))
    tot=sum(tally.values())
    for k,v in tally.most_common():
        w=np.array([x[0] for x in L[k]]); g=lambda s,j: np.average([x[1][s][j] for x in L[k]],weights=w)*1e3
        print(f'{k[0]:20s} -> {k[1]:16s} {100*v/tot:5.1f} % | path at rest {g(0,0):5.1f}, relaxed {g(1,0):5.1f}, active {g(2,0):5.1f} mm | end to end {g(0,1):5.1f}, {g(1,1):5.1f}, {g(2,1):5.1f}')
if 0:
    pass

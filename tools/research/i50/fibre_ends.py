from state import *
import sys,json
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
ENDS=[]
def study(rel,act,seeds=1500,verbose=True):
    d0,c0=load(rel); d1,c1=load(act); R=np.array(d0['reference']); X0=np.array(d0['now']); X1=np.array(d1['now']); cells=d0['cells']; h=np.ptp(R[cells[0]['nodes']],axis=0)[0]
    corner=np.array([R[c['nodes']].min(0) for c in cells]); lo=corner.min(0); key=np.round((corner-lo)/h).astype(int); n=key.max(0)+1
    grid=-np.ones(n+4,int); grid[tuple((key+2).T)]=np.arange(len(cells)); reg=np.array([c['region'] for c in cells]); fill=np.array([c['fill'] for c in cells]); a=np.array([c['fibre'] for c in cells]); mus=reg=='Muscle'
    order=np.array([[np.argmin(np.abs(R[c['nodes']]-(corner[i]+np.array(b)*h)).sum(1)) for b in np.ndindex(2,2,2)] for i,c in enumerate(cells)]); nodes=np.array([np.array(c['nodes'])[order[i]] for i,c in enumerate(cells)])
    def at(p):
        q=np.floor((p-lo)/h).astype(int)+2
        return -1 if (q<0).any() or (q>=n+4).any() else grid[tuple(q)]
    def direction(p,ref):   # fill-weighted, sign-aligned, interpolated between cube centres
        g=(p-lo)/h-.5; b=np.floor(g).astype(int); t=g-b; s=np.zeros(3)
        for o in np.ndindex(2,2,2):
            q=b+np.array(o)+2
            if (q<0).any() or (q>=n+4).any(): continue
            i=grid[tuple(q)]
            if i<0 or not mus[i]: continue
            w=np.prod(np.where(o,t,1-t))*fill[i]; s+=w*a[i]*(1 if a[i]@ref>=0 else -1)
        m=np.linalg.norm(s); return s/m if m>1e-9 else None
    def place(p,i,X):
        t=(p-corner[i])/h; W=np.array([np.prod(np.where(b,t,1-t)) for b in np.ndindex(2,2,2)]); return W@X[nodes[i]]
    rng=np.random.default_rng(1); idx=np.where(mus&(fill>.3))[0]; pick=rng.choice(idx,min(seeds,len(idx)),p=fill[idx]/fill[idx].sum(),replace=True); out=[]
    for s in pick:
        ends=[]
        for sense in (1,-1):
            p=corner[s]+h/2; r=a[s]*sense; pts=[(p,s)]
            for _ in range(4000):
                v=direction(p,r)
                if v is None: break
                m=direction(p+v*h*.125,v); v=m if m is not None else v; p2=p+v*h*.25; i=at(p2)
                if i<0: break
                pts.append((p2,i)); 
                if not mus[i]: break
                p,r=p2,v
            ends.append(pts)
        path=ends[1][::-1]+ends[0][1:]
        if len(path)<8: continue
        ps=path[0]; pe=path[-1]; e0=[place(q[0],q[1],X0) for q in (ps,pe)]; e1=[place(q[0],q[1],X1) for q in (ps,pe)]; dr=(e0[1]-e0[0])/np.linalg.norm(e0[1]-e0[0]); bound=np.linalg.norm(R[d0['origin']]-ps[0],axis=1).min()
        ENDS.append([(e1[0]-e0[0])@dr*1e3,-(e1[1]-e0[1])@dr*1e3,bound*1e3,np.linalg.norm(e1[0]-e0[0])*1e3,np.linalg.norm(e1[1]-e0[1])*1e3,reg[pe[1]]!='Muscle',(E-ps[0])@ax*1e3,(E-pe[0])@ax*1e3])
        L=[]
        for X in (R,X0,X1):
            q=np.array([place(p,i,X) for p,i in path]); q=q[::4] if len(q)>12 else q
            L+=[np.linalg.norm(np.diff(q,axis=0),axis=1).sum(),np.linalg.norm(q[-1]-q[0])]
        out.append(L+[reg[path[-1][1]]!='Muscle'])
    L=np.array(out,float)*1e3; m=np.median
    if verbose: print(f'{len(L)} fibres; reach a tendon {100*np.mean(L[:,6]>0):.0f} %')
    for j,nm in ((0,'built'),(2,'relaxed'),(4,'active')): print(f'   {nm:8s} path {m(L[:,j]):6.1f}  end to end {m(L[:,j+1]):6.1f} mm; path over end to end, median {m(L[:,j]/L[:,j+1]):.2f}, 90 % {np.percentile(L[:,j]/L[:,j+1],90):.2f}')
    r=lambda j:m(L[:,4+j]/L[:,2+j]); print(f'   relaxed -> active: path x{r(0):.2f}, end to end x{r(1):.2f}')

if __name__=='__main__':
    for t,r_,a_ in ((sys.argv[1],sys.argv[1],sys.argv[2]),):
        ENDS.clear(); print('==',t); study(r_,a_,seeds=500); q=np.array(ENDS,float); ten=q[:,5]>0
        def row(n,m):
            if m.sum(): print(f'   {n:34s} {100*m.mean():3.0f} % | upper end comes in {q[m,0].mean():5.1f} mm (moves {q[m,3].mean():4.1f}), lower end {q[m,1].mean():5.1f} (moves {q[m,4].mean():4.1f}) | upper end to nearest bound node {np.median(q[m,2]):4.1f} mm')
        row('all',np.ones(len(q),bool)); row('upper end within 6 mm of bound',q[:,2]<6); row('upper end farther than 6 mm',q[:,2]>=6)
        row('lower end on tendon or sheet',ten); row('lower end in the free surface',~ten)
        for a,b in ((-60,0),(0,10),(10,20),(20,45),(45,200)): row(f'lower end {a} to {b} mm up the arm',(q[:,7]>=a)&(q[:,7]<b))

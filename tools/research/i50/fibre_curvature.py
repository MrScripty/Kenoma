from state import *
import sys,json
CUR=[]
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
        L=[]
        for X in (R,X0,X1):
            q=np.array([place(p,i,X) for p,i in path]); q=q[::4] if len(q)>12 else q
            L+=[np.linalg.norm(np.diff(q,axis=0),axis=1).sum(),np.linalg.norm(q[-1]-q[0])]
        cur=[]
        for X in (R,X0,X1):
            q=np.array([place(p,i,X) for p,i in path]); nq=len(q); kq=max(2,nq//4); a_=q[kq]-q[0]; b_=q[-1]-q[-1-kq]; mid=np.linalg.norm(np.diff(q[kq//2:nq-kq//2:4],axis=0),axis=1).sum(); a_/=np.linalg.norm(a_); b_/=np.linalg.norm(b_); m3=q[nq//2]; A_,B_,C_=np.linalg.norm(m3-q[0]),np.linalg.norm(q[-1]-m3),np.linalg.norm(q[-1]-q[0]); ar=np.linalg.norm(np.cross(m3-q[0],q[-1]-q[0]))/2; cur+=[np.arccos(np.clip(a_@b_,-1,1))/max(mid,1e-6),4*ar/(A_*B_*C_)]
        CUR.append(cur)
        out.append(L+[reg[path[-1][1]]!='Muscle'])
    L=np.array(out,float)*1e3; m=np.median
    if verbose: print(f'{len(L)} fibres; reach a tendon {100*np.mean(L[:,6]>0):.0f} %')
    for j,nm in ((0,'built'),(2,'relaxed'),(4,'active')): print(f'   {nm:8s} path {m(L[:,j]):6.1f}  end to end {m(L[:,j+1]):6.1f} mm; path over end to end, median {m(L[:,j]/L[:,j+1]):.2f}, 90 % {np.percentile(L[:,j]/L[:,j+1],90):.2f}')
    r=lambda j:m(L[:,4+j]/L[:,2+j]); print(f'   relaxed -> active: path x{r(0):.2f}, end to end x{r(1):.2f}')

if __name__=='__main__':
    CUR.clear(); study(sys.argv[1],sys.argv[2],seeds=400); q=np.array(CUR)
    for j,n in enumerate(('built','relaxed','active')): print(f'   {n:8s} curvature per metre: end quarters against each other, median {np.median(q[:,2*j]):5.1f}; circle through ends and middle, median {np.median(q[:,2*j+1]):5.1f} (10-90 %: {np.percentile(q[:,2*j+1],10):.1f}-{np.percentile(q[:,2*j+1],90):.1f})')

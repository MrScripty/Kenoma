import json,sys,collections
import numpy as np
xi=np.array([[(k>>0)&1,(k>>1)&1,(k>>2)&1] for k in range(8)])
def load(f):
    d=json.load(open(f)); R=np.array(d['reference']);X=np.array(d['now']); out=[]
    for c in d['cells']:
        n=c['nodes']; r=R[n]; h=np.ptp(r,axis=0)
        s=np.sign(r-r.mean(0)); g=s/(4*h)          # centre gradients, any corner order
        F=X[n].T@g; a=np.array(c['fibre']); lam=np.linalg.norm(F@a)
        out.append((c['region'],c['fill'],lam,np.linalg.det(F),r.mean(0),X[n].mean(0),F,a,h.prod()*c['fill']))
    return d,out
if __name__=='__main__':
    for f in sys.argv[1:]:
        d,o=load(f); print(f.split('/')[-1])
        for reg in ('OriginTendon','Muscle','InternalTendon','InsertionTendon'):
            s=[c for c in o if c[0]==reg]
            if not s: continue
            l=np.array([c[2] for c in s]);w=np.array([c[8] for c in s]);i=np.argsort(l);cw=np.cumsum(w[i])/w.sum()
            q=[l[i][np.searchsorted(cw,p)] for p in (.05,.25,.5,.75,.95)]
            # greatest stretch in any direction
            m=np.array([np.linalg.svd(c[6],compute_uv=False)[0] for c in s])[i]
            print(f'  {reg:16s} {len(s):4d} cubes {w.sum()*1e6:7.2f} cm3 | along the fibres 5,25,50,75,95%:',np.round(q,3),'| greatest stretch in any direction, median', round(float(np.average(m,weights=w[i])),2))

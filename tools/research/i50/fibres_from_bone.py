from state import *
import json,sys
from scipy.spatial import cKDTree
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
R='../../../models/arm/tissue.json'
t=json.load(open(R)); hb=[b for b in t['bones'] if b['name']=='humerus'][0]['surface']; H=np.array(hb['vertices'],float).reshape(-1,3); T=np.array(hb['triangles']).reshape(-1,3)
C=H[T].mean(1); N=np.cross(H[T[:,1]]-H[T[:,0]],H[T[:,2]]-H[T[:,0]]); N/=np.linalg.norm(N,axis=1)[:,None]
D0,c0=load(sys.argv[1]); D1,c1=load(sys.argv[2])
k=[i for i,x in enumerate(c0) if x[0]=='Muscle']; P=np.array([c0[i][4] for i in k]); a=np.array([c0[i][7] for i in k]); w=np.array([c0[i][8] for i in k]); r=np.array([c1[i][2]/c0[i][2] for i in k])
X=np.array(D0['reference']); o=cKDTree(X[D0['origin']]); d=o.query(P)[0]*1e3; n=N[cKDTree(C).query(P)[1]]
ang=np.degrees(np.arccos(np.clip(abs(a@ax),0,1))); nb=np.degrees(np.arcsin(np.clip(abs((a*n).sum(1)),0,1)))
print('distance from the bound origin | tissue % | fibre angle to the bone\'s axis, median, 90% | angle out of the bone\'s surface, median | shortens to')
for p,q in ((0,6),(6,12),(12,20),(20,35),(35,90)):
    m=(d>=p)&(d<q)
    if m.sum(): print(f'  {p:2d}-{q:2d} mm  {100*w[m].sum()/w.sum():5.0f} %   {np.median(ang[m]):4.0f} {np.percentile(ang[m],90):4.0f}      {np.median(nb[m]):4.0f}     {np.average(r[m],weights=w[m]):.2f}')
print('by the fibre\'s own angle to the axis:')
for p,q in ((0,10),(10,20),(20,35),(35,55),(55,90)):
    m=(ang>=p)&(ang<q)
    if m.sum(): print(f'  {p:2d}-{q:2d} deg {100*w[m].sum()/w.sum():5.0f} % of tissue, shortens to {np.average(r[m],weights=w[m]):.2f}')

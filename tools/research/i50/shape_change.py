from state import *
import json
R='../../../models/arm/tissue.json'
t=json.load(open(R)); V=np.array([m for m in t['muscles'] if m['name']=='biceps_long'][0]['surface']['vertices'],float).reshape(-1,3)
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
r=V.mean(0)-S; ant=r-ax*(r@ax); ant/=np.linalg.norm(ant); lat=np.cross(ax,ant); Q=np.stack([ax,ant,lat])
for a,b,n in (('dump/brachialis-90-0.01.json','dump/brachialis-90-0.5916.json','8 mm'),('dump4/brachialis-90-0.01.json','dump4/brachialis-90-0.5916.json','4 mm'),('o-full/brachialis-90-0.01.json','o-full/brachialis-90-0.5916.json','8 mm full origin')):
    D0,c0=load(a); D1,c1=load(b); X0=np.array(D0['now']);X1=np.array(D1['now'])
    up=np.array([(E-c[4])@ax*1e3 for c in c0]); w=np.array([c[8] for c in c0]); reg=np.array([c[0] for c in c0])
    # contraction step alone, relaxed -> active, in arm axes
    G=np.array([Q@(y[6]@np.linalg.inv(x[6]))@Q.T for x,y in zip(c0,c1)]); f=np.array([Q@(x[6]@x[7]) for x in c0]); f/=np.linalg.norm(f,axis=1)[:,None]
    lam=np.array([np.linalg.norm(g@u) for g,u in zip(G,f)])
    print('==',n)
    for lo,hi in ((10,50),(50,90),(90,140),(10,140)):
        k=(reg=='Muscle')&(up>=lo)&(up<hi)&(abs(np.linalg.det(G))>0)
        M=np.average(G[k],axis=0,weights=w[k]); fm=(f[k]*w[k][:,None]*np.sign(f[k][:,:1])).sum(0); fm/=np.linalg.norm(fm)
        C=M.T@M; parts=[fm[i]*fm[j]*(C-np.eye(3))[i,j] for i,j in ((0,0),(1,1),(2,2))]+[2*fm[i]*fm[j]*C[i,j] for i,j in ((0,1),(0,2),(1,2))]
        print(f'  {lo:3d}-{hi:3d} mm up: along {M[0,0]:.2f}, forward {M[1,1]:.2f}, sideways {M[2,2]:.2f}; fibres (tissue mean) {np.average(lam[k],weights=w[k]):.2f}, of the mean motion {np.linalg.norm(M@fm):.2f}; mean fibre dir {fm.round(2)}; share of its shortening: along {parts[0]/sum(parts):.2f} fwd {parts[1]/sum(parts):.2f} side {parts[2]/sum(parts):.2f} shears al-fwd {parts[3]/sum(parts):.2f} al-side {parts[4]/sum(parts):.2f} f-s {parts[5]/sum(parts):.2f}')
    # how the sheet and tendon move: mean displacement relaxed->active by region
    for reg_ in ('InternalTendon','InsertionTendon'):
        k=[i for i,c in enumerate(c0) if c[0]==reg_]; u=np.array([Q@(c1[i][5]-c0[i][5])*1e3 for i in k]); l=np.array([c1[i][2]/c0[i][2] for i in k]); order=np.argsort([-up[i] for i in k])
        print('  ',reg_,'from its top down: up',np.round([up[k[i]] for i in order][::max(1,len(k)//6)]),'moved along/forward/side mm',[tuple(u[i].round(1)) for i in order][::max(1,len(k)//6)],'stretch median',np.median(l).round(2))

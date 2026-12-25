from state import *
import sys
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
import json
t=json.load(open('../../../models/arm/tissue.json')); V=np.array([m for m in t['muscles'] if m['name']=='biceps_long'][0]['surface']['vertices'],float).reshape(-1,3)
r=V.mean(0)-S; ant=r-ax*(r@ax); ant/=np.linalg.norm(ant)
D0,c0=load(sys.argv[1]); D1,c1=load(sys.argv[2]); k=[i for i,x in enumerate(c0) if x[0]=='Muscle']
P0=np.array([c0[i][5] for i in k]); P1=np.array([c1[i][5] for i in k]); w=np.array([c0[i][8] for i in k]); up=(E-P0)@ax*1e3; fw=(P0-S)@ant*1e3; u=(P0-P1)@ax*1e3; lr=np.array([c0[i][2] for i in k]); la=np.array([c1[i][2] for i in k])
print('rows: height up the arm; columns: back to front fifths by tissue | moves up the arm mm / stretch relaxed / active')
for a in range(0,160,20):
    m=(up>=a)&(up<a+20)
    if m.sum()<5: continue
    o=np.argsort(fw[m]); cw=np.cumsum(w[m][o])/w[m].sum(); row=[]
    for q in range(5):
        j=o[(cw>q/5)&(cw<=(q+1)/5)]
        if len(j): W=w[m][j]; row.append(f'{np.average(u[m][j],weights=W):5.1f}/{np.average(lr[m][j],weights=W):.2f}/{np.average(la[m][j],weights=W):.2f}')
    print(f'{a:4d}-{a+20:3d}  '+'  '.join(row))

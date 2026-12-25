from state import *
import sys,json
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
v,h='',''
D0,c0=load(sys.argv[1]); D1,c1=load(sys.argv[2])
X0=np.array(D0['now']); X1=np.array(D1['now']); ins=D0['insertion']; print('bound insertion nodes',len(ins),'their centre up the humerus line',round((E-np.array(D0['reference'])[ins].mean(0))@ax*1e3,1))
k=[i for i,x in enumerate(c0) if x[0] in('InternalTendon','InsertionTendon')]; R=np.array([c0[i][4] for i in k]); up=(E-R)@ax*1e3; u=np.array([np.linalg.norm(c1[i][5]-c0[i][5]) for i in k])*1e3; w=np.array([c0[i][8] for i in k]); l=np.array([c1[i][2] for i in k]); g=np.array([np.linalg.svd(c1[i][6],compute_uv=False)[0] for i in k]); f=np.array([c0[i][1] for i in k])
reg=np.array([c0[i][0][:8] for i in k])
print(' level (rest) mm | cubes sheet, tendon | tissue cm2 across | moves mm 10/50/90 % | stretch along fibres, greatest any way (medians)')
for a in range(70,-55,-10):
    m=(up>=a)&(up<a+10)
    if m.sum(): print(f'  {a:4d}..{a+10:3d}   {np.sum(reg[m]=="Internal"):3d} {np.sum(reg[m]!="Internal"):3d}   {w[m].sum()/.01*1e4:5.2f}    {np.percentile(u[m],[10,50,90]).round(0)}   {np.median(l[m]):.2f} {np.median(g[m]):.2f}')

import io,contextlib,re
from state import *
import trace_fibres as T
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
import json
t=json.load(open('../../../models/arm/tissue.json')); V=np.array([m for m in t['muscles'] if m['name']=='biceps_long'][0]['surface']['vertices'],float).reshape(-1,3)
r=V.mean(0)-S; ant=r-ax*(r@ax); ant/=np.linalg.norm(ant)
def angle(f):
    d,c=load(f); m=[x for x in c if x[0]=='Muscle']; P=np.array([x[4] for x in m]); w=np.array([x[8] for x in m])
    lev=(P-S)@ax; q=(lev-lev.min())/np.ptp(lev); k=(q>.3)&(q<.7); out=[]
    for X in (np.array([x[7] for x in m]),np.array([x[6]@x[7] for x in m])):
        s=np.sign(np.array([x[7] for x in m])@ax); X=X*s[:,None]; X=X/np.linalg.norm(X,axis=1)[:,None]; M=(X[k]*w[k][:,None]).sum(0); out.append(np.degrees(np.arctan2(M@ant,M@ax)))
    lam=np.array([x[2] for x in m]); return out,np.average(lam,weights=w)
arm={}
for l in open('bend-8.log'):
    m=re.search(r'(\d+)° a0.01.*line moment arm \+([\d.]+)',l)
    if m: arm[int(m[1])]=float(m[2])
A=[20,40,60,80,90]; print('line moment arms mm',arm)
shorten=[0]
for a,b in zip(A,A[1:]): shorten.append(shorten[-1]+(arm[a]+arm[b])/2*np.radians(b-a))
print('muscle-tendon shortening from 20 deg, mm',np.round(shorten,1))
for h in ('8','6'):
    path=[];chord=[];ang=[];lam=[]
    for a in A:
        f=f'bend-{h}/brachialis-{a}-0.01.json'; b=io.StringIO()
        with contextlib.redirect_stdout(b): T.run(f,f)
        P=C=W=0
        for l in b.getvalue().split('\n'):
            if l.startswith('bound origin') and 'free surface' not in l and 'loop' not in l:
                w=float(re.search(r'([\d.]+) %',l)[1]); n=re.search(r'relaxed\s+([\d.]+)',l)[1]; e=re.search(r'end to end\s+[\d.]+,\s+([\d.]+)',l)[1]; P+=w*float(n);C+=w*float(e);W+=w
        path.append(P/W);chord.append(C/W); (r0,n0),l0=angle(f); ang.append(n0); lam.append(l0)
    path,chord=map(np.array,(path,chord))
    sl=lambda y:-np.polyfit(shorten,y,1)[0]
    print(f'{h} mm: fibres traced {W:.0f} % of tissue; path {path.round(1)}, end to end {chord.round(1)}; stretch {np.round(lam,3)}; angle to humerus as built {r0:.1f}, relaxed {np.round(ang,1)}')
    print(f'      share of muscle-tendon length change taken by fibres: path {sl(path):.2f}, end to end {sl(chord):.2f}; step by step {np.round(-np.diff(chord)/np.diff(shorten),2)}  (living 0.65, IQR 0.49-0.90)')
print('--- every muscle cube, no tracing')
for h in ('8','6'):
    G=[angle(f'bend-{h}/brachialis-{a}-0.01.json')[1] for a in A]
    for L in (105.2,): print(h,'mm: mean stretch falls',round(G[0]-G[-1],3),'; share for a median built path of',L,'mm:',round((G[0]-G[-1])*L/shorten[-1],2))
print('constant-thickness muscle with 0.65 of 24.1 mm taken by fibres of 105.2 mm: 9.0 deg ->',round(float(np.degrees(np.arcsin(np.sin(np.radians(9))/(1-0.65*shorten[-1]/105.2)))),1))

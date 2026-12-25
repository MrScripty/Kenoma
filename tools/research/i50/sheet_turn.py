from state import *
import sys
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
def fit(A,B,w):
    a=np.average(A,axis=0,weights=w); b=np.average(B,axis=0,weights=w); U,s,V=np.linalg.svd((A-a).T@((B-b)*w[:,None])); d=np.sign(np.linalg.det(V.T@U.T)); Q=V.T@np.diag([1,1,d])@U.T
    return Q,a,b
ang=lambda Q:np.degrees(np.arccos(np.clip((np.trace(Q)-1)/2,-1,1)))
for tag in (sys.argv[1],):
    D0,c0=load(sys.argv[1]); D1,c1=load(sys.argv[2])
    reg=np.array([x[0] for x in c0]); P=np.array([x[4] for x in c0]); A=np.array([x[5] for x in c0]); B=np.array([x[5] for x in c1]); w=np.array([x[8] for x in c0]); up=(E-P)@ax*1e3
    T=reg=='InsertionTendon'; H=reg=='InternalTendon'; top=T&(up>-8)&(up<10); low=T&(up<-25)
    # the belly's pull direction: tendon top to the origin's centre, active
    R=np.array(D0['reference']); O=np.array(D1['now'])[D0['origin']].mean(0); pull=O-np.average(B[top],axis=0,weights=w[top]); pull/=np.linalg.norm(pull)
    print('==',tag); print(f'  sheet cubes {H.sum()}, highest {up[H].max() if H.any() else 0:.0f} mm; tendon cubes {T.sum()}')
    for n,m in (('tendon bottom',low),('tendon top',top),('sheet',H)):
        if m.sum()<4: continue
        Q,a,b=fit(A[m],B[m],w[m]); res=B[m]-((A[m]-a)@Q.T+b); mv=(B[m]-A[m])@pull*1e3
        print(f'  {n:14s} relaxed->active: turns {ang(Q):5.1f} deg, moves along the pull {np.average(mv,weights=w[m]):5.1f} mm, change of shape {np.sqrt((res**2).sum(1).mean())*1e3:4.1f} mm')
    if H.sum()>4:
        Q,a,b=fit(A[top],B[top],w[top]); carried=((A[H]-a)@Q.T+b); print(f'  of the sheet\'s movement along the pull, carried rigidly by the tendon top: {np.average((carried-A[H])@pull,weights=w[H])*1e3:5.1f} mm of {np.average((B[H]-A[H])@pull,weights=w[H])*1e3:5.1f}')
        for n,X in (('built',P),('relaxed',A),('active',B)):
            hi=H&(up>18); g=np.average(X[hi],axis=0,weights=w[hi]); t=np.average(X[top],axis=0,weights=w[top]); l=np.average(X[low],axis=0,weights=w[low]); u1=(g-t);u2=(t-l); print(f'     {n:8s} sheet tip to tendon top {np.linalg.norm(u1)*1e3:5.1f} mm, tendon top to bottom {np.linalg.norm(u2)*1e3:5.1f}, bend between {np.degrees(np.arccos(u1@u2/np.linalg.norm(u1)/np.linalg.norm(u2))):4.0f} deg, tip to bottom {np.linalg.norm(g-l)*1e3:5.1f}')

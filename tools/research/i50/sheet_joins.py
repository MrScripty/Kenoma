from state import *
import sys
S=np.array([0.0755013737,1.3147194006,0.164417474]); E=np.array([0.0693446297,1.0450172747,0.2167834037]); ax=(E-S)/np.linalg.norm(E-S)
for tag in (sys.argv[1],):
    D0,c0=load(sys.argv[1]); D1,c1=load(sys.argv[2]); cells=D0['cells']
    reg=np.array([x[0] for x in c0]); P=np.array([x[4] for x in c0]); w=np.array([x[8] for x in c0]); up=(E-P)@ax*1e3; A=np.array([x[7] for x in c0]); fill=np.array([c['fill'] for c in cells])
    H=np.where(reg=='InternalTendon')[0]; T=np.where(reg=='InsertionTendon')[0]; top=T[(up[T]>-8)&(up[T]<10)]; ct=np.average(P[top],axis=0,weights=w[top]); L=np.average(P[H],axis=0,weights=w[H])-ct; L/=np.linalg.norm(L)
    dev=lambda k,v:np.degrees(np.arccos(np.clip(np.abs(A[k]@v),0,1)))
    print('==',tag); print('  sheet fibre to the line sheet->tendon, deg 10/50/90 %:',np.percentile(dev(H,L),[10,50,90]).round(0),' to the arm:',np.percentile(dev(H,ax),[10,50,90]).round(0)); print('  tendon top to the arm:',np.percentile(dev(top,ax),[10,50,90]).round(0),' fill of sheet cubes 10/50/90 %',np.percentile(fill[H],[10,50,90]).round(2))
    # stretch along the line sheet->tendon (carried by the relaxed state) from relaxed to active, by cube
    st=[]
    for i in H:
        F0=c0[i][6];F1=c1[i][6]; v=F0@L; st.append(np.linalg.norm(F1@L)/np.linalg.norm(v))
    print('  relaxed->active stretch of sheet cubes along that line, median',round(float(np.median(st)),2),'; along own fibres',round(float(np.median([c1[i][2]/c0[i][2] for i in H])),2))
    # connection through shared faces, edges, corners
    N=[set(cells[i]['nodes']) for i in range(len(cells))]; ten=list(H)+list(T); 
    for need,nm in ((4,'faces'),(2,'edges'),(1,'corners')):
        par={i:i for i in ten}
        def f(x):
            while par[x]!=x: par[x]=par[par[x]]; x=par[x]
            return x
        for a in range(len(ten)):
            for b in range(a): 
                if len(N[ten[a]]&N[ten[b]])>=need: par[f(ten[a])]=f(ten[b])
        from collections import Counter
        main=Counter(f(i) for i in T).most_common(1)[0][0]; print(f'  joined to the tendon through {nm}: {sum(f(i)==main for i in H)} of {len(H)} sheet cubes; separate pieces {len(set(f(i) for i in H)|{main})}')
    lev=[(a,int(((up[H]>=a)&(up[H]<a+4)).sum())) for a in range(0,44,4)]; print('  sheet cubes by height:',lev)

# The force a muscle's fibres make, against its line's: python budget.py RELAXED ACTIVE PEAK_FORCE OPTIMAL_LENGTH ACTIVATION
from state import *
import sys,json
def fl(l):   # De Groote et al. 2016, active force-length (three Gaussians), as biomech::muscle::curves
    b=[(0.815,1.055,0.162,0.063),(0.433,0.717,-0.030,0.200),(0.100,1.000,0.354,0.000)]
    return sum(b1*np.exp(-0.5*(l-b2)**2/(b3+b4*l)**2) for b1,b2,b3,b4 in b)
F0,l0,act=map(float,sys.argv[3:6])
for f in sys.argv[1:3]:
    D,c=load(f); cells=D['cells']; k=[i for i,x in enumerate(cells) if x['region']=='Muscle' and x.get('peak_stress')]
    X=np.array(D['now']); 
    w=np.array([c[i][8] for i in k]); lam=np.array([c[i][2] for i in k]); pk=np.array([cells[i]['peak_stress'] for i in k]); g=np.array([cells[i]['gain'] for i in k]); b=np.array([cells[i]['built_norm'] for i in k])
    L=g*l0; n=b+g*(lam-1); cap=pk*w/L
    print(f.split('/')[-2:],'muscle',round(w.sum()*1e6,1),'cm3')
    print(f'  strength built into the fibres, sum of peak stress x volume / path: {cap.sum():.0f} N of {F0:.0f} ({cap.sum()/F0:.2f}); path mm 10/50/90 % {np.percentile(L*1e3,[10,50,90]).round(0)}')
    if len(sys.argv)>6:
        m=(L<float(sys.argv[6])); print('  share of strength on paths shorter than',sys.argv[6],round(cap[m].sum()/cap.sum(),2),' of volume',round(w[m].sum()/w.sum(),2))
    a=act if f==sys.argv[2] else 0.01
    F=(a*cap*fl(n)); O=X[D['origin']].mean(0); I=X[D['insertion']].mean(0); d=(I-O)/np.linalg.norm(I-O)
    A=np.array([c[i][7] for i in k]); Fm=np.array([c[i][6] for i in k]); dirn=np.einsum('nij,nj->ni',Fm,A); dirn/=np.linalg.norm(dirn,axis=1)[:,None]; cs=np.abs(dirn@d)
    print(f'  made by the fibres (active): {F.sum():.0f} N, {F.sum()/(a*F0):.2f} of a x F0; length factor {F.sum()/(a*cap.sum()):.2f}; along origin-insertion {(F*cs).sum():.0f} N (mean cos {(F*cs).sum()/F.sum():.2f})')

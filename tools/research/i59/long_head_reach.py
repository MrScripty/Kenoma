#!/usr/bin/env python3
"""I59: how far the long head of triceps starts from the shoulder joint's centre, and how much it stretches as the
arm is raised at that joint, in the seven Delft/VU donors and in the model (moving girdle, atlas bones).

    .tools/seg-env/bin/python -I tools/research/i59/long_head_reach.py tools/research/r54a/delft_sites.py \
        <VU.zip unpacked> <l1091_2024.dsp>

The deposit `veeger2024-4tu` (CC0 1.0) is read as r54a's script reads it; its files are untrusted text. The stretch is
constructed: the arm (275 mm, the olecranon 20 mm behind it) is turned in the scapular plane about the joint's centre
and the straight distance from origin to olecranon is taken, by one rule for donors and model. The model's origin and
centre are models/arm/arm.json's.
"""
import importlib.util,sys,numpy as np
from pathlib import Path
s=importlib.util.spec_from_file_location('ds',sys.argv[1]); ds=importlib.util.module_from_spec(s); s.loader.exec_module(ds)
vu=Path(sys.argv[2]); L=ds.vu_landmarks(vu/'VUstudy_landmarks.htm'); E=ds.vu_elements([vu/'VUstudy_propel1.htm',vu/'VUstudy_propel2.htm'])
llm,lm=ds.leiden(sys.argv[3])
D={}
for k,l in L.items():
    t=E.get(k,{}).get('triceps_long')
    if t and 'GH' in l: D[k]=(l,np.mean([a[1] for a in t],0),ds.VU_SEX[k],[a[1] for a in t])
D['Leiden']=(llm,np.mean([a[1] for a in lm['triceps_long']],0),'M',[a[1] for a in lm['triceps_long']])
A={k:np.array(v) for k,v in ds.ATLAS_SCAPULA.items()}; A['GH']=np.array([75.5013737,1314.7194006,164.417474]); A['head_radius']=28.24
A['EL']=A['EM']=np.array([69.34,1045.02,216.78])
D['MODEL']=(A,np.array([51.0225915,1281.6836028,138.692797]),'-',[0])
def stretch(o,L0=275.,back=20.,r=0.):
    # o: origin from GH in the scapula's frame (forward, up, lateral); arm turned in the scapular plane
    out=[]
    for d in (0,30,60,90):
        t=np.radians(d); arm=np.array([0,-np.cos(t),np.sin(t)]); b=np.array([-1.,0,0])
        i=L0*arm+back*b; out.append(np.linalg.norm(o-i))
    return out
print('donor sex |origin-GH| (fwd up lat from GH) head r, humerus | stretch from 0 to 30/60/90 of glenohumeral elevation; last lever at 60')
R=[]
for k,(l,o,sex,els) in D.items():
    x,y,z=ds.scapula_frame(l); g=o-l['GH']; f=np.array([g@x,g@y,g@z]); h=np.linalg.norm(l['GH']-(l['EL']+l['EM'])/2)
    st=stretch(f); 
    print(k,sex,'%.1f'%np.linalg.norm(g),np.round(f,1),l.get('head_radius'),'%.0f'%h,'|',np.round([a-st[0] for a in st[1:]],1),len(els))
    if k!='MODEL': R.append((sex,np.linalg.norm(g),*f,st[2]-st[0]))
R=[(r[0],np.array(r[1:],float)) for r in R]
m=np.mean([v for s,v in R if s=='M'],0);w=np.mean([v for s,v in R if s=='F'],0)
print('men',np.round(m,1),'women',np.round(w,1),'equal',np.round((m+w)/2,1),'SD',np.round(np.std([v for s,v in R],0,ddof=1),1))

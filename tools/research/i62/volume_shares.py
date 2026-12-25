#!/usr/bin/env python3
"""The volume's arm muscles against holzbaur2007vol's measured volumes (issue I62).

    .tools/seg-env/bin/python3 -I tools/research/i62/volume_shares.py models/arm/volume/arm-voxels.json [other arm-voxels.json ...]

Each volume is first scaled to the measured arm: by the sum of the 23 muscles both have, over the sum of the measured
means. Then each muscle is printed in cm3 at that size with its distance from the measured mean in SD."""
import json,sys,csv,numpy as np
M={'ECRL':['extensor_carpi_radialis_longus'],'ECRB':['extensor_carpi_radialis_brevis'],'ANC':['anconeus'],'SUP':['supinator'],'PQ':['pronator_quadratus'],'ECU':['extensor_carpi_ulnaris_humeral','extensor_carpi_ulnaris_ulnar'],'FCR':['flexor_carpi_radialis'],'FCU':['flexor_carpi_ulnaris_humeral','flexor_carpi_ulnaris_ulnar'],'PL':['palmaris_longus'],'EDC':['extensor_digitorum'],'EDM':['extensor_digiti_minimi'],'EIP':['extensor_indicis'],'EPL':['extensor_pollicis_longus'],'EPB':['extensor_pollicis_brevis'],'FDS':['flexor_digitorum_superficialis_humeroulnar','flexor_digitorum_superficialis_radial'],'FDP':['flexor_digitorum_profundus'],'FPL':['flexor_pollicis_longus'],'APL':['abductor_pollicis_longus'],'BIC':['biceps_long','biceps_short'],'BRA':['brachialis'],'BRD':['brachioradialis'],'PT':['pronator_teres','pronator_teres_ulnar'],'TRI':['triceps_long','triceps_lateral','triceps_medial','triceps_tendon']}
R={r['abbreviation']:(float(r['volume_mean_orig']),float(r['volume_sd_orig'])) for r in csv.DictReader(open('reference/measurements/b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv')) if r['abbreviation'] in M}
V=[]
for p in sys.argv[1:]:
    d=json.load(open(p)); L=[l['name'] for l in d['labels']]; r=np.array(d['runs']).reshape(-1,2); c=np.bincount(r[:,0],weights=r[:,1],minlength=len(L))/1000
    v={k:sum(c[L.index(n)] for n in ns if n in L) for k,ns in M.items()}; s=sum(v.values())/sum(R[k][0] for k in M); V.append((v,s))
print('scale to the measured arm',[round(s,3) for _,s in V]); 
z=[[] for _ in V]
for k in M:
    row=[]
    for i,(v,s) in enumerate(V): e=v[k]/s; q=(e-R[k][0])/R[k][1]; z[i].append(q); row.append(f'{e:6.1f} ({q:+.2f})')
    print(f'{k:5}{R[k][0]:6.1f} ',' | '.join(row))
print('rms SD',[round(float(np.sqrt(np.mean(np.square(q)))),3) for q in z],'mean abs % error',[round(float(np.mean([abs(v[k]/s/R[k][0]-1) for k in M]))*100,1) for v,s in V])

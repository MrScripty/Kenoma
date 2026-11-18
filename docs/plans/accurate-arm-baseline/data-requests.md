# Data requests and access needed

Compiled 2026-11-17 from the "Access needed" tables, the data-request notes and the "what to measure next" text of these reports in `reports/`: R13a, R13b, R13c, R14a–R14n (including R14g2), `fukuda2024-data-request.md` and `data-import-2026-11-17.md`. Nobody has been contacted and nothing has been downloaded for this list.

Updated 2026-11-18 with the "Access needed" tables of R18a–R18h (`reports/r18a-nerves.md` to `reports/r18h-elbow-followups.md`). Rows that an R18 report shares with an earlier one were merged into one row naming both reports. The DOIs added from R18 are as printed in the reports or in the registry entries written for them (`reference/sources/nerves.toml` and the other R18 files), several completed from Crossref on 2026-11-18; they were not all re-checked against Crossref as the 2026-11-17 list was. Nobody has been contacted.

**Counts (updated 2026-11-18).** Section 1 has 152 rows of papers (16 high, 65 medium, 71 low), section 2 58 open items, section 3 8 datasets, section 4 23 requests and section 5 15 studies. A row may name several papers.

**How to read it.**
- Report codes: `13a` = `reports/r13a-*.md`, `14g2` = `reports/r14g2-*.md`, `fukuda` = `reports/fukuda2024-data-request.md`, `import` = `reports/data-import-2026-11-17.md`.
- **Priority** means how many model values or validation targets depend on the item:
  - **high**: it replaces analogues or guesses in several model values, or it is the only validation target for a mechanism;
  - **medium**: it settles one value or one validation table;
  - **low**: it adds a spread, a citation or a cross-check.
- **DOIs.** Each DOI was taken from `reference/sources/*.toml` or from the report that needs it. All of them were checked against Crossref (or the DOI handle server, for DataCite and JaLC DOIs) on 2026-11-17. Five DOIs printed in the reports point to a different paper or do not exist. The corrected DOIs came from that Crossref lookup and are marked *corrected*; two more resolve to an erratum or a meeting-abstract record. See section 6. Where no DOI is known, the table says so.
- **Disk.** On 2026-11-17 the repo disk (`/media/jeremy/OrangeCream`) had **41 GB free**, not the 55 GB assumed earlier. The system disk had 6.2 GB free. Download only to the repo disk, under the git-ignored `local/`.

Contents:
1. [Papers to obtain through a library or the publisher](#1-papers-to-obtain-through-a-library-or-the-publisher)
2. [Open items our tools were blocked from](#2-open-items-our-tools-were-blocked-from)
3. [Datasets to download](#3-datasets-to-download)
4. [Requests to researchers, companies and rights holders](#4-requests-to-researchers-companies-and-rights-holders)
5. [Studies that would need new measurement](#5-studies-that-would-need-new-measurement)
6. [Corrections found while compiling](#6-corrections-found-while-compiling)

---

## 1. Papers to obtain through a library or the publisher

These are closed (paywalled). The route is a library or interlibrary loan unless the row says otherwise. "Authors" means the corresponding author of that paper, named by group only.

### 1.1 High priority

| Citation | DOI | What it would give us | Reports | Route |
|---|---|---|---|---|
| Langenderfer J et al. (2004). Clin Biomech 19(7):664–670 | [10.1016/j.clinbiomech.2004.04.009](https://doi.org/10.1016/j.clinbiomech.2004.04.009) | Per-head triceps and brachialis fibre, sarcomere and muscle lengths (settles the 14.5 cm and the medial head's 114 mm target), plus the shoulder architecture behind Holzbaur's deltoid, cuff, pectoralis and latissimus values | 13a, 14a, 14k | library; or the corresponding author (Hughes group, University of Michigan) |
| Lieber RL, Jacobson MD, Fazeli BM, Abrams RA, Botte MJ (1992). J Hand Surg Am 17:787–798 | [10.1016/0363-5023(92)90444-T](https://doi.org/10.1016/0363-5023(92)90444-T) | Architecture of 21 forearm muscles, 154 specimens: the main forearm composite | 14k | library |
| Regan WD et al. (1991). Clin Orthop 271:170–179 | [10.1097/00003086-199110000-00023](https://doi.org/10.1097/00003086-199110000-00023) | Per-ligament stiffness, failure load, dimensions and taut arcs. Also which lateral ligaments were tested, and the unit of "1528 N" (issue I4). Both reference models cite it | 14l | library (no open copy exists) |
| Flynn C, Taberner A, Nielsen P (2011). Biomech Model Mechanobiol 10(1):27–38 | [10.1007/s10237-010-0216-8](https://doi.org/10.1007/s10237-010-0216-8) | Ogden μ and α, QLV constants and initial stresses for the anterior forearm and posterior upper arm: the in vivo arm skin law | 14h | library; Auckland ResearchSpace copy needs a login; or the authors (Auckland Bioengineering Institute) |
| Flynn C, Taberner AJ, Nielsen PMF (2011). Ann Biomed Eng 39(7):1935–1946 | [10.1007/s10439-011-0292-7](https://doi.org/10.1007/s10439-011-0292-7) | Ogden and Tong–Fung constants and pre-stress per volunteer | 14h | as above |
| Ocran E, Oliver M, Agur A, Elmaraghy A, Gordon K (2025). J Mech Behav Biomed Mater | [10.1016/j.jmbbm.2024.106876](https://doi.org/10.1016/j.jmbbm.2024.106876) | Lacertus (bicipital aponeurosis) moduli along and across, 8 donors, 3 regions. Replaces every analogue in the lacertus row of R14g table 3.2 | 14g, 14g2 | library; or the corresponding author (Gordon group, University of Guelph) |
| Yoshitake Y, Uchida D, Hirata K, Mayfield DL, Kanehisa H (2018). J Biomech 73:250–254 | [10.1016/j.jbiomech.2018.04.036](https://doi.org/10.1016/j.jbiomech.2018.04.036) | Biceps and brachialis shear moduli by region, forearm position and elbow angle: the only arm validation target for the intermuscular interface law | 14i | first try the CORE copy in a browser (section 2); else library, or the Kanehisa lab (NIFS Kanoya) |
| Hodges PW, Pengel LHM, Herbert RD, Gandevia SC (2003). Muscle Nerve 27(6):682–692 | [10.1002/mus.10375](https://doi.org/10.1002/mus.10375) | Brachialis and biceps thickness, pennation and fascicle length at 0–100 % MVC in the same subjects: closes the planar gap of R14b section 6.1 | 14b | library (Wiley); or the Herbert group (NeuRA) |
| Wakeling JM, Nigg BM (2001). J Appl Physiol 90(2):412–420 | [10.1152/jappl.2001.90.2.412](https://doi.org/10.1152/jappl.2001.90.2.412) | Whole-compartment damping against activation: the validation data for the proposed tissue damping law. Only the abstract has been read | 13b, 14c | APS often opens back issues, so try a browser first; else library |
| Fridén J, Lieber RL (2001). J Hand Surg Am 26(1):147–155 | [10.1053/jhsu.2001.20161](https://doi.org/10.1053/jhsu.2001.20161) | Medial head fibre length: whether 64.5 mm is normalised, SD or SEM; sarcomere lengths; PCSA. Feeds the 75 mm composite | 14a | library; Lieber lab author copies (muscle.ucsd.edu refused our tools) |
| Wright TW et al. (1996). J Bone Joint Surg Am 78:1897–1903; Wright TW et al. (2001). J Hand Surg Am 26:655–662; Wright TW et al. (2005). J Hand Surg Am 30:990–996 | [10.2106/00004623-199612000-00013](https://doi.org/10.2106/00004623-199612000-00013); [10.1053/jhsu.2001.26140](https://doi.org/10.1053/jhsu.2001.26140); [10.1016/j.jhsa.2005.06.008](https://doi.org/10.1016/j.jhsa.2005.06.008) | Median, ulnar and radial nerve excursion and strain per joint and angle, with direction and how strain was referenced: the validation targets for the sliding nerve lines | 18a | library |
| Ma Z, Hu S, Tan JS, Myer C, Njus NM, Xia Z (2013). J Biomed Mater Res A 101(9):2718–2725 | [10.1002/jbm.a.34573](https://doi.org/10.1002/jbm.a.34573) | The only human ulnar and median nerve curves in vitro, in vivo ulnar data, FE viscoelastic parameters and in situ strain (merged: R14f listed it at low priority) | 14f, 18a | library; or the authors |
| Jacobson MD, Raab R, Fazeli BM, Abrams RA, Botte MJ, Lieber RL (1992). J Hand Surg Am 17:804–809 | [10.1016/0363-5023(92)90446-V](https://doi.org/10.1016/0363-5023(92)90446-V) | APL and EPB architecture (14k); the thenar, hypothenar and adductor rows (mass, fibre and sarcomere length, pennation, PCSA) with n and specimen data, and the normalisation behind its PCSA, to replace the secondary values from Wang 2014 and the one 87-year-old donor (18e). Merged: R14k listed it at low priority | 14k, 18e | library or interlibrary loan; or the Lieber lab |
| Uchiyama S et al. (1995). J Orthop Res 13(1):83–89; Uchiyama S et al. (1997a, b). J Bone Joint Surg Am 79:213–218, 219–224; Schweizer A et al. (2003). J Biomech 36:63–71 | [10.1002/jor.1100130113](https://doi.org/10.1002/jor.1100130113); [10.2106/00004623-199702000-00009](https://doi.org/10.2106/00004623-199702000-00009); [10.1016/S0021-9290(02)00242-7](https://doi.org/10.1016/S0021-9290(02)00242-7) *(corrected)* | Human tendon–pulley friction coefficient: the exact corrected capstan formula, human FDP and PL μ, donor data and the hyaluronidase effect. Merged: R14e listed Uchiyama 1995 and Schweizer 2003 at low priority | 14e, 18e, 18g | library (Wiley, JBJS) |
| Loren GJ et al. (1996). Human wrist motors. J Biomech 29:331–342 | [10.1016/0021-9290(95)00055-0](https://doi.org/10.1016/0021-9290(95)00055-0) | Measured wrist extensor moment arm against wrist angle, for target T-W1 (the wrist-strength failure) | 18d | library |
| Hayes KC, Hatze H (1977). Eur J Appl Physiol 37:265 | [10.1007/bf00430956](https://doi.org/10.1007/bf00430956) | A full-range passive elastic torque–angle curve of the elbow (3 men): the deciding check for the passive moment near full flexion | 18h | library |

### 1.2 Medium priority

| Citation | DOI | What it would give us | Reports | Route |
|---|---|---|---|---|
| Akima H et al. (2020). J Electromyogr Kinesiol 54:102452 | [10.1016/j.jelekin.2020.102452](https://doi.org/10.1016/j.jelekin.2020.102452) | Medial head resting fascicle length and pennation at 60, 90 and 120° | 13a, 14a | library |
| Kawakami Y et al. (1993). J Appl Physiol 74(6):2740–2744 | [10.1152/jappl.1993.74.6.2740](https://doi.org/10.1152/jappl.1993.74.6.2740) | Medial head pennation and thickness per subject | 13a, 14a | APS may be free after embargo; else library |
| Rudroff T, Staudenmann D, Enoka RM (2008). J Appl Physiol | [10.1152/japplphysiol.01058.2007](https://doi.org/10.1152/japplphysiol.01058.2007) | Brachialis thickness and pennation by elbow angle and time | 13a, 14b | APS in a browser; else library |
| Akagi R et al. (2015). J Strength Cond Res 29(6):1741–1747 | [10.1519/JSC.0000000000000793](https://doi.org/10.1519/JSC.0000000000000793) | Elbow flexor cross-section at 8 sites, rest and 10–80 % MVC: the saturation curve of shape change | 14b | library (LWW); or the Akagi group (Shibaura) |
| Bogduk N, Johnson G, Spalding D (1998). Clin Biomech 13:377–385 | [10.1016/S0268-0033(98)00102-8](https://doi.org/10.1016/S0268-0033(98)00102-8) *(registry DOI; R14k's is wrong, section 6)* | Latissimus fascicle-by-fascicle attachments and lengths: the origin line for B5 | 14k | library |
| Fung L et al. (2009). Clin Anat 22:500–508 | [10.1002/ca.20784](https://doi.org/10.1002/ca.20784) | Pectoralis segment architecture for B4 | 14k | library; or the Agur lab (Toronto) |
| Lieber RL, Fazeli BM, Botte MJ (1990). J Hand Surg Am 15:244–250 | [10.1016/0363-5023(90)90103-X](https://doi.org/10.1016/0363-5023(90)90103-X) | ECRB, ECU, FCR, FCU architecture (n 5 each) behind Holzbaur's values | 14k | library |
| Dragisic MV et al. (2025). J Hand Surg Am; Kacena-Merrell C et al. (2026). J Hand Surg Am | [10.1016/j.jhsa.2024.04.008](https://doi.org/10.1016/j.jhsa.2024.04.008); [10.1016/j.jhsa.2025.05.016](https://doi.org/10.1016/j.jhsa.2025.05.016) | Medial and lateral epicondyle tendon footprints for B1 and B2 | 14k | library |
| Smith MV et al. (2019). Am J Sports Med 47:151 | [10.1177/0363546518812416](https://doi.org/10.1177/0363546518812416) | Posterior bundle failure stress and strain: the only source for I18's missing value | 14l | library |
| Matsuura Y et al. (2021). J Shoulder Elbow Surg | [10.1016/j.jse.2020.05.033](https://doi.org/10.1016/j.jse.2020.05.033) | Anterior bundle band lengths and tensions every 15°, written as FE input | 14l | library |
| Elbow sectioning and laxity series: Morrey & An 1983; Morrey & An 1985; Callaway 1997; Floris 1998; Olsen 1996; Seki 2002; Dunning 2001; Søjbjerg 1987 | [10.1177/036354658301100506](https://doi.org/10.1177/036354658301100506); [10.1097/00003086-198512000-00015](https://doi.org/10.1097/00003086-198512000-00015); [10.2106/00004623-199708000-00015](https://doi.org/10.2106/00004623-199708000-00015); [10.1016/s1058-2746(98)90021-0](https://doi.org/10.1016/s1058-2746(98)90021-0); [10.1016/s1058-2746(96)80004-8](https://doi.org/10.1016/s1058-2746(96)80004-8); [10.1067/mse.2002.119389](https://doi.org/10.1067/mse.2002.119389); [10.2106/00004623-200112000-00009](https://doi.org/10.2106/00004623-200112000-00009); [10.1097/00003086-198705000-00026](https://doi.org/10.1097/00003086-198705000-00026) | Full tables for the sectioning and laxity validation targets (R14l sections 1.3 and 3.5), and an independent laxity series for I17 | 14l | library |
| Eckstein F et al. (1993). Anat Embryol 188:449–455 | [10.1007/bf00190139](https://doi.org/10.1007/bf00190139) | 50-point humeroulnar joint-space maps at 10–640 N: the incongruity map to build into the notch | 14m | library (Springer) |
| Eckstein F et al. (1995). Anat Rec 243:318–326 | [10.1002/ar.1092430306](https://doi.org/10.1002/ar.1092430306) | Joint space and contact area against load and flexion | 14m | library (Wiley) |
| de Groot JH, Brand R (2001). Clin Biomech 16:735–743 | [10.1016/S0268-0033(01)00065-1](https://doi.org/10.1016/S0268-0033(01)00065-1) | The Dutch shoulder rhythm coefficients, plane- and load-dependent | 14m | library; or the authors (LUMC) |
| Klatt D et al. (2010). Phys Med Biol 55:6445 | [10.1088/0031-9155/55/21/007](https://doi.org/10.1088/0031-9155/55/21/007) | Per-frequency G′ and G″ for seven subjects, with sex and age; the 2010 springpot convention | 14c | library (IOP); or the Sack group (Charité) |
| Palevski A et al. (2006). J Biomech Eng 128:782 | [10.1115/1.2264395](https://doi.org/10.1115/1.2264395) | G₁, G₂, τ₁, τ₂ of the biexponential: a direct check of the Prony series | 14c | library (ASME) |
| Deffieux T et al. (2009). IEEE Trans Med Imaging 28:313 | [10.1109/TMI.2008.925077](https://doi.org/10.1109/TMI.2008.925077) | Biceps dispersion 75–600 Hz in vivo: the only multi-frequency biceps data found | 14c | library (IEEE) |
| Boyer G et al. (2009). Skin Res Technol 15(1):55–67 | [10.1111/j.1600-0846.2008.00324.x](https://doi.org/10.1111/j.1600-0846.2008.00324.x) | In vivo forearm skin stiffness and damping 10–60 Hz (Kelvin–Voigt), by age | 14c, 14h | library (Wiley) |
| Khatyr F et al. (2004). Skin Res Technol 10(2):96–103 | [10.1111/j.1600-0846.2004.00057.x](https://doi.org/10.1111/j.1600-0846.2004.00057.x) | Spread of E₁, E₂, G₁₂; four viscoelastic constants by age | 14h | library (Wiley); or the authors (FEMTO-ST, Besançon) |
| Kvistedal YA, Nielsen PMF (2009). Biomech Model Mechanobiol 8(1):1–8 | [10.1007/s10237-007-0112-z](https://doi.org/10.1007/s10237-007-0112-z) | Ten in vivo forearm anisotropic membrane parameter sets | 14h | library (Springer) |
| Bonifasi-Lista C et al. (2005). J Orthop Res 23:67 | [10.1016/j.orthres.2004.06.002](https://doi.org/10.1016/j.orthres.2004.06.002) | Human ligament phase angle and dynamic stiffness by frequency, in longitudinal, transverse and shear modes | 14d | Weiss lab (Utah) author copy; else library |
| Kurdziel MD et al. (2015). J Orthop Res 33:1158 | [10.1002/jor.22895](https://doi.org/10.1002/jor.22895) | The only arm-region QLV constants (long head of biceps tendon) | 14d | library |
| Holzapfel GA, Gasser TC (2001). Comput Methods Appl Mech Eng 190:4379 | [10.1016/S0045-7825(00)00323-6](https://doi.org/10.1016/S0045-7825(00)00323-6) *(corrected)* | Separate fibre and matrix viscoelastic branches at finite strain: the reference formulation | 14d | library |
| O'Driscoll SW, Morrey BF, An KN (1990). Arthroscopy 6(2):100–103 | [10.1016/0749-8063(90)90007-z](https://doi.org/10.1016/0749-8063(90)90007-z) | Elbow pressure–volume and pressure–angle curves (capsule compliance; rest at 80°) | 14e | library (Elsevier) |
| Gallay SH, Richards RR, O'Driscoll SW (1993). Arthroscopy 9(1):9–13 | [10.1016/s0749-8063(05)80336-6](https://doi.org/10.1016/s0749-8063(05)80336-6) | Normal capsular compliance (slope of P–V) | 14e | library (Elsevier) |
| Iatridis JC et al. (2003). Connect Tissue Res 44:208–217 | [10.1080/03008200390244069](https://doi.org/10.1080/03008200390244069) | Full stress–strain and relaxation data of loose (subcutaneous) tissue: behind the filler G ≈ 1 kPa and the interface k_t | 13c, 14i | library |
| Tubbs RS et al. (2009). J Neurosurg | article DOI not confirmed: the registry's [10.3171/2009.3.JNS09140](https://doi.org/10.3171/2009.3.JNS09140) is an erratum notice (J Neurosurg 111:638); the library should find the article from the citation | Lateral septum width, outline and thickness; fibres arising from it | 14g | library |
| Stecco C et al. (2007). Morphologie (tendinous expansions) | [10.1016/j.morpho.2007.05.001](https://doi.org/10.1016/j.morpho.2007.05.001) | The only measured traction resistance of the fascial expansions: a basis for fascia prestress | 14g | library; or the Stecco group (Padua) |
| Congdon ED, Fish HS (1953). Anat Rec | [10.1002/ar.1091160402](https://doi.org/10.1002/ar.1091160402) | Collagen bundle patterns of the antebrachial fascia and lacertus: possibly the only mapped fibre directions of the forearm fascia | 14g2 | library (Wiley backfile) |
| Pavan PG et al. (2015). Med Biol Eng Comput | [10.1007/s11517-015-1308-5](https://doi.org/10.1007/s11517-015-1308-5) | Crural fascia constants along and across, fitted to a model: the nearest limb deep fascia | 14g, 14g2 | library |
| Pettenuzzo S et al. (2025). Connect Tissue Res; Fontanella CG et al. (2022). J Biomech 131:110931 | [10.1080/03008207.2025.2502591](https://doi.org/10.1080/03008207.2025.2502591); [10.1016/j.jbiomech.2021.110931](https://doi.org/10.1016/j.jbiomech.2021.110931) | Fat-pad constitutive constants | 14f | Padua repository (research.unipd.it); or the authors |
| Khassetarash A et al. (2015). J Biomech 48(2):204–209 | [10.1016/j.jbiomech.2014.11.051](https://doi.org/10.1016/j.jbiomech.2014.11.051) | Damping ratio of each vibration mode (validation of the damping law) | 13b | library |
| Kerns J et al. (2019). Anat Rec 302(11):2030–2039; Perruisseau-Carrier AC et al. (2024). Hand Surg Rehabil 43(4):101747 | [10.1002/ar.24250](https://doi.org/10.1002/ar.24250); [10.1016/j.hansur.2024.101747](https://doi.org/10.1016/j.hansur.2024.101747) | Human nerve modulus, toe and failure with n and SD; cyclic hysteresis of the brachial plexus (Stouthandel 2020, the third paper R18a names here, is in 1.3) | 18a | library |
| Wall EJ et al. (1992). J Bone Joint Surg Br 74(1):126–129; Lundborg G, Rydevik B (1973). J Bone Joint Surg Br 55(2):390–401 | [10.1302/0301-620X.74B1.1732240](https://doi.org/10.1302/0301-620X.74B1.1732240); [10.1302/0301-620X.55B2.390](https://doi.org/10.1302/0301-620X.55B2.390) | Primary conduction and blood-flow strain thresholds of nerve | 18a | library |
| Gelberman RH et al. (1998). J Bone Joint Surg Am 80(4):492–501 | [10.2106/00004623-199804000-00005](https://doi.org/10.2106/00004623-199804000-00005) | Cubital tunnel pressure (mmHg) and area (mm²) of the tunnel and the ulnar nerve by elbow angle | 18a | library |
| Mahan MA et al. (2015). Neurosurgery 76(6):747–755; Toby EB, Hanesworth D (1998). J Hand Surg Am 23(6):992–997 | [10.1227/NEU.0000000000000705](https://doi.org/10.1227/NEU.0000000000000705); [10.1016/S0363-5023(98)80005-1](https://doi.org/10.1016/S0363-5023(98)80005-1) | Ulnar nerve strain by segment and elbow angle | 18a | library |
| Bjarnegård N, Länne T (2010). J Appl Physiol 108:34 | [10.1152/japplphysiol.00479.2009](https://doi.org/10.1152/japplphysiol.00479.2009) | Brachial artery diameter, IMT and distensibility by site (distal and mid), age and sex. Merged: R14f listed it at low priority | 14f, 18b | library (APS blocks tools) |
| Laurent S et al. (1994); Weber R et al. (1996); Bortolotto LA et al. (1999) | [10.1161/01.atv.14.7.1223](https://doi.org/10.1161/01.atv.14.7.1223); [10.1161/01.hyp.27.3.816](https://doi.org/10.1161/01.hyp.27.3.816); Bortolotto 1999: DOI not given in the report | Radial artery pressure–diameter curves | 18b | library |
| Eiken O, Kölegård R (2004); Kölegård R, Eiken O (2011). Eur J Appl Physiol | [10.1111/j.1365-201x.2004.01291.x](https://doi.org/10.1111/j.1365-201x.2004.01291.x); [10.1007/s00421-011-1939-7](https://doi.org/10.1007/s00421-011-1939-7) | Arm artery and vein pressure–diameter curves up to 180 mmHg | 18b | library; or the authors (Stockholm) |
| Holzapfel GA, Sommer G, Gasser TC, Regitnig P (2005). Am J Physiol Heart Circ Physiol | [10.1152/ajpheart.00934.2004](https://doi.org/10.1152/ajpheart.00934.2004) | Layer-specific HGO parameters and ultimate stretches of human arteries | 18b | library |
| Fremerey R et al. (2000). Knee Surg Sports Traumatol Arthrosc 8:309; Soslowsky LJ et al. (1994). Clin Orthop | [10.1007/s001670000135](https://doi.org/10.1007/s001670000135); [10.1097/00003086-199407000-00003](https://doi.org/10.1097/00003086-199407000-00003) | Coracoacromial ligament stiffness, failure load, modulus and CSA (none read yet): the subacromial arch | 18c | library |
| Fukuda K et al. (1986). J Bone Joint Surg Am 68:434 (PMID 3949839) | DOI not given in the report | AC and CC restraint shares by size of displacement | 18c | library (JBJS) |
| Koh SW et al. (2004). Stapp Car Crash J 48 (SAE 2004-22-0006) | DOI not given (SAE paper number) | Full AC, CC and SC stress–strain curves, CSA and toe region | 18c | library or SAE |
| Lippitt SB et al. (1993). J Shoulder Elbow Surg 2:27; Halder AM et al. (2001). J Bone Joint Surg Am 83:1062 | [10.1016/S1058-2746(09)80134-1](https://doi.org/10.1016/S1058-2746(09)80134-1); [10.2106/00004623-200107000-00013](https://doi.org/10.2106/00004623-200107000-00013) | Glenohumeral stability ratio in each direction (full texts) | 18c | library |
| Debski RE et al. (1999). J Orthop Res 17:769; Urayama M et al. (2001) | [10.1002/jor.1100170523](https://doi.org/10.1002/jor.1100170523); Urayama 2001: DOI not given in the report | In situ force and strain of each GH ligament at each angle | 18c | library |
| Graichen H et al. (1999). Surg Radiol Anat 21:59; Graichen H et al. (2000); Sahara W et al. (2007). Clin Biomech 22:304 | [10.1007/BF01635055](https://doi.org/10.1007/BF01635055); [10.1053/joca.1999.0278](https://doi.org/10.1053/joca.1999.0278); [10.1016/j.clinbiomech.2006.04.012](https://doi.org/10.1016/j.clinbiomech.2006.04.012) | Per-angle acromiohumeral distance and translation tables (full texts) | 18c | library |
| Kline SC, Moore JR (1992). J Bone Joint Surg Am 74:1478–1485; Kiritsis PG, Kline SC (1995). J Hand Surg Am 20:173; Brody MJ, Merrell GA (2015). J Hand Surg Am 40:2388 | Kline 1992: DOI not given in the reports; [10.1016/S0363-5023(05)80003-6](https://doi.org/10.1016/S0363-5023(05)80003-6); [10.1016/j.jhsa.2015.07.033](https://doi.org/10.1016/j.jhsa.2015.07.033) | Flexor moment arms before and after release of the transverse carpal ligament; release curves against wrist angle (validation) | 18d, 18g | library |
| Ramsay JW et al. (2009). J Biomech 42:463 | [10.1016/j.jbiomech.2008.11.035](https://doi.org/10.1016/j.jbiomech.2008.11.035) | Compiled wrist moment-arm curves, for the wrist-strength comparison | 18d | library |
| af Ekenstam F, Hagert CG (1985). Scand J Plast Reconstr Surg 19:17–25; Ward LD et al. (2000). J Hand Surg Am 25:341–351 | af Ekenstam: DOI not given; [10.1053/jhsu.2000.jhsu25a0341](https://doi.org/10.1053/jhsu.2000.jhsu25a0341) | Sigmoid notch geometry; DRUJ sectioning force–translation | 18d | library |
| Stuart PR et al. (2000); Kihara H et al. (1995); Gofton WT et al. (2004); Haugstvedt JR et al. (2006); Arimitsu S et al. (2011); Xu J, Tang JB (2009) | [10.1053/jhsu.2000.9418](https://doi.org/10.1053/jhsu.2000.9418); [10.1016/s0363-5023(05)80139-x](https://doi.org/10.1016/s0363-5023(05)80139-x); [10.1016/j.jhsa.2004.01.020](https://doi.org/10.1016/j.jhsa.2004.01.020); [10.1016/j.jhsa.2008.08.006](https://doi.org/10.1016/j.jhsa.2008.08.006); Haugstvedt and Arimitsu: in R18d's notes | DRUJ force–translation (N/mm) and limb lengths at seven angles | 18d | library |
| Yamazaki T et al. (2024). J Biomech (`yamazaki2024`) | [10.1016/j.jbiomech.2024.112204](https://doi.org/10.1016/j.jbiomech.2024.112204) | Force–strain curves of the interosseous membrane's central and accessory bands | 18d | library |
| Malone PS et al. (2015 a, b); Lanting BA et al. (2013). Bone Joint J | [10.1177/1753193414532807](https://doi.org/10.1177/1753193414532807); [10.1302/0301-620x.95b10.31844](https://doi.org/10.1302/0301-620x.95b10.31844) | DRUJ and PRUJ contact and IOM tension in N through rotation | 18d | library |
| An KN et al. (1979, 1983). J Biomech | [10.1016/0021-9290(79)90163-5](https://doi.org/10.1016/0021-9290(79)90163-5); [10.1016/0021-9290(83)90074-X](https://doi.org/10.1016/0021-9290(83)90074-X) | Attachment coordinates of all finger muscles; measured index moment-arm curves against angle | 18e | library |
| Hume MC et al. (1990). J Hand Surg Am | [10.1016/0363-5023(90)90102-W](https://doi.org/10.1016/0363-5023(90)90102-W) | Active range of each finger and thumb joint (joint limits for the hand stages) | 18e | library |
| Reilly DT, Burstein AH (1975). J Biomech 8(6):393–405 | [10.1016/0021-9290(75)90075-5](https://doi.org/10.1016/0021-9290(75)90075-5) | All five transversely isotropic constants of cortical bone, the Poisson's ratios and their specimen data | 18f | library (Elsevier) |
| Morgan EF, Bayraktar HH, Keaveny TM (2003). J Biomech 36(7):897–904 | [10.1016/s0021-9290(03)00071-x](https://doi.org/10.1016/s0021-9290(03)00071-x) | Site-specific coefficients `a` of E = a ρᵇ for trabecular bone | 18f | library (Elsevier) |
| Haapasalo H et al. (2000). Bone; Kontulainen S et al. (2002). J Bone Miner Res | [10.1016/s8756-3282(00)00331-8](https://doi.org/10.1016/s8756-3282(00)00331-8); [10.1359/jbmr.2002.17.12.2281](https://doi.org/10.1359/jbmr.2002.17.12.2281) | Measured humeral and radial shaft areas, wall thickness and I_min/I_max, to check the atlas sections (the forearm stiffness factor of R18f section 4.3) | 18f | library |
| Wehrman GJ et al. (2026). Anat Rec | [10.1002/ar.70293](https://doi.org/10.1002/ar.70293) | Radius and ulna cortical geometry at 20/35/50/65 % of length (replaces the 2.5 mm judgement) | 18f | library |
| Cristy M (1981). Phys Med Biol 26:389; ICRP Publication 89 (reference skeleton) | [10.1088/0031-9155/26/3/003](https://doi.org/10.1088/0031-9155/26/3/003); icrp.org | Red marrow in the upper humerus; reference skeletal and marrow masses, to test the derived bone masses | 18f | library; ICRP (free with registration) |
| Kutsumi K et al. (2004). J Hand Surg Am 29:220; Kutsumi K et al. (2005). J Orthop Res 23:243; Tanaka T et al. (2006). J Orthop Res 24:757 | [10.1016/j.jhsa.2003.10.022](https://doi.org/10.1016/j.jhsa.2003.10.022); [10.1016/j.orthres.2004.06.014](https://doi.org/10.1016/j.orthres.2004.06.014); [10.1002/jor.20109](https://doi.org/10.1002/jor.20109) | Wrist extensor gliding resistance by wrist position (the tables) | 18g | library |
| Zhao C et al. (2007). J Orthop Res 25:185; Morizaki Y et al. (2012). J Orthop Res 30:457; Kociolek AM et al. (2015). J Biomech 48:449 | [10.1002/jor.20321](https://doi.org/10.1002/jor.20321); [10.1016/j.jbiomech.2014.12.029](https://doi.org/10.1016/j.jbiomech.2014.12.029); Morizaki 2012: DOI not given in the report | Carpal-tunnel gliding resistance by wrist angle | 18g | library |
| Iwamoto A et al. (2006). J Hand Surg Am 31:896; Taleisnik J et al. (1984). J Hand Surg Am 9:495; Massaki AN et al. (2013). Skeletal Radiol 42:1727; Aguiar RO et al. (2006). Skeletal Radiol 35:828 | [10.1016/j.jhsa.2006.02.026](https://doi.org/10.1016/j.jhsa.2006.02.026); [10.1016/s0363-5023(84)80100-8](https://doi.org/10.1016/s0363-5023(84)80100-8); [10.1007/s00256-013-1739-8](https://doi.org/10.1007/s00256-013-1739-8); [10.1007/s00256-006-0143-z](https://doi.org/10.1007/s00256-006-0143-z) | Compartment and septum geometry; sheath and bursa extents (the main geometry gap for sheaths) | 18g | library |
| Vasileiou PK et al. (2026). Ann Anat | [10.1016/j.aanat.2026.152882](https://doi.org/10.1016/j.aanat.2026.152882) | Capitulotrochlear groove depth and trochlear depths in a flexion-axis frame (for the trochlea's profile beyond its crests) | 18h | library |
| Galik K et al. (2007). J Hand Surg Am 32:1218 | [10.1016/j.jhsa.2007.06.008](https://doi.org/10.1016/j.jhsa.2007.06.008) | The tendon loads behind the 2.1 mm radial-head travel (T5) | 18h | library |
| Minata T et al. (2008). Am J Sports Med 36:978 | [10.1177/0363546507313086](https://doi.org/10.1177/0363546507313086) | The 'validated' 90° valgus protocol and how flexion was held (Solitro's rig) | 18h | library |

### 1.3 Low priority

| Citation | DOI | What it would give us | Reports |
|---|---|---|---|
| Carlan D et al. (2007). J Hand Surg Am 32(8) | [10.1016/j.jhsa.2006.07.001](https://doi.org/10.1016/j.jhsa.2006.07.001) | Radial-nerve course; which triceps head lies on bone | 14a |
| Piquilloud G et al. (2011). Surg Radiol Anat | [10.1007/s00276-010-0739-9](https://doi.org/10.1007/s00276-010-0739-9) | Medial head dimensions and region boundaries | 14a |
| Woodley SJ et al. (2012). J Bone Joint Surg Am 94(1) | [10.2106/jbjs.k.00157](https://doi.org/10.2106/jbjs.k.00157) | Articularis genus fascicle lengths (analogue for articularis cubiti) | 14a |
| Akagi R et al. (2014). J Appl Biomech 30(1):134–139 | [10.1123/jab.2012-0145](https://doi.org/10.1123/jab.2012-0145) | Thickness at 7 sites, rest against 60 % MVC | 14b |
| Chatelin S et al. (2015). Phys Med Biol 60:3639 | [10.1088/0031-9155/60/9/3639](https://doi.org/10.1088/0031-9155/60/9/3639) | Biceps dispersion against an anisotropic viscoelastic model | 14c |
| van Turnhout M et al. (2005). Biorheology 42:193 | no DOI known (PMID 15894819) | Full G′(ω), G″(ω) of transverse muscle | 14c |
| Chakouch MK et al. (2016). J Magn Reson Imaging 43:1423 | [10.1002/jmri.25105](https://doi.org/10.1002/jmri.25105) | Zener and springpot parameters, four thigh muscles | 14c |
| Woo SL-Y et al. (1987). J Biomech Eng 109:68 | [10.1115/1.3138645](https://doi.org/10.1115/1.3138645) | Hysteresis against temperature, 2–37 °C | 14d |
| Lam TC et al. (1990). J Biomech Eng (rabbit MCL, temperature) | no DOI known (not found in PubMed) | A second temperature study | 14d |
| Pekedis M et al. (2025). J Biomech Eng 147:051004 | [10.1115/1.4068015](https://doi.org/10.1115/1.4068015) | Human Achilles phase angle against frequency; hysteresis | 14d |
| Johnson GA et al. (1994). J Orthop Res 12:796 | [10.1002/jor.1100120607](https://doi.org/10.1002/jor.1100120607) | Human patellar-tendon QLV constants | 14d |
| Maganaris CN, Paul JP (2000). J Biomech 33:1723 | [10.1016/S0021-9290(00)00130-5](https://doi.org/10.1016/S0021-9290(00)00130-5) | The in vivo tendon loop and its error handling | 14d |
| Limbert G, Middleton J (2004). Int J Solids Struct 41:4237–4260 | [10.1016/j.ijsolstr.2004.02.057](https://doi.org/10.1016/j.ijsolstr.2004.02.057) (R14d wrote it from memory; Crossref confirms it) | Fibre-direction viscous potential | 14d |
| Matsuki K et al. (2020). J Biomech 113:110120 | [10.1016/j.jbiomech.2020.110120](https://doi.org/10.1016/j.jbiomech.2020.110120) | Proximal radioulnar space every 30° of rotation (validation curve) | 14e |
| Rausch V et al. (2020). J Hand Surg Am 45(8):776.e1–e9 | [10.1016/j.jhsa.2020.01.006](https://doi.org/10.1016/j.jhsa.2020.01.006) | Biceps tendon pressures, contact areas and forces by angle | 14e |
| Bhatia DN et al. (2017). J Hand Surg Am 42(1):e15–e23 | [10.1016/j.jhsa.2016.11.004](https://doi.org/10.1016/j.jhsa.2016.11.004) | Radioulnar space by level and rotation | 14e |
| Skaf AY et al. (1999). Radiology 212(1):111–116 | [10.1148/radiology.212.1.r99jl49111](https://doi.org/10.1148/radiology.212.1.r99jl49111) | Bicipitoradial bursa axes and volumes in supination and pronation | 14e |
| Ribitsch V, Rainer F, Schurz J (1982). Rheol Acta 21:81–89; Rainer F, Ribitsch V (1985). Z Rheumatol 44(3):114–119 | [10.1007/BF01520708](https://doi.org/10.1007/BF01520708); 1985: no DOI known (PubMed 4060903) | Flow curves of healthy synovial fluid | 14e |
| Knox P, Levick JR, McDonald JN (1988). Q J Exp Physiol 73(1):33–45 | [10.1113/expphysiol.1988.sp003121](https://doi.org/10.1113/expphysiol.1988.sp003121) | Rabbit elbow fluid mass and film thickness | 14e |
| Stouthandel MEJ et al. (2020). Anat Sci Int 95:399–407 | [10.1007/s12565-020-00535-1](https://doi.org/10.1007/s12565-020-00535-1) *(corrected)* | Median nerve stress–strain, fresh against Thiel | 14f, 18a |
| Barberio CG et al. (2019). Med Eng Phys | [10.1016/j.medengphy.2018.12.009](https://doi.org/10.1016/j.medengphy.2018.12.009) | Ulnar nerve viscoelastic spectra (try the Birmingham repository first) | 14f |
| Cartwright MS et al. (2008). Muscle Nerve 37:566–571 | [10.1002/mus.21009](https://doi.org/10.1002/mus.21009) | Musculocutaneous nerve area in the upper arm | 14f |
| Stecco C et al. (2008). Histology of the deep fascia | [10.1016/j.jbmt.2008.04.041](https://doi.org/10.1016/j.jbmt.2008.04.041) | Layer angles and thicknesses of the brachial fascia | 14g |
| Lecardonnel M et al. (2022). Int J Osteopath Med 44:16–21 | no DOI known (British Library record only) | In vivo IOM thickness and elasticity, 41 young adults | 14g |
| Comparative mechanical properties of the forearm interosseous ligament bands (2020). J Hand Surg Eur | [10.1177/1753193420939497](https://doi.org/10.1177/1753193420939497) | Band-by-band modulus, strength and strain | 14g |
| Pavan PG et al. (2017). Med Biol Eng Comput | [10.1007/s11517-017-1615-0](https://doi.org/10.1007/s11517-017-1615-0) | Compartment model with radial deformation (for V-tests) | 14g2 |
| Stecco C et al. (2008). Antebrachial fascia and flexor retinaculum. Clin Anat 21 | [10.1002/ca.20595](https://doi.org/10.1002/ca.20595) (Crossref lists this DOI as the BACA Winter Meeting 2007 abstracts, Clin Anat 21:193–206, so it may be an abstract only) | Layer counts by forearm region | 14g2 |
| Stecco C et al. (2014). Crural fascia. Surg Radiol Anat | [10.1007/s00276-013-1152-y](https://doi.org/10.1007/s00276-013-1152-y) | Along and across moduli of the only limb fascia tested both ways | 14g2 |
| Berlemann U et al. (1998). Am J Sports Med | [10.1177/03635465980260031701](https://doi.org/10.1177/03635465980260031701) | Six volunteers' flexor-pronator pressures at rest and in exercise | 14g2 |
| Blangsted AK et al. (2005). Acta Physiol Scand | [10.1111/j.1365-201x.2005.01411.x](https://doi.org/10.1111/j.1365-201x.2005.01411.x) | Resting biceps pressure method | 14g2 |
| Lindorsson 2022; Nilsson 2014; Rennerfelt 2016 (refs 16, 20, 26 of `sjocrona2024`) | no DOI known (take from the `sjocrona2024` reference list) | Sex-specific resting and exercise compartment pressures | 14g2 |
| Pailler-Mattei C, Bec S, Zahouani H (2008). Med Eng Phys 30(5):599–606 | [10.1016/j.medengphy.2007.06.011](https://doi.org/10.1016/j.medengphy.2007.06.011) | Two-layer skin and subcutis moduli on the forearm | 14h |
| Groves RB et al. (2013). J Mech Behav Biomed Mater 18:167–180 | [10.1016/j.jmbbm.2012.10.021](https://doi.org/10.1016/j.jmbbm.2012.10.021) | Anisotropic skin constants; source of the Ogden layer constants used by `diosa2021` | 14h |
| Obropta EW, Newman DJ (2015). IEEE Aerospace Conference | [10.1109/aero.2015.7119176](https://doi.org/10.1109/aero.2015.7119176) *(corrected)* | Elbow skin strain maps at 15° steps (the open MIT thesis in section 2 should have the same data) | 14h |
| Asakawa DS, Blemker SS, Gold GE, Delp SL (2002). J Biomech 35:1029 | [10.1016/S0021-9290(02)00048-9](https://doi.org/10.1016/S0021-9290(02)00048-9) | RF and VI displacements in mm | 14i |
| Chung J, Hulbert GM (1993); Hilber HM, Hughes TJR (1978) | [10.1115/1.2900803](https://doi.org/10.1115/1.2900803); [10.1002/eqe.4290060111](https://doi.org/10.1002/eqe.4290060111) | The original integrator criteria, for the book's citations | 14j |
| Castile RM et al. (2022). J Orthop Res 40:1844 | [10.1002/jor.25200](https://doi.org/10.1002/jor.25200) | Elbow capsule tissue tests from the Lake lab (Washington University) | 14l |
| Camp CL et al. (2019). J Shoulder Elbow Surg | [10.1016/j.jse.2018.09.019](https://doi.org/10.1016/j.jse.2018.09.019) | RCL and annular footprints in full | 14l |
| Goto A et al. (2004). J Shoulder Elbow Surg 13:441–447 | [10.1016/j.jse.2004.01.022](https://doi.org/10.1016/j.jse.2004.01.022) | In vivo elbow contact location maps over flexion | 14m |
| Xu X et al. (2014). J Biomech 47:1206–1210; Grewal TJ, Dickerson CR (2013). J Biomech 46:608–611 | [10.1016/j.jbiomech.2014.01.043](https://doi.org/10.1016/j.jbiomech.2014.01.043); [10.1016/j.jbiomech.2012.09.028](https://doi.org/10.1016/j.jbiomech.2012.09.028) | Plane- and rotation-dependent shoulder rhythm coefficients | 14m |
| Yoshida Y et al. (2023). J Biomech 111697 | [10.1016/j.jbiomech.2023.111697](https://doi.org/10.1016/j.jbiomech.2023.111697) | SC and AC rotations per degree; joint spaces | 14m |
| Li E, Bain GI, MacLean SBM (2026). J Wrist Surg 15:161–167 | [10.1055/a-2506-6910](https://doi.org/10.1055/a-2506-6910) | Distal radioulnar joint geometry with SDs | 14m |
| Tay SC et al. (2010); Matsuki K et al. (2010). Clin Biomech | [10.1016/j.clinbiomech.2010.03.010](https://doi.org/10.1016/j.clinbiomech.2010.03.010); [10.1016/j.clinbiomech.2010.07.006](https://doi.org/10.1016/j.clinbiomech.2010.07.006) | Forearm rotation axis coordinates per subject | 14m |
| Van Roy P et al. (2005). Ergonomics; Zampagni ML et al. (2008). Orthopedics | [10.1080/00140130500101361](https://doi.org/10.1080/00140130500101361); [10.3928/01477447-20080401-39](https://doi.org/10.3928/01477447-20080401-39) | Exact carrying-angle definitions, to make a target | 14m |
| Topp KS, Boyd BS (2006). Phys Ther 86(1):92–109 | [10.1093/ptj/86.1.92](https://doi.org/10.1093/ptj/86.1.92) | Review tables of upper-limb nerve excursion and strain | 18a |
| Botte MJ et al. (1990); Taleisnik J (1973); Korean J Anat (2007), pronator and FDS | DOIs not given in the report | The dorsal ulnar landmark definition; palmar cutaneous branch origin; pronator distances | 18a |
| Apfelberg DB, Larson SJ (1973); Pechan J, Julis I (1975) | DOIs not given in the report | Retinaculum elongation per degree; cubital intraneural pressure by elbow angle | 18a |
| Enad JG, Douglas TJ, Ruland RT (2015). Orthopedics | [10.3928/01477447-20150402-51](https://doi.org/10.3928/01477447-20150402-51) | Artery-to-coronoid distances at 0–120° flexion | 18b |
| Stapleton C, Herrington L, George K (2008). Phys Ther Sport | [10.1016/j.ptsp.2008.06.009](https://doi.org/10.1016/j.ptsp.2008.06.009) | Axillary artery diameter by arm position | 18b |
| Halliwill JR et al. (1999); Schnizer W et al. (1979); Blond L, Madsen JL (2000) | [10.1080/003655100750019233](https://doi.org/10.1080/003655100750019233) (Blond 2000); others not given in the report | Forearm venous pressure–volume coefficients; volume time courses; absolute limb blood volume | 18b |
| Sadeghi S et al. (2019). J Biomech | [10.1016/j.jbiomech.2018.11.045](https://doi.org/10.1016/j.jbiomech.2018.11.045) | Measured intramuscular pressure against shear modulus | 18b |
| Churchill RS et al. (2001). J Shoulder Elbow Surg 10:327; Iannotti JP et al. (1992). J Bone Joint Surg Am | [10.1067/mse.2001.115269](https://doi.org/10.1067/mse.2001.115269); [10.2106/00004623-199274040-00004](https://doi.org/10.2106/00004623-199274040-00004) | Glenoid size, version and inclination by sex (full texts) | 18c |
| Rainis EJ et al. (2009). J Biomech Eng | [10.1115/1.3005169](https://doi.org/10.1115/1.3005169) | Axillary-pouch shear coefficients | 18c |
| Williams GR et al. (1999). Clin Orthop 359:237; van der Helm FCT (1994). J Biomech 27:551; Garner BA, Pandy MG (1999). CMBBE 2:107 | [10.1097/00003086-199902000-00027](https://doi.org/10.1097/00003086-199902000-00027); [10.1016/0021-9290(94)90065-5](https://doi.org/10.1016/0021-9290(94)90065-5); [10.1080/10255849908907981](https://doi.org/10.1080/10255849908907981) | Scapulothoracic bursa anatomy; the ellipsoid radii and the conoid constraint of the two models | 18c |
| Chidgey LK et al. (1991); Adams BD, Holley KA (1993). J Hand Surg Am 18:919 | DOIs not given in the report | TFCC disc properties and strain | 18d |
| Mayfield JK et al. (1976). Anat Rec 186:417; Logan SE et al. (1986); Savelberg HH et al. (1992). J Biomech; Berger RA (2001), review | [10.1016/0021-9290(92)90256-z](https://doi.org/10.1016/0021-9290(92)90256-z) (Savelberg); others not given in the report | Primary extrinsic carpal ligament failure and stiffness; footprints | 18d |
| Smutz WP et al. (1998). J Biomech | [10.1016/S0021-9290(98)00043-8](https://doi.org/10.1016/S0021-9290(98)00043-8) | Thumb moment arms with signs and posture dependence, first hand | 18e |
| Lin GT et al. (1989, 1990); Manske PR, Lesker PA (1977) | [10.1016/S0363-5023(89)80043-7](https://doi.org/10.1016/S0363-5023(89)80043-7); [10.1016/0266-7681(90)90085-I](https://doi.org/10.1016/0266-7681(90)90085-I); [10.1016/S0072-968X(77)80009-0](https://doi.org/10.1016/S0072-968X(77)80009-0) | Pulley lengths, breaking loads and stiffness per pulley | 18e |
| Garcia-Elias M et al. (1991) I and II. J Hand Surg Am | [10.1016/S0363-5023(10)80079-6](https://doi.org/10.1016/S0363-5023(10)80079-6); [10.1016/S0363-5023(10)80080-2](https://doi.org/10.1016/S0363-5023(10)80080-2) | Extensor band geometry in 5 postures; stiffness of each band | 18e |
| Kuo PH, Deshpande AD (2012); Knutson JS et al. (2000). J Biomech | [10.1016/j.jbiomech.2012.07.034](https://doi.org/10.1016/j.jbiomech.2012.07.034); [10.1016/S0021-9290(00)00159-7](https://doi.org/10.1016/S0021-9290(00)00159-7) | Passive MCP moment–angle curves and fitted parameters | 18e |
| Xu R et al. (2022). J Biomech | [10.1016/j.jbiomech.2022.111027](https://doi.org/10.1016/j.jbiomech.2022.111027) | Palmar aponeurosis thickness and modulus maps (or ask the authors) | 18e |
| Tomlinson SE et al. (2007); Derler S, Gerhardt LC (2012), review | not verified in the report | Friction of finger skin against handles by normal force and moisture | 18e |
| Doyle JR, Blythe W (1977); Bayat A et al. (2002), thumb pulleys | not verified in the report | Thumb pulley anatomy | 18e |
| Burr DB et al. (1996); Földhazy Z et al. (2005); Al Nazer R et al. (2012) | [10.1016/8756-3282(96)00028-2](https://doi.org/10.1016/8756-3282(96)00028-2); [10.1302/0301-620X.87B2.14857](https://doi.org/10.1302/0301-620X.87B2.14857); [10.1016/j.jbiomech.2011.08.004](https://doi.org/10.1016/j.jbiomech.2011.08.004) | Per-subject, per-activity bone strains and gauge sites | 18f |
| Heers G et al. (2003). J Orthop Res 21:162 | [10.1016/S0736-0266(02)00103-1](https://doi.org/10.1016/S0736-0266(02)00103-1) | The long head of biceps rig, arc and values | 18g |
| Keir PJ, Wells RP (1999). Clin Biomech 14:635; Armstrong TJ, Chaffin DB (1979). J Biomech 12:567 | [10.1016/s0268-0033(99)00012-1](https://doi.org/10.1016/s0268-0033(99)00012-1); [10.1016/0021-9290(79)90045-9](https://doi.org/10.1016/0021-9290(79)90045-9) (the Deep Blue copy returned 403) | Tendon bend radii in the carpal tunnel and the pulley-belt force model | 18g |
| Kociolek AM, Keir PJ (2016). J Orthop Res 34:1248 | [10.1002/jor.23133](https://doi.org/10.1002/jor.23133) | The paratenon slip method; subjects' sex and age | 18g |
| Hagberg L et al. (1992). J Hand Surg Br 17:167 | [10.1016/0266-7681(92)90081-c](https://doi.org/10.1016/0266-7681(92)90081-c) | Human sheath fluid hyaluronan and protein values | 18g |
| Guenoun D et al. (2024). Surg Radiol Anat 46:1379; Stecco C et al. (2014). Surg Radiol Anat 36:561 | [10.1007/s00276-024-03415-9](https://doi.org/10.1007/s00276-024-03415-9); [10.1007/s00276-013-1152-y](https://doi.org/10.1007/s00276-013-1152-y) | Paratenon thickness SDs, probe and subjects | 18g |
| Shoap SC et al. (2024). Hand 19:400 | [10.1177/15589447221105539](https://doi.org/10.1177/15589447221105539) (PMC11067848 has no body text) | ECU subsheath tables | 18g |
| Eastman J et al. (2022). Gait Posture | [10.1016/j.gaitpost.2022.02.010](https://doi.org/10.1016/j.gaitpost.2022.02.010) | Torque–angle data at the passive end of range, uninvolved arms | 18h |

---

## 2. Open items our tools were blocked from

These are free to read, but the host refused automated fetches (HAL bot protection, PMC browser check, HTTP 403/500/503, rate limits). Open them in a browser and save to the local downloads folder (R14j suggests `Downloads/medical kenoma`). Where a PDF is a scan, it needs a person or OCR.

| Pri | Item | Link | What it gives | Reports |
|---|---|---|---|---|
| high | Yamamoto R et al. (2025). J Shoulder Elbow Surg (CC BY) | [10.1016/j.jse.2024.11.023](https://doi.org/10.1016/j.jse.2024.11.023) | Triceps intramuscular tendon and superficial aponeurosis: their extent, thickness and which heads attach where | 14a, 14g |
| high | Yoshitake 2018 author copy (see 1.1) | https://core.ac.uk/download/158602977.pdf | As 1.1: the only arm biceps–brachialis coupling data | 14i |
| high | Stanescu V (2004). UBC MSc thesis, elbow capsule | https://open.library.ubc.ca/collections/831/items/1.0091654 | The only elbow capsule tensile modulus and stiffness (snippet: 17.7 MPa, 5.8 N/mm), with regions, donors and method (I19) | 14l |
| high | Ludewig PM et al. (2009), supplementary appendix | PMC2657311, file `supp_91_2_378__1.pdf` (https://pmc.ncbi.nlm.nih.gov/articles/PMC2657311/) | Per-angle bone-pin shoulder rhythm in three planes, with the clavicle | 14m |
| high | Ker RF (1981). J Exp Biol 93:283 | [10.1242/jeb.93.1.283](https://doi.org/10.1242/jeb.93.1.283) | Along-fibre tendon loss at 0.22–11 Hz with n, temperature and strain amplitude: the key in-band source (library if JEB does not open it) | 14d |
| medium | Fuss FK (1991). J Anat 175:203–212 (scanned pages) | https://pmc.ncbi.nlm.nih.gov/articles/PMC1224480/ | Anterior and posterior bundle fibre taut angles | 14l |
| medium | Jordan D. Pitt thesis (UCL anterior bundle FE) | https://d-scholarship.pitt.edu/40311/ | Band slack, in situ loads and the FE set-up behind `jordan2019` and `jordan2022` | 14l |
| medium | HAL: Erlicher, Bonaventura & Bursi 2002 | https://hal.science/hal-00345290 | Nonlinear energy-stability conditions on α_m, α_f; whether Bossak is covered | 14j |
| medium | HAL: Doyen, Ern & Piperno 2011 | https://hal.science/hal-00440128 | Classification of contact time schemes by energy and oscillation; 1-D benchmarks for a lab | 14j, 13b |
| medium | HAL: Laursen & Chawla 1997 | https://hal.science/hal-01435617 | The dissipative-penalty argument behind lagged contact updates (R13b decision 3) | 13b, 14j |
| medium | HAL: Krenk 2006 | https://hal.science/hal-03282182 | Newmark energy balance with filter damping, for the energy ledger | 13b, 14j |
| low | HAL: Armero & Petőcz 1998; Hauret & Le Tallec 2006; Khenous, Laborde & Renard 2008 | https://hal.science/hal-01435615 ; https://hal.science/hal-00111458 ; https://hal.science/hal-00582045 | The other energy-conserving contact schemes R13b section 6 marks "not read" | 13b |
| medium | IPC supplement (κ adaptation) | https://ipc-sim.github.io | How κ changes within a solve, so it can be frozen per step | 14j |
| medium | Herbert RD, Gandevia SC (1995), PMC PDF | https://pmc.ncbi.nlm.nih.gov/articles/PMC1157912/ | Brachialis thickness values and the pennation definition (read before, but the numbers were not recorded) | 14b |
| medium | Kinugasa 2012; Englund 2011 (author manuscripts) | https://pmc.ncbi.nlm.nih.gov/articles/PMC3289422/ ; https://pmc.ncbi.nlm.nih.gov/articles/PMC3094039/ | Full numbers (our XML fetch got HTTP 500) | 14b |
| medium | Randhawa A, Wakeling JM (2018). J Exp Biol 221:jeb175794; Randhawa's SFU thesis | [10.1242/jeb.175794](https://doi.org/10.1242/jeb.175794); summit.sfu.ca | Two-plane fascicle cross-section strains | 14b |
| medium | Lujan TJ et al. (2009). J Appl Physiol 106:423 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2644241/ | Human MCL phase and dynamic modulus | 14d |
| medium | Lichtwark GA, Wilson AM (2005). J Exp Biol 208:4715 | [10.1242/jeb.01950](https://doi.org/10.1242/jeb.01950) | In vivo tendon hysteresis method and distribution | 14d |
| low | Goldstein SA et al. (1987). J Biomech 20:1, Deep Blue PDF | [10.1016/0021-9290(87)90261-2](https://doi.org/10.1016/0021-9290(87)90261-2) (Deep Blue copy returned no text) | Human FDP creep power-law constants | 14d |
| medium | Finni T et al. (2017). Scand J Med Sci Sports 27(1):26–34, JYX copy | [10.1111/sms.12615](https://doi.org/10.1111/sms.12615); JYX handle 123456789/54899 | Passive and active aponeurosis displacement; how activation scales τ_max | 14i |
| medium | Bojsen-Møller J et al. (2004; 2010). J Appl Physiol | [10.1152/japplphysiol.00084.2004](https://doi.org/10.1152/japplphysiol.00084.2004); [10.1152/japplphysiol.01381.2009](https://doi.org/10.1152/japplphysiol.01381.2009) | Shear-against-force curves; displacement with stimulation | 14i |
| medium | Tian M et al. (2012). J Appl Physiol 113:517 | [10.1152/japplphysiol.00111.2012](https://doi.org/10.1152/japplphysiol.00111.2012) | Soleus fascicle change and relative slip behind "< 5 N" | 14i |
| medium | Osamura N et al. (2007). Clin Biomech 22:999–1003 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2040304/ | Specimen size, test rate and strain range of G: needed to turn G into k_t | 14i |
| low | Franz JR, Thelen DG (2015). J Appl Physiol 119:242 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4526706/ | Depth-dependent tendon displacements by age | 14i |
| medium | Obropta EW, MIT thesis (elbow skin strain) | https://dspace.mit.edu/handle/1721.1/98588 | Skin strain maps at 15° steps, four subjects | 14h |
| low | Johns RJ, Wright V (1962). J Appl Physiol 17(5):824–828 | [10.1152/jappl.1962.17.5.824](https://doi.org/10.1152/jappl.1962.17.5.824) | Method and data behind the 2 % skin share of joint stiffness | 14h |
| medium | Otsuka S et al. (2018). J Biomech (open access) | [10.1016/j.jbiomech.2018.06.018](https://doi.org/10.1016/j.jbiomech.2018.06.018) | Site and sex differences in fascia lata moduli: the only sex signal for fascia | 14g |
| medium | Miller MC et al. (2025). J Biomech | [10.1016/j.jbiomech.2025.112760](https://doi.org/10.1016/j.jbiomech.2025.112760) | Moment-arm numbers for V13 (library if not open) | 14g |
| low | Schoeffl V et al. (2004), free PDF | https://pmc.ncbi.nlm.nih.gov/articles/PMC1724897/ | Per-subject resting and exercise deep-flexor pressures | 14g2 |
| low | Tubbs RS et al. (2011), arcade of Struthers | surgicalneurologyint.com (open journal) | Medial septum thickening dimensions | 14g2 |
| low | Main EK et al. (2011). J Biomech 44:863 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3048925/ | Subject data and spreads of the nerve's transverse Ogden constants | 14f |
| low | Moore SR, Milz S, Knothe Tate ML (2014). J Anat 224:142 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3969058/ | Periosteal cambium and fibrous thickness | 14f |
| low | Ruan XY et al. (2007). J Appl Physiol 102:748 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2758818/ | Upper-arm and forearm intermuscular fat areas (already listed in R9b) | 14f |
| low | Zou et al. (2014). CT Theory and Applications (in Chinese) | cttacn.org.cn (preview PDF) | Anterior elbow fat-pad thickness by age and sex; needs a reader of Chinese | 14f |
| low | Eycleshymer AC, Schoemaker DM (1911). Cross-section anatomy | HathiTrust facsimile (public domain in the US) | Drawn sections of the arm and elbow | 14f |
| low | Canoso JJ, Stack MT, Brandt KD (1983). Ann Rheum Dis 42(2):171–175 (scan) | https://pmc.ncbi.nlm.nih.gov/articles/PMC1001094/ | Absolute bursal areas from plaster casts | 14e |
| low | Floemer F et al. (2004). AJR 183(1):29–34 | [10.2214/ajr.183.1.1830029](https://doi.org/10.2214/ajr.183.1.1830029) | Pathological olecranon bursa sizes (AJR is often free after 12 months) | 14e |
| low | Leijnse JN et al. (2008). J Anat | https://pmc.ncbi.nlm.nih.gov/articles/PMC2666142/ ([10.1111/j.1469-7580.2008.01000.x](https://doi.org/10.1111/j.1469-7580.2008.01000.x)) | Deltoid internal tendon architecture | 14k |
| low | Akagi R et al. (2011). J Physiol Anthropol (J-STAGE) | [10.2114/jpa2.30.169](https://doi.org/10.2114/jpa2.30.169) | Per-site biceps width under contraction | 13a |
| medium | Kobayashi Y et al. (2026). J Sports Sci, supplementary tables (CC BY 4.0) | [10.1080/02640414.2026.2741751](https://doi.org/10.1080/02640414.2026.2741751) | The profiles behind Figure 4 and the absolute volumes behind Figure 3, which were only read by eye from raster figures | import |
| medium | Licence checks: Clauser, McConville & Young (1969) AMRL-TR-69-70 | https://ntrs.nasa.gov/citations/19700027497 | Authorship and distribution statement (DD Form 1473): if public domain, all 62 rows stay | 14n |
| medium | Licence checks: J-STAGE pages of `maruyama1991`, `ae1992`, `okada1996`, `nagaoka2002`, `murata2008` | [10.2114/ahs1983.10.61](https://doi.org/10.2114/ahs1983.10.61); [10.3951/biomechanisms.11.23](https://doi.org/10.3951/biomechanisms.11.23); [10.3951/biomechanisms.13.125](https://doi.org/10.3951/biomechanisms.13.125); [10.11239/jsmbe1963.40.239](https://doi.org/10.11239/jsmbe1963.40.239); [10.5432/ijshs.IJSHS20080338](https://doi.org/10.5432/ijshs.IJSHS20080338) | Each article's licence: any CC BY keeps its rows (117 in all) | 14n |
| high | Bank AJ et al. (1999). Circulation 100:41; Bank AJ et al. (1996). Circulation 94:3263 | [10.1161/01.cir.100.1.41](https://doi.org/10.1161/01.cir.100.1.41); [10.1161/01.cir.94.12.3263](https://doi.org/10.1161/01.cir.94.12.3263) | Brachial artery area, compliance and incremental modulus against transmural pressure, relaxed and contracted: the best calibration of an arm-artery law (R18b asks for a library copy if the browser fails). Merged: R14f listed Bank 1999 here at low priority | 14f, 18b |
| medium | Artery Research (2024): 104 volunteers, diameters from the brachial artery to the fingertip | [10.1007/s44200-024-00047-7](https://doi.org/10.1007/s44200-024-00047-7) (probably open; Springer blocked the tool) | A full arterial diameter map of the arm | 18b |
| medium | Crisco JJ et al. (2011). J Bone Joint Surg Am 93:169–177, full text (`crisco2011`) | [10.2106/JBJS.I.01222](https://doi.org/10.2106/JBJS.I.01222) (PMC copy behind a captcha this session; else library) | Wrist neutral zones and stiffness by direction; specimen preparation | 18d |
| medium | Kerkhof FD et al. (2018). J Anat 233:557–566 (`kerkhof2018`; R18e calls it `kerkhof2017`) | [10.1111/joa.12877](https://doi.org/10.1111/joa.12877) (journal, likely open) | A clean Table 1 of intrinsic hand architecture (the thesis-chapter copy read in R18e is column-shifted) | 18e |
| medium | Uchiyama S et al. (2008). J Biomech 41:1281 | PMC2390895 (blocked to the tool) | The bead-on-cable correction to the capstan relation | 18g |
| medium | Wiegner AW, Watts RL (1986). J Neurol Neurosurg Psychiatry 49:1171 | PMC1029052 (scans behind a browser check) | Per-subject elbow stiffness and torque–angle traces; the owner can open the PMC page in a browser | 18h |
| medium | Amadi HO et al. (2012); Amadi HO (2006) thesis | Imperial Spiral; EThOS | Glenohumeral ligament attachment coordinates | 18c |
| low | Rodríguez-Niedenführ M et al. (2001). J Anat 199:547 | [10.1046/j.1469-7580.2001.19950547.x](https://doi.org/10.1046/j.1469-7580.2001.19950547.x) (PMC1468366 PDF) | Arterial variant prevalence tables | 18b |
| low | Li MX et al. (2015). Neural Regen Res, Table 1 | [10.4103/1673-5374.150723](https://doi.org/10.4103/1673-5374.150723) (PMC4357098 PDF) | Ulnar collateral artery diameters and distances from the epicondyle | 18b |
| low | Humphreys PW, Lind AR (1963); Barcroft H, Millen JLE (1939), scans | PMC1359365; PMC1393980 | Forearm blood flow arrest against grip force | 18b |
| low | Itoi E et al. (1993). Tohoku J Exp Med 171:203 | J-STAGE scan, [10.1620/tjem.171.203](https://doi.org/10.1620/tjem.171.203) | Regional capsule moduli and failure (the scan needs OCR, locally) | 18c |
| low | Nagashima M et al. (2022), Figs 3–4 (CC BY) | [10.1186/s12891-022-05786-9](https://doi.org/10.1186/s12891-022-05786-9) | Ulnar nerve strain at each elbow angle (to digitise) | 18a |
| low | Tomažin T et al. (2026), supplement Table S3 | [10.1002/mus.70136](https://doi.org/10.1002/mus.70136) | Median nerve excursion with wrist and finger motion | 18a |
| low | Knowles NK et al. (2020). J Orthop Res 38:503 | [10.1002/jor.24482](https://doi.org/10.1002/jor.24482) (stated free at Wiley) | Humeral-head density–modulus coefficients of normal bone | 18f |
| low | Benjamin M et al. (2006); Apostolakos J et al. (2014); Moffat KL et al. (2008) | PMC2100202; PMC4241425; PMC2430342 | Enthesis zone thicknesses and moduli; the arm-specific classification | 18f |
| low | Akamatsu FE et al. (2020). Acta Cir Bras 35 | PMC7709896 (figures) | Dimensions of the pre-tricipital space, if the figures show them | 18g |

---

## 3. Datasets to download

All open. Free space on the repo disk on 2026-11-17: **41 GB**. Everything below together is about 30 GB, so download in order and delete raw archives once the derived tables are committed. Put each archive in its own new directory under `local/`.

| Pri | Dataset | Link | Licence | Size | What it gives | Reports |
|---|---|---|---|---|---|---|
| high | Pallarès-López et al. (2026) reaching dataset: transverse ultrasound of triceps and brachialis, motion capture, EMG; 36 adults | [10.6084/m9.figshare.31030252](https://doi.org/10.6084/m9.figshare.31030252) (code: github.com/RogerPallares/reaching-dataset) | CC BY 4.0 | about 2 GB | Triceps–brachialis boundary motion against the humerus in reaching: a check of cross-fibre coupling | 14i, import |
| high | OpenArm 2.0, the missing part (Sub1, Sub2) | https://simtk.org/frs/?group_id=1617 | CC BY 4.0 | not stated; part 001 was 2.0 GB zipped and 17 GB unpacked for 9 subjects, so about 0.5 GB zipped and 4 GB unpacked (estimate) | Sub1 has the full hand-cleaned segmentation set: needed before load-dependent shape pass marks are set | import |
| medium | MULTIS in vitro: CT and 3 T MRI of 9 whole cadaver arms (`schimmoeller2020`, `multis-simtk`) | http://archive.simtk.org/multisgamma/ (dataset DOI 10.18735/JHE9-JH38) | CC BY 4.0 (R14k notes a use agreement) | about 0.6 GB CT + 3 × 77 MB MRI per donor, so about 7–8 GB for 9 (estimate from the registry); MRI only is about 2 GB | Forearm muscles, fascia, septa and fat pads of 9 donors, after our own segmentation | 14k, 14f |
| medium | Wang (2026) elbow CT set | https://zenodo.org/records/20305534 | CC BY 4.0 | 15.5 GB (about 16 GB on disk) | Measured humeroulnar congruence in 201 elbows (no radius). **Owner, 2026-11-18: not yet; later.** | 14m, 17 |
| low | Kolz et al. (2021) shoulder kinematics, the rest of the archive (CT meshes) | [10.5281/zenodo.4289456](https://doi.org/10.5281/zenodo.4289456) | CC BY 4.0 | 151 MB (2.3 MB of pose files already read by range requests) | The bone meshes for the 20 subjects; the IRaB and IRaM trials R14m wants analysed | 14m |
| low | BodyParts3D 4.0: arm arteries and veins (FJ2268–FJ2373) and whole-body skin (FJ2810) | BodyParts3D release 4.0 (as already used in `local/bodyparts3d-release3`) | CC BY 4.0 | small (meshes) | Vessel channels in the filler; a skin surface | 14f |
| medium | OrthoLoad database (Bergmann et al. 2011, J Biomech 44:1543, [10.1016/j.jbiomech.2011.02.142](https://doi.org/10.1016/j.jbiomech.2011.02.142)) | orthoload.com | free registration; reuse terms not read | not stated | Glenohumeral joint force against angle, with and without a held weight | 18c |
| medium | Brown carpal database (Crisco lab) | simtk.org/projects/carpal-database | shown as "MIT Use Agreement"; text not read (needs a SimTK login) | not stated | Carpal bone kinematics; usable only once the agreement's text is read | 18d |

---

## 4. Requests to researchers, companies and rights holders

No one has been contacted. Personal e-mail addresses are deliberately left out; use the contact printed in each paper.

| Pri | Who | What to ask for | Why | Reports |
|---|---|---|---|---|
| high | Corresponding author, Fukuda et al. 2024 (NICT CiNet, Osaka) | Expert-20 label volumes with image geometry; then the Tool-87 labels, the two templates, per-participant metadata, per-element accuracy, and reuse terms. The full draft is in `reports/fukuda2024-data-request.md` | The largest arm segmentation found (88 men): the only route to statistics of upper-limb muscle shape for personalisation | fukuda, 14k |
| high | Myoton AS (Tallinn), the manufacturer | The MyotonPRO probe's moving mass; the instrument's own decrement on an elastic reference body; what m_probe is in S = a·m/Δl | Without it the tissue's own damping ratio cannot be separated from the probe's; settles R14c section 4 without the Myoton-3 proxy | 13b, 14c |
| high | Delp lab, Stanford NMBL (Pappas et al. 2002) | The raw cine phase-contrast MRI of the upper arm, if brachialis is visible in the same oblique-sagittal plane as biceps | The first biceps–brachialis slip estimate, from existing data | 14i |
| high | Wiley permissions, or the corresponding author of Ackland et al. 2008 (Pandy group, Melbourne) | Permission to commit Table 1's 54 moment-arm rows | A default test asserts these rows; without permission they must be reduced to derived ranges | 14n |
| medium | Henninger lab, University of Utah (Kolz et al. 2021) | The torso marker tracks for the open shoulder dataset | Makes the rhythm thorax-referenced; at present trunk lean counts as shoulder motion | 14m |
| medium | Mayo Clinic MR elastography group (Hojo et al. 2024, MRM) | Whether they would run slip-interface imaging on the upper arm, or share any arm scans | Bounds k_t and maps where the arm's interfaces slip and where they are bonded; checks the R13c interface table | 14i |
| medium | Namburi P, MIT (Namburi et al. 2025, Sci Rep 15:36532) | Interface speeds in mm/s by group; the paper says data "on reasonable request" | Sliding speeds between muscle layers in vivo | 14i |
| medium | Maas group, VU Amsterdam (Bernabei, Maas & van Dieën 2016) | The interface area of the rat pathway | To normalise their stiffness to Pa/m for k_t | 14i |
| medium | Corresponding author, Shiwaku et al. 2025 (Sapporo Medical University) | Absolute gliding forces in N (the paper gives only %) | A cadaver interface force scale | 14i |
| medium | Sack group, Charité (Klatt et al. 2010) | Per-subject G′, G″ by frequency, with sex and age | Frequency dependence of muscle stiffness, per subject | 14c |
| medium | Stecco group, Padua | Stecco 2007 traction data; Pettenuzzo 2025 and Fontanella 2022 fat-pad constants | The only measured resistance of the fascial expansions; fat-pad laws | 14g, 14f |
| medium | Corresponding author, Bern shoulder segmentation (Diagnostics 2023, 13:1668, [10.3390/diagnostics13101668](https://doi.org/10.3390/diagnostics13101668)) | Whether the labelled rotator cuff MRIs are available, and on what terms | A second set of cuff shapes | 14k |
| medium | Deschrijver group (Deschrijver et al. 2019, `deschrijver2019`) | Per-subject radial-head long-axis angles (corrected LARH-X, PRUJ-Neu, LARH-Neu) with sex and age; **owner, 2026-11-18: not yet** | Personalisation and the spread of the +33° orientation used in joint round 4 | 17 |
| low | Authors or MorphoSource page, Kerkhof et al. 2018 (P419; `kerkhof2018`) | The licence of the segmented forearm and of the deposited MRI/CT surfaces | One 7 T forearm segmentation with intrinsic hand muscles; unusable until the licence is known | 14k, 18e |
| low | Ajou University (Visible Korean upper limb, Kim, Hur & Park 2024) | Reuse terms for the high-resolution sections | Checking septum widths; no reuse licence stated | 14g2 |
| low | Elsevier permissions (Ettema et al. 1998) | Only if the owner prefers to keep raw rows over derived ranges | R14n section 6 | 14n |
| low | Lake lab, Washington University (Castile 2022, Smith 2019) | Which joints the capsule tests covered; regional values | Elbow capsule properties (I19) | 14l |
| high | The Solitro laboratory, LSU Health Shreveport (Smidt K et al. 2020, ORS abstract) | The valgus rig's axial control mode, pivot height and fixture compliance | R18h models Solitro's rig as a closed chain; the target cannot be matched without them | 18h |
| medium | Corresponding author, Mihata et al. 2025 (Clin Shoulder Elb) | Per-specimen ulnar nerve gliding and elongation data | Subject-level validation data for the sliding nerve lines | 18a |
| medium | Auckland Bioengineering Institute (SPARC Physiome exposure b03, https://models.cellml.org/e/b03) | The licence of `nerve_centerlines.exf` | A second open set of nerve centrelines, beside the Apache-2.0 AnatomicMaps points | 18a |
| medium | ARMS hand model group (W. M. Murray lab; https://simtk.org/projects/arms_hand_model) | The text of the Custom Use Agreement; whether numbers and paths may be reused in an Apache-licensed project | The only open hand model with the extensor network | 18e |
| medium | DBCLS (BodyParts3D) | Whether the atlas donor was imaged supine | Would explain the atlas girdle pose against measured resting angles (R18c section 1.2) | 18c |
| low | Bachus lab, University of Utah (Drew et al. 2019) | The data behind Fig. 7 | Humeral cortical thickness at 20–80 % of length by sex | 18f |

Authors who are also listed in section 1 as a route to a paper copy (Hughes group for Langenderfer, Gordon group for Ocran, Kanehisa lab for Yoshitake, Herbert group for Hodges, Flynn and Taberner at Auckland, the Weiss lab for Bonifasi-Lista) are not repeated here.

---

## 5. Studies that would need new measurement

Nothing found in the literature for these. Each line names the report with the protocol or the gap.

| Pri | Study | Report |
|---|---|---|
| high | Longitudinal ultrasound speckle tracking of biceps sliding over brachialis: passive flexion 20–120° at 10 and 60°/s, forearm rotation at 100° and 160°, selective NMES of biceps; 10–15 adults of both sexes; repeat for brachioradialis beside brachialis | R14i section 6 item 1; R13c section 8 |
| high | Regional fascicle lengths of the triceps medial head (proximal-septal, superficial distal, deep distal) by extended-field-of-view ultrasound, Nelson 2016 protocol at three sites; and of brachialis (SH, DH, distal DH) | R14a "What to measure" item 4; R13a "What to measure" item 1 |
| high | Fascia prestrain: 5 mm dot grid on brachial fascia in fresh-frozen arms, stereo DIC, then incision; ideally after pressurising the compartment to 8 mmHg | R14g2 section 3 |
| medium | Cadaver pull test of the biceps–brachialis plane: distal biceps tendon at 2 and 60 mm/s, before and after dissecting the plane | R14i section 6 item 6 |
| medium | New cine phase-contrast MRI of the upper arm through flexion, both muscles' velocity fields; 1.5 T, 10–15 min, 5–10 subjects | R14i section 6 item 4 |
| medium | MR-elastography slip imaging of the upper arm (with the Mayo group, section 4) | R14i section 6 item 5 |
| medium | Upper-arm whole-compartment impulse decay with EMG-confirmed relaxation, and damping against elbow angle and activation | R13b sections 2.3 and 11.5 |
| medium | Multi-frequency in vivo shear of biceps, brachialis or triceps below 25 Hz; quasi-static in vivo shear modulus of a slack upper-arm muscle | R14c section 3.4 |
| medium | Tensile, biaxial or viscoelastic tests of the brachial and antebrachial fascia, the septa and the brachialis aponeurosis; bundle directions relative to the limb axis; septum widths and medial septum thickness; lacertus force share (never measured) | R14g section 5; R14g2 section 5 |
| low | Speckle tracking across the triceps long–medial head interface during passive shoulder flexion | R14a "What to measure" item 5 |
| low | Sarcomere length of the articularis cubiti at a known elbow angle | R13a "What to measure" item 3 |
| low | Skin of the living arm: tension-line map against elbow angle (Reviscometer or aspiration); retinacula cutis density and stiffness per area; skin-on-skin friction; viscoelastic time constants; excision shrinkage | R14h section 12 items 2–6 |
| low | Bursae: subtendinous triceps bursa; any bursa's area, wall thickness and fluid volume at rest in living adults; bursal fluid rheology and friction | R14e section 9 |
| medium | Ultrasound of the brachial artery across 0–145° of elbow flexion: longitudinal sliding, bend radius and calibre, with an ultrasound group working on nerve excursion. **Owner: not sending now, listed only.** | R18b Access needed; section 4.2 |
| medium | A direct weighing of fresh human humerus, ulna and radius (an anatomy department or body-donation programme) | R18f section 2 (the derived bone masses are unchecked) |

Literature searches still open (no measurement needed yet): a measured elbow flexion moment arm of ECRB, ECU and ED (I29c, R14k); Lam 1990's citation (R14d).

---

## 6. Corrections found while compiling

The Crossref check on 2026-11-17 found these DOIs in the reports or the registry to be wrong or doubtful. The reports and the registry were not edited; whoever next touches them should fix them.

| Report | Printed DOI | It resolves to | Correct DOI (Crossref) |
|---|---|---|---|
| R14k | 10.1016/S0268-0033(98)00097-3 (Bogduk 1998) | nothing (not in Crossref) | 10.1016/S0268-0033(98)00102-8, as in the registry |
| R14h | 10.1109/AERO.2015.7118920 (Obropta & Newman 2015) | "Understanding international GNC hardware trends" | 10.1109/aero.2015.7119176 |
| R14f | 10.1007/s12565-020-00536-0 (Stouthandel 2020) | a goat-head CT anatomy paper, same issue | 10.1007/s12565-020-00535-1 |
| R14d | 10.1016/S0045-7825(01)00179-4 (Holzapfel & Gasser 2001) | nothing (not registered) | 10.1016/S0045-7825(00)00323-6 (CMAME 190:4379–4403) |
| R14e | 10.1016/S0021-9290(02)00244-1 (Schweizer et al. 2003) | nothing (not registered) | 10.1016/S0021-9290(02)00242-7 (J Biomech 36:63–71) |
| registry `tubbs2009`, R14g | 10.3171/2009.3.JNS09140 | an erratum notice, J Neurosurg 111:638 | article DOI not found; check in the library |
| R14g2 `stecco2008af` | 10.1002/ca.20595 | the BACA Winter Meeting 2007 abstracts, Clin Anat 21:193–206 | probably right, but the item may be a conference abstract rather than a paper |

Found while the R18 reports were consolidated into the registry (2026-11-18); the reports were not edited:

- **R18d `shiode2024`:** the title printed in R18d ("In vivo kinematics of the interosseous membrane during forearm rotation") is not the title Crossref gives for its DOI 10.1038/s41598-024-55956-z ("Reproduction of forearm rotation dynamic using intensity-based biplane 2D–3D registration matching method"), which R18h prints. There is one registry entry, with R18h's title.
- **Id collisions:** R18b's `zhang2024` (a viscoelastic law for arteries, Acta Biomater) and R18c's `tubbs2007` (the interclavicular ligament, Surg Radiol Anat 29:357) name papers other than the registered `zhang2024` and `tubbs2007`. They are registered as `zhang2024artery` and `tubbs2007icl`.
- **Same paper, two ids:** R18e's `kerkhof2017` is the registered `kerkhof2018` (DOI 10.1111/joa.12877); it was not registered again.
- **R18g `pacek2010`:** the carpal tunnel width, depth, length and area that R18g cites under `pacek2010` (the transverse carpal ligament paper) look like the values of `pacek2010ct` (Morphological analysis of the carpal tunnel, Hand 5(1):77–81). To be checked.
- **DOIs the reports did not print**, completed from a Crossref search: `sunderland1961`, `gelberman1981`, `gelberman1983`, `millesi1995`, `odriscoll1991`, `mccully2005`, `conzen2000`, `nyffeler2006`, `williams1999`, `vanderhelm1994`, `garner1999`, `malicky1996`, `harley2015`, `moro-oka1999`, `sun2006lub`, `hagberg1991`, `theobald2012` (see their registry notes).

# Thelen 2003 muscle, as implemented in OpenSim `Thelen2003Muscle`

**Authority:** opensim-core at tag `4.6` (commit `52094cc61c3e795552c658e34a73d083f4662c6b`), source id `opensim-core-4.6` in `sources.toml`.
**Not used:** the paper itself (Thelen DG, J Biomech Eng 125(1):70–77, 2003, doi:10.1115/1.1531112). It is closed access and was not obtained, so nothing below is taken from it. Where this file says "the paper", it is repeating what the OpenSim source says about the paper.

Every `Source:` line gives a file path and line range at tag `4.6`; every `Quote:` is verbatim from those lines. File paths are relative to the repository root of opensim-core, and the raw URL is `https://raw.githubusercontent.com/opensim-org/opensim-core/4.6/<path>`.

Values marked *computed* were evaluated with `compute_checkpoints.py` from the transcribed equations. They are not quoted from a source.

## Symbols

| Symbol (ASCII) | Meaning | Unit |
|---|---|---|
| `a` | activation (state) | – |
| `u` | excitation (control) | – |
| `lce`, `lceN = lce/lopt` | fibre length, normalised fibre length | m, – |
| `tl`, `tlN = tl/tsl` | tendon length, normalised tendon length | m, – |
| `ml`, `dml` | muscle–tendon length and its rate | m, m/s |
| `phi` | pennation angle | rad |
| `lopt`, `tsl`, `Fiso`, `alpha0` | optimal fibre length, tendon slack length, maximum isometric force, pennation at optimal fibre length | m, m, N, rad |
| `Vmax` | `max_contraction_velocity` | optimal fibre lengths / s |
| `dlceN = dlce/(Vmax*lopt)` | normalised fibre velocity, positive when lengthening | – |
| `fal, fpe, fse, fv` | active force–length, passive force–length, tendon force–length, force–velocity multipliers | – (units of `Fiso`) |

## 1. Properties and defaults

| Property | Default | Unit | Source (tag 4.6) | Quote |
|---|---|---|---|---|
| `FmaxTendonStrain` | 0.04 | – | `OpenSim/Actuators/Thelen2003Muscle.cpp` L179 | `constructProperty_FmaxTendonStrain(0.04); // was 0.033` |
| `FmaxMuscleStrain` | 0.6 | – | same file L180 | `constructProperty_FmaxMuscleStrain(0.6);` |
| `KshapeActive` | 0.45 | – | same file L181 | `constructProperty_KshapeActive(0.45);` |
| `KshapePassive` | 5.0 | – | same file L182 | `constructProperty_KshapePassive(5.0);` |
| `Af` | 0.25 | – | same file L183 | `constructProperty_Af(0.25);` |
| `Flen` | 1.4 | – | same file L184 | `constructProperty_Flen(1.4);    //was 1.8,` |
| `fv_linear_extrap_threshold` | 0.95 | – | same file L185 | `constructProperty_fv_linear_extrap_threshold(0.95);` |
| `maximum_pennation_angle` | acos(0.1) = 1.4706289056333368 rad (84.26°) | rad | same file L186–187 | `constructProperty_maximum_pennation_angle(acos(0.1));` |
| `activation_time_constant` | 0.015 | s | same file L188 | `constructProperty_activation_time_constant(0.015);` |
| `deactivation_time_constant` | 0.050 | s | same file L189 | `constructProperty_deactivation_time_constant(0.050);` |
| `minimum_activation` | 0.01 | – | same file L190 | `constructProperty_minimum_activation(0.01);` |
| `min_control` | = `minimum_activation` | – | same file L192 | `setMinControl(get_minimum_activation());` |
| `max_contraction_velocity` | 10.0 | optimal fibre lengths / s | `OpenSim/Simulation/Model/Muscle.cpp` L154 | `constructProperty_max_contraction_velocity(10.0);` |
| `max_isometric_force` | 1000.0 | N | `OpenSim/Simulation/Model/Muscle.cpp` L150 | `constructProperty_max_isometric_force(1000.0);` |
| `optimal_fiber_length` | 0.1 | m | same file L151 | `constructProperty_optimal_fiber_length(0.1);` |
| `tendon_slack_length` | 0.2 | m | same file L152 | `constructProperty_tendon_slack_length(0.2);` |
| `pennation_angle_at_optimal` | 0.0 | rad | same file L153 | `constructProperty_pennation_angle_at_optimal(0.0);` |
| `default_activation` | 0.05 | – | `OpenSim/Simulation/Model/ActivationFiberLengthMuscle.cpp` L60 | `constructProperty_default_activation(0.05);` |

Property descriptions (units of each property) are in `OpenSim/Actuators/Thelen2003Muscle.h` L120–151, e.g. `OpenSim_DECLARE_PROPERTY(Af, double, "force-velocity shape factor");` and `OpenSim/Simulation/Model/Muscle.h` L93–94: `"Maximum contraction velocity of the fibers, in optimal fiberlengths/second"`.

Validity limits enforced at finalisation (`OpenSim/Actuators/Thelen2003Muscle.cpp` L79–109): all shape properties > 0, `Flen > 1.0`, `fv_linear_extrap_threshold > 1.0/Flen`, `minimum_activation >= 0.01`, `min_control >= minimum_activation`.
Quote (L103–105): `OPENSIM_THROW_IF_FRMOBJ(get_minimum_activation() < 0.01, InvalidPropertyValue, getProperty_minimum_activation().getName(), "Minimum activation cannot be less than 0.01");`

### Values the Arm26 model overrides

`education/data/elbow-v1/sources/arm26.osim` (source id `arm26-osim`) sets the same values on all six `Thelen2003Muscle` actuators (TRIlong L1080–1096, repeated for the other five):

| Property | Arm26 value | OpenSim default |
|---|---|---|
| `max_contraction_velocity` | 10 | 10.0 |
| `FmaxTendonStrain` | 0.033 | 0.04 |
| `FmaxMuscleStrain` | 0.6 | 0.6 |
| `KshapeActive` | 0.5 | 0.45 |
| `KshapePassive` | 4 | 5.0 |
| `Af` | 0.3 | 0.25 |
| `Flen` | 1.8 | 1.4 |
| `activation_time_constant` | 0.01 | 0.015 |
| `deactivation_time_constant` | 0.04 | 0.050 |

The file does not set `minimum_activation`, `fv_linear_extrap_threshold` or `maximum_pennation_angle`, so those keep the defaults above. The Arm26 values equal the defaults of `Thelen2003Muscle_Deprecated` (section 9), with the exception that the deprecated class also has `damping`, `Vmax0`, which `Thelen2003Muscle` does not have.

## 2. Activation dynamics

`Thelen2003Muscle` owns a `MuscleFirstOrderActivationDynamicModel` and copies its three properties into it.

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L135–137
Quote: `actMdl.set_activation_time_constant(get_activation_time_constant());`

**T-ACT.** ASCII:

```
ac  = clamp(a_min, a, 1)
tau = t_act * (0.5 + 1.5*ac)        if u > ac
tau = t_deact / (0.5 + 1.5*ac)      otherwise
da/dt = (u - ac) / tau
```

LaTeX:

$$\dot a = \frac{u-\bar a}{\tau(u,\bar a)},\qquad \bar a=\min(\max(a,a_{min}),1),\qquad
\tau=\begin{cases}\tau_{act}\,(0.5+1.5\,\bar a) & u>\bar a\\[2pt] \dfrac{\tau_{deact}}{0.5+1.5\,\bar a} & \text{otherwise}\end{cases}$$

Source: `OpenSim/Actuators/MuscleFirstOrderActivationDynamicModel.cpp` L77–87
Quote: `activation = clamp(get_minimum_activation(), activation, 1.0);`
Quote: `get_activation_time_constant() * (0.5 + 1.5*activation) :`
Quote: `get_deactivation_time_constant() / (0.5 + 1.5*activation);`
Quote: `return (excitation - activation) / tau;`

The excitation `u` is used as given; only the activation is clamped in this function. The call site passes the raw control and state.
Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L701–707
Quote: `double dadt = getActivationModel().calcDerivative(activation,excitation);`
Source: `OpenSim/Simulation/Model/Actuator.cpp` L192–195
Quote: `return getControls(s)[0];`

The stand-alone defaults of the activation model (used only if it is not owned by a muscle) are 0.010 s, 0.040 s, 0.01.
Source: `OpenSim/Actuators/MuscleFirstOrderActivationDynamicModel.cpp` L63–65
Quote: `constructProperty_activation_time_constant(0.010);`

What the source says about typical values:
Source: `OpenSim/Actuators/MuscleFirstOrderActivationDynamicModel.h` L43–50
Quote: `Activation time constant. A typical value is 0.010 s (10 ms).`
Quote: `Deactivation time constant. A typical value is 0.040 s (40 ms).`
Quote: `a = 0, this value is typically set to between 0.01 and 0.1 for use with`

## 3. Active force–length curve

**T-FAL.** ASCII: `fal(lceN) = exp( -(lceN - 1)^2 / KshapeActive )`

$$f_{AL}(\tilde l^{CE}) = \exp\!\left(-\frac{(\tilde l^{CE}-1)^2}{K_{shape,active}}\right)$$

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L1419–1424
Quote: `double x=(lceN-1.)*(lceN-1.);`
Quote: `double fal = exp(-x/kShapeActive);`

Derivative (L1425–1433): `dfal/dlceN = -2*(lceN - 1)/KshapeActive * exp(-(lceN-1)^2/KshapeActive)`.
Quote: `double dfal_d_lceN = -0.2e1 * t1 * t2 * t6;`

The curve is never zero. Source: `OpenSim/Actuators/Thelen2003Muscle.h` L85–86, Quote: `muscle is a Gaussian, which is always greater than 0.`

## 4. Passive fibre force–length curve

**T-FPE.** ASCII:

```
fpe(lceN) = ( exp(KshapePassive*(lceN - 1)/FmaxMuscleStrain) - 1 ) / ( exp(KshapePassive) - 1 )   if lceN > 1
fpe(lceN) = 0                                                                                    otherwise
```

$$f_{PE}(\tilde l^{CE})=\begin{cases}\dfrac{\exp\!\big(k_{PE}(\tilde l^{CE}-1)/\varepsilon_0^M\big)-1}{\exp(k_{PE})-1} & \tilde l^{CE}>1\\[4pt] 0 & \text{otherwise}\end{cases}$$

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L1440–1452
Quote: `if(lceN > 1.0){`
Quote: `double t5 = exp(kpe * (lceN - 0.10e1) / e0);`
Quote: `fpe = (t5 - 0.10e1) / (t7 - 0.10e1);`

`fpe = 1` at `lceN = 1 + FmaxMuscleStrain`. There is no switch to a linear law above that length in this class; the exponential continues (compare section 9). *Computed:* `fpe(2.0) = 28.214998109367283` with the defaults.

Derivative (L1454–1466): `dfpe/dlceN = (kpe/e0) * exp(kpe*(lceN-1)/e0) / (exp(kpe) - 1)` for `lceN > 1`, else 0.

## 5. Tendon force–strain curve

Let `x = tlN - 1` (tendon strain) and `e0 = FmaxTendonStrain`.

**T-FSE constants.** ASCII:

```
kToe = 3.0
Ftoe = 33/100
eToe = 99*e0*exp(3) / (166*exp(3) - 67)
klin = (67/100) / ( e0 - 99*e0*exp(3)/(166*exp(3) - 67) )
```

$$k_{toe}=3,\quad F_{toe}=\tfrac{33}{100},\quad \varepsilon_{toe}=\frac{99\,\varepsilon_0\,e^{3}}{166\,e^{3}-67},\quad k_{lin}=\frac{0.67}{\varepsilon_0-\varepsilon_{toe}}$$

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L1284–1290
Quote: `double kToe = 3.0;`
Quote: `double Ftoe = 33.0/100.0;`
Quote: `double eToe = (0.99e2*e0*t1) / (0.166e3*t1 - 0.67e2);`
Quote: `* 1.0/(e0 - (0.99e2*e0*t1) / (0.166e3*t1 - 0.67e2));`

**T-FSE.** ASCII:

```
fse(tlN) = klin*(x - eToe) + Ftoe                                   if x > eToe
fse(tlN) = Ftoe/(exp(kToe) - 1) * ( exp(kToe*x/eToe) - 1 )          if 0 < x <= eToe
fse(tlN) = 0                                                        if x <= 0
```

$$f_{SE}(\tilde l^T)=\begin{cases}k_{lin}(\varepsilon-\varepsilon_{toe})+F_{toe} & \varepsilon>\varepsilon_{toe}\\[3pt] \dfrac{F_{toe}}{e^{k_{toe}}-1}\Big(e^{k_{toe}\varepsilon/\varepsilon_{toe}}-1\Big) & 0<\varepsilon\le\varepsilon_{toe}\\[3pt] 0 & \varepsilon\le 0\end{cases},\qquad \varepsilon=\tilde l^T-1$$

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L1292–1299
Quote: `if (x > eToe){`
Quote: `fse = klin*(x-eToe)+Ftoe;`
Quote: `fse =(Ftoe/(exp(kToe)-1.0))*(exp(kToe*x/eToe)-1.0);`

The toe/linear switch is at tendon strain `eToe`. *Computed:* `eToe/e0 = 0.6086155378758797` and `klin*e0 = 1.7118717395263434` for any `e0`; with the default `e0 = 0.04`, `eToe = 0.02434462151503519`, `klin = 42.796793488158585`; with the Arm26 `e0 = 0.033`, `eToe = 0.02008431274990403`, `klin = 51.874901197767976`. By construction `fse = 1` at `x = e0` and both value and slope are continuous at `eToe` (toe-side slope at `eToe` equals `klin`, *computed*). The slope is not continuous at slack length: it jumps from 0 to `Ftoe*kToe/((exp(kToe) - 1)*eToe)`, which is 2.1307 for the default `e0` (*computed*).

Derivative (L1305–1339): `dfse/dtlN = klin` for `x > eToe`; `(Ftoe/(exp(kToe)-1))*(kToe/eToe)*exp(kToe*x/eToe)` for `0 < x <= eToe`; 0 otherwise.

What the source says about the paper's constants:
Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L1278–1283
Quote: `/*The paper reports etoe = 0.609e0, however, this is a severely rounded off`

## 6. Force–velocity relationship

OpenSim does not evaluate `fv` from velocity during a simulation. It computes the active fibre force that equilibrium demands and maps it to a fibre velocity with the function below. Inputs: clamped activation `a`, `fal`, and `Fm = a*fal*fv` (active fibre force in units of `Fiso`).

**T-FV (forward: force to velocity).** ASCII:

```
afl      = a*fal
Fm_asyC  = 0
Fm_asyE  = afl*Flen
thr      = fv_linear_extrap_threshold

if 0 < Fm < thr*Fm_asyE:                       # Thelen region
    if Fm <= afl:   b = afl + Fm/Af                                   # shortening
    else:           b = (2 + 2/Af)*(afl*Flen - Fm)/(Flen - 1)         # lengthening
    dlceN = (0.25 + 0.75*a)*(Fm - afl)/b
else:                                          # linear extrapolation
    if Fm <= 0:     Fm0 = 0
                    b   = afl + Fm0/Af
                    db  = 1/Af
    else:           Fm0 = thr*Fm_asyE
                    b   = (2 + 2/Af)*(afl*Flen - Fm0)/(Flen - 1)
                    db  = -(2 + 2/Af)/(Flen - 1)
    dlce0   = (0.25 + 0.75*a)*(Fm0 - afl)/b
    dlcedFm = (0.25 + 0.75*a)/b - (0.25 + 0.75*a)*(Fm0 - afl)/b^2 * db
    dlceN   = dlce0 + dlcedFm*(Fm - Fm0)

fibre velocity  dlce = dlceN * Vmax * lopt
```

LaTeX, Thelen region:

$$\tilde v^{CE}=(0.25+0.75a)\,\frac{F^M-a f_{AL}}{b},\qquad
b=\begin{cases}a f_{AL}+F^M/A_f & F^M\le a f_{AL}\\[4pt] \dfrac{(2+2/A_f)\,(a f_{AL}F^M_{len}-F^M)}{F^M_{len}-1} & F^M>a f_{AL}\end{cases}$$

LaTeX, extrapolation from the last valid point $F^M_0\in\{0,\;0.95\,a f_{AL}F^M_{len}\}$:

$$\tilde v^{CE}=\tilde v^{CE}(F^M_0)+\left.\frac{\partial \tilde v^{CE}}{\partial F^M}\right|_{F^M_0}(F^M-F^M_0),\qquad
\frac{\partial \tilde v^{CE}}{\partial F^M}=\frac{0.25+0.75a}{b}-\frac{(0.25+0.75a)(F^M-af_{AL})}{b^2}\frac{\partial b}{\partial F^M}$$

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L1509–1580
Quote: `if (Fm > Fm_asyC && Fm < Fm_asyE*asyE_thresh){`
Quote: `b = afl + Fm/af;`
Quote: `b = ((2+2/af)*(afl*flen-Fm))/(flen-1);`
Quote: `dlceN = (0.25 + 0.75*a)*(Fm-afl)/b;`
Quote: `Fm0 = asyE_thresh*Fm_asyE;`
Quote: `dlceN = dlce0 + dlcedFm*(Fm-Fm0);`
Quote (L1546–1547): `//Scaling by VMAX is left out, and is post multiplied outside`

The code attributes the two branches to the paper's equations 6 and 7.
Quote (L1533–1534): `//If fv is in the appropriate region, use` / `//Thelen 2003 Eqns 6 & 7 to compute dlceN`

Consequences of the transcription (*computed*, not quoted):

- At `Fm = 0` the velocity is `dlceN = -(0.25 + 0.75*a)`, i.e. the unloaded shortening speed is `(0.25 + 0.75*a)*Vmax` fibre lengths per second: `Vmax` at `a = 1`, `0.625*Vmax` at `a = 0.5`.
- On the shortening branch, with `F = Fm/(a*fal)` and `s = -dlceN/(0.25+0.75*a)`, the relation is exactly Hill's hyperbola `(F + Af)*(s + Af) = Af*(1 + Af)` (checked numerically at `F = 0.1, 0.5, 0.9`). `Af` is therefore Hill's `a/P0`.
- The slope `d(dlceN)/dFm` is discontinuous at `Fm = a*fal` (zero velocity): `1/((1+1/Af)*afl)` on the shortening side and half of that on the lengthening side (`0.2` and `0.1` for `a = fal = 1`, `Af = 0.25`). The curve is C0 at isometric.
- The lengthening branch has a vertical asymptote at `Fm = afl*Flen`; extrapolation starts at `0.95` of it. With defaults and `a = fal = 1` the switch is at `fv = 1.33`, `dlceN = 0.18857142857142828`; with the Arm26 values at `fv = 1.71`, `dlceN = 0.7282051282051274`.

**T-FV-INV (velocity to force).** OpenSim inverts T-FV by Newton iteration on `Fm` starting from `fv = 1`, with the derivative `dlcedFm` above, and returns `max(0, Fm/(a*fal))`.

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L1664–1699
Quote: `delta_aFalFv = -ferr/(dlceN1_d_Fm);`
Quote: `result = max(0.0, aFalFv/(aAct*aFal));`

It is called with tolerance `1e-6` on `dlceN` and 100 iterations for the rigid-tendon helper (L294–300, Quote: `double fvTol = 1e-6;`) and with the equilibrium tolerance during initialisation (L854).

### 6a. Hill's characteristic equation (Hill 1938), for comparison

Source id `hill1938-paper` (Proc R Soc Lond B 126:136–195, doi:10.1098/rspb.1938.0050). `P` is load, `v` shortening velocity, `P0` isometric tension, `a` and `b` constants.

**H-1, H-2.** ASCII: `(P + a)*v = b*(P0 - P)` (1); `(P + a)*(v + b) = (P0 + a)*b = const` (2).

$$(P+a)\,v=b\,(P_0-P)\quad(1)\qquad (P+a)(v+b)=(P_0+a)\,b=\text{const.}\quad(2)$$

Source: Hill 1938, p. 161, Eqs. (1) and (2)
Quote: "It represents a rectangular hyperbola with asymptotes at"
Quote: "where b is a constant defining the absolute rate of energy liberation"

Reported values (frog sartorius):
Source: Hill 1938, p. 160
Quote: "In eleven experiments the mean value of a/P0 was about 0·25"
Source: Hill 1938, p. 161
Quote: "the mean value of b/l was about 0·33/sec."
Source: Hill 1938, Fig. 12 caption, p. 177
Quote: "a/P0 = 0·22, b = 1·03 cm./sec. = 0·27 length/sec."

Dividing (2) by `P0*v0`, where `v0 = b*P0/a` is the velocity at zero load, gives the normalised form `(P/P0 + k)*(v/v0 + k) = k*(1 + k)` with `k = a/P0` (algebra, not quoted). This is the identity satisfied by the shortening branch of T-FV with `k = Af`. OpenSim's default `Af = 0.25` equals Hill's mean `a/P0`; Arm26 uses `0.3`. From Hill's two means, `v0 = (b/l)/(a/P0) = 0.33/0.25 = 1.32` muscle lengths per second at 0 °C (*computed*).

How each formulation relates to the hyperbola:

| Formulation | Force–velocity form | Curvature constant stated by the source |
|---|---|---|
| Thelen (OpenSim) | Hill hyperbola for shortening, a second hyperbola-like branch for lengthening, linear extrapolation outside | `Af`, "force-velocity shape factor", default 0.25 (`Thelen2003Muscle.h` L132–133); the deprecated class calls it "velocity shape factor from Hill's equation" (`Thelen2003Muscle_Deprecated.cpp` L289) |
| Millard | quintic Bézier fitted to data; no hyperbola | none; isometric slope 5 and near-vmax slopes instead (`millard2013.md` section 7) |
| De Groote | `d1*asinh(d2*v + d3) + d4`; no hyperbola | none; four fitted coefficients (`degroote2016.md` section 6) |

## 7. Pennation

Fixed-width parallelogram model, shared with the Millard muscle.

**T-PEN.** ASCII:

```
h      = lopt * sin(alpha0)                       # constant fibre "height"
lmin   = h / sin(maximum_pennation_angle)         if maximum_pennation_angle > SimTK::SignificantReal
lmin   = 0.01 * lopt                              otherwise
phi    = 0                                        if alpha0 <= SimTK::Eps
phi    = asin(h/lce)                              if lce > lmin and h/lce < sin(maximum_pennation_angle)
phi    = maximum_pennation_angle                  otherwise
tl     = ml - lce*cos(phi)
dphi/dt = -(dlce/lce) * tan(phi)                  (0 if alpha0 <= SimTK::Eps)
dtl/dt  = dml - dlce*cos(phi) + lce*sin(phi)*dphi/dt
```

$$h=l_o^M\sin\alpha_o,\qquad \phi=\arcsin\!\frac{h}{l^{CE}},\qquad l^T=l^{MT}-l^{CE}\cos\phi,\qquad \dot\phi=-\frac{\dot l^{CE}}{l^{CE}}\tan\phi$$

Source: `OpenSim/Actuators/MuscleFixedWidthPennationModel.cpp` L107–120
Quote: `m_parallelogramHeight = get_optimal_fiber_length()` / `* sin(get_pennation_angle_at_optimal());`
Quote: `m_minimumFiberLength = m_parallelogramHeight / m_maximumSinPennation;`
Quote: `m_minimumFiberLength = get_optimal_fiber_length()*0.01;`
Source: same file L126–143
Quote: `double sin_phi = m_parallelogramHeight/fiberLength;`
Source: same file L145–149
Quote: `return muscleLength - fiberLength*cosPennationAngle;`
Source: same file L160–173
Quote: `dphi = -(fiberVelocity/fiberLength) * tanPennationAngle;`
Source: same file L175–185
Quote: `return muscleVelocity - fiberVelocity*cosPennationAngle` / `+ fiberLength*sinPennationAngle*pennationAngularVelocity;`

Fibre length from muscle–tendon and tendon length (used for initial guesses): `lce = sqrt(h^2 + (ml - tl)^2)` if `ml - tl >= lmin*cos(maximum_pennation_angle)`, else `lmin` (L332–345). Fibre velocity from muscle and tendon velocity: `dlce = (dml - dtl)*cos(phi)` (L347–356, Quote: `return (muscleVelocity-tendonVelocity)*cosPennationAngle;`).

The fibre length used everywhere is `max(lmin, lce_state)` (`OpenSim/Actuators/Thelen2003Muscle.cpp` L389–390, Quote: `mli.fiberLength  = getPennationModel().clampFiberLength(`).

## 8. Fibre–tendon equilibrium and state equations

States: activation `a` and fibre length `lce`.

**T-EQ (equilibrium equation).** ASCII: `( a*fal(lceN)*fv + fpe(lceN) )*cos(phi) - fse(tlN) = 0` (in units of `Fiso`).

$$\big(a\,f_{AL}(\tilde l^{CE})\,f_V(\dot{\tilde l}^{CE})+f_{PE}(\tilde l^{CE})\big)\cos\phi-f_{SE}(\tilde l^{T})=0$$

Source: `OpenSim/Actuators/Thelen2003Muscle.h` L51–54
Quote: `\f[ (a(t) f_{AL}(l_{CE}) f_{V}(\dot{l}_{CE})`
Source (as coded for the error function): `OpenSim/Actuators/Thelen2003Muscle.cpp` L798–803
Quote: `Fm = (ma*fal*fv + fpe)*fiso;`
Quote: `ferr = FmAT - Ft;`

Note the sign printed in the header comment (`- f_{PE}`) differs from the code, which adds `fpe` (L799 and L993, Quote: `double Fm = (ma*fal*fv + fpe)*fiso;`). The code is taken as correct.

**T-ODE (fibre-length state equation).** ASCII:

```
ac      = clamp(a_min, a, 1)
lce     = max(lmin, lce_state);  phi = phi(lce);  tl = ml - lce*cos(phi)
fse     = fse(tl/tsl);  fal = fal(lce/lopt);  fpe = fpe(lce/lopt)
afalfv  = fse/cos(phi) - fpe
fv      = afalfv/(ac*fal)
dlceN   = T-FV(ac, fal, afalfv)
dlce/dt = dlceN * Vmax * lopt
if lce_state <= lmin and dlceN <= 0:  dlce/dt = 0, fv = 1, dphi/dt = 0, dtl/dt = dml     # clamp
tendon force applied to the skeleton = fse * Fiso
```

$$\dot l^{CE}=V_{max}\,l_o^M\;\tilde v^{CE}\!\Big(\bar a,\;f_{AL},\;\frac{f_{SE}(\tilde l^T)}{\cos\phi}-f_{PE}(\tilde l^{CE})\Big)$$

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L502–511
Quote: `double afalfv = ((fse/cosphi)-fpe); //we can do this without fear of`
Quote: `double fv     = afalfv/(a*fal);`
Quote: `double dlceN  = calcdlceN(a,fal,afalfv);`
Quote: `double dlce   = dlceN*getMaxContractionVelocity()*optFiberLen;`
Source (clamp): same file L523–532 and L679–693
Quote: `<= getMinimumFiberLength())` / `&& dlceN <= 0){`
Source (force output): same file L634
Quote: `mdi.tendonForce                  = fse*fiso;`

**T-INIT (initial equilibrium, `computeInitialFiberEquilibrium`).** Newton iteration on fibre length of `ferr = (a*fal*fv + fpe)*Fiso*cos(phi) - fse*Fiso`, starting from `tl = 1.01*tsl`, tolerance `max(1e-8*Fiso, 10*SimTK::SignificantReal)` newtons, at most 20 iterations, step halved while the error does not decrease. The muscle–tendon velocity is shared between tendon and fibre in proportion to their linearised stiffnesses: `dtl = dFmAT_dlceAT/(dFmAT_dlceAT + dFt_d_tl) * dml` when the sum is non-zero and `tl > tsl`, else `dtl = dml`; then `dlce = (dml - dtl)*cos(phi)` and `fv = T-FV-INV(a, fal, dlce/(Vmax*lopt))`. With `dml = 0` this reduces to the static equation with `fv = 1`.

Source: `OpenSim/Actuators/Thelen2003Muscle.cpp` L338–341
Quote: `const double tol = max( 1e-8*getMaxIsometricForce(),` / `SimTK::SignificantReal * 10 );`
Quote: `int maxIter = 20;  //Should this be user settable?`
Source: same file L741
Quote: `double tl  = getTendonSlackLength()*1.01;`
Source: same file L839–854
Quote: `dtl = (dFmAT_dlceAT / (dFmAT_dlceAT + dFt_d_tl)) * dml;`
Quote: `fv = calcfvInv(ma, fal, dlceN, aSolTolerance, 100);`

`ActivationFiberLengthMuscle` does not implement the `ignore_tendon_compliance` or `ignore_activation_dynamics` flags; setting either throws (`OpenSim/Simulation/Model/ActivationFiberLengthMuscle.cpp` L72–80, Quote: `string errMsg = className + "::ignore_tendon_compliance" + suffix;`).

**Damping.** `Thelen2003Muscle` has no damping term and no damping property (property list, `OpenSim/Actuators/Thelen2003Muscle.h` L120–151). The deprecated class does (section 9).

## 9. `Thelen2003Muscle_Deprecated` (the pre-rewrite implementation, still at tag 4.6)

Recorded because its defaults are the values Arm26 uses and because it shows the rounded constants the current class replaced. The current class comment describes it as wrong: `OpenSim/Actuators/Thelen2003Muscle.h` L47–49, Quote: `Thelen 2003.\ This a complete rewrite of a previous implementation (present in` / `OpenSim 2.4 and earlier) contained numerous errors.`

Defaults. Source: `OpenSim/Actuators/Thelen2003Muscle_Deprecated.cpp` L70–83
Quote: `constructProperty_activation_time_constant(0.01);`
Quote: `constructProperty_deactivation_time_constant(0.04);`
Quote: `constructProperty_Vmax(10.0);`
Quote: `constructProperty_Vmax0(5.0);`
Quote: `constructProperty_FmaxTendonStrain(0.033);`
Quote: `constructProperty_FmaxMuscleStrain(0.6);`
Quote: `constructProperty_KshapeActive(0.5);`
Quote: `constructProperty_KshapePassive(4.0);`
Quote: `constructProperty_damping(0.05);`
Quote: `constructProperty_Af(0.3);`
Quote: `constructProperty_Flen(1.8);`

Property meanings. Source: `OpenSim/Actuators/Thelen2003Muscle_Deprecated.h` L60–63
Quote: `"maximum contraction velocity at full activation in fiber lengths/second");`
Quote: `"maximum contraction velocity at low activation in fiber lengths/second");`

Equations as coded:

- Activation: `da/dt = (u - a)/t_act` if `u >= a`, else `(u - a)/t_deact` (no activation-dependent time constant, no lower bound). Source: `.cpp` L124–128, Quote: `activationDeriv = (excitation - activation) / getActivationTimeConstant();`
- Activation-scaled maximum velocity: `Vmax_eff = Vmax0 + a*(Vmax - Vmax0)` for `a < 1`. Source: `.cpp` L117–121, Quote: `Vmax = getVmax0() + activation*(Vmax-getVmax0());`
- Tendon: `ToeStrain = 0.609*e0`, `ToeForce = 0.333333`, `KToe = 3`, `klin = 1.712/e0`; same piecewise form as T-FSE; then `+ 0.001*(1 + strain)` is added. Source: `.cpp` L204–218, Quote: `double ToeStrain = 0.609*getFmaxTendonStrain();` / `double klin = 1.712/getFmaxTendonStrain();` / `tendon_force+=0.001*(1.+tendon_strain);`
- Passive: `exp(kpe*(l-1)/e0)/exp(kpe)` for `l <= 1 + e0` (non-zero at all lengths, no `-1` terms), linear continuation with the end slope above `1 + e0`. Source: `.cpp` L250–255, Quote: `passive_force = (exp(getKshapePassive()*(aNormFiberLength-1.0)/getFmaxMuscleStrain())) / (exp(getKshapePassive()));`
- Active: same Gaussian as T-FAL. Source: `.cpp` L274–275.
- Force–velocity with damping: `v = (Fv - Fa)/(b + damping)` with `b = Fa + Fv/Af` (shortening) or `b = (2 + 2/Af)*(Fa*Flen - Fv)/(Flen - 1)` (lengthening, up to `0.95*Fa*Flen`), linear extrapolation outside by finite difference with `epsilon = 1e-6`. Source: `.cpp` L297–342, Quote: `norm_fiber_velocity = (Fv-Fa)/(b+getDamping());`
- Pennation: `asin(lopt*sin(alpha0)/lce)`, limited to `[0, pi/2]`. Source: `OpenSim/Simulation/Model/ActivationFiberLengthMuscle_Deprecated.cpp` L462–478.

## 10. Differences from the paper that OpenSim documents

All from the class comment, `OpenSim/Actuators/Thelen2003Muscle.h` L79–103, where items "marked with a *" are the modifications.

1. Activation dynamics approach a minimum activation greater than zero.
   Quote: `-# *\f$ a(t) \rightarrow a_{min} > 0 \f$ : A modified activation dynamic`
2. The force–velocity curve is linearly extrapolated below zero force and above `0.95*Flen`, which makes it invertible.
   Quote: `modified so that \f$ V^M \f$ is linearly extrapolated when \f$ F^M < 0\f$`
   Quote: `velocity curve invertible. The original force velocity curve as published`
3. A unilateral constraint on fibre length was added.
   Quote: `-# A unilateral constraint has been implemented to prevent the fiber from`
4. The pennation singularity at 90 degrees remains.
   Quote: `without changing the first equation, and still exists in the present`
5. Tendon toe constants are computed exactly instead of using the paper's rounded `0.609` (section 5).
6. Two defaults carry comments recording earlier values: `FmaxTendonStrain` "was 0.033", `Flen` "was 1.8" (section 1). The source does not say whether the earlier values are the paper's.

## 11. Places where OpenSim's documentation and code disagree (found while transcribing)

| # | Documentation says | Code does | Evidence |
|---|---|---|---|
| 1 | Fibre is kept above `0.01*optimal fiber length` (`Thelen2003Muscle.h` L97–100) | Minimum fibre length is `h/sin(maximum_pennation_angle)`, which is 0 for an unpennated muscle with the default maximum pennation angle; `0.01*lopt` applies only if `maximum_pennation_angle` is zero | `MuscleFixedWidthPennationModel.cpp` L114–118; the 4.6 binary returns `getMinimumFiberLength() = 0.0` for `alpha0 = 0` (see `crosscheck_opensim_output.txt`) |
| 2 | Lower bound applied "to both activation and excitation" (`MuscleFirstOrderActivationDynamicModel.h` L39–41) | Only activation is clamped in `calcDerivative`; excitation is bounded only through the actuator's `min_control` property, which the muscle does not enforce itself | `MuscleFirstOrderActivationDynamicModel.cpp` L80; `Actuator.cpp` L192–195 |
| 3 | Equilibrium equation printed with `- f_PE` (`Thelen2003Muscle.h` L53–54) | `Fm = (ma*fal*fv + fpe)*fiso` | `Thelen2003Muscle.cpp` L799, L993 |
| 4 | Pennation model default `optimalFiberLength ....... 0.1` (`MuscleFixedWidthPennationModel.h` L63) | `constructProperty_optimal_fiber_length(1.0)` | `MuscleFixedWidthPennationModel.cpp` L40 (overridden by the muscle, so harmless) |
| 5 | – | Fibre potential energy passes a length in metres to a function written for normalised length: `mpei.fiberPotentialEnergy = calcfpefisoPE(mli.fiberLength);` against `calcfpefisoPE(double lceN)` | `Thelen2003Muscle.cpp` L426 and L1468. Affects reported potential energy only, not force |

## 12. What the source states about typical values

| Quantity | Statement | Source |
|---|---|---|
| Activation time constant | default 0.015 s in `Thelen2003Muscle`; "A typical value is 0.010 s (10 ms)" in the activation model; 0.01 s in the deprecated class and in Arm26 | sections 1, 2, 9 |
| Deactivation time constant | default 0.050 s in `Thelen2003Muscle`; "A typical value is 0.040 s (40 ms)"; 0.04 s deprecated/Arm26 | sections 1, 2, 9 |
| Maximum shortening velocity | 10 optimal fibre lengths/s (base default and Arm26); deprecated class: 10 at full activation, 5 at low activation | sections 1, 9 |
| Tendon strain at maximum isometric force | 0.04 (comment "was 0.033"); 0.033 deprecated/Arm26 | sections 1, 9 |
| Minimum activation | 0.01 default; "typically set to between 0.01 and 0.1" | sections 1, 2 |

No range is given by the source for any of these beyond the statements quoted.

## 13. Checkpoints

`checkpoints.csv`, `formulation = thelen2003`. Variants `opensim_default` and `arm26` use the two parameter sets of section 1. Curves: `activation_dynamics`, `active_force_length`, `passive_force_length`, `tendon_force_length`, `force_velocity_forward` (T-FV), `force_velocity_inverse` (T-FV-INV converged to 1e-14), `pennation_angle`, `pennation_cos`, and static equilibrium of a unit muscle (`Fiso = lopt = tsl = 1`, zero muscle–tendon velocity, so `fv = 1`). All values are computed from this transcription.

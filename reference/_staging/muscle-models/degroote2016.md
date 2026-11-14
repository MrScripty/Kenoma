# De Groote 2016 muscle, paper and OpenSim `DeGrooteFregly2016Muscle`

**Paper:** De Groote F, Kinney AL, Rao AV, Fregly BJ. Evaluation of direct collocation optimal control problem formulations for solving the muscle redundancy problem. Ann Biomed Eng 44(10):2922–2936, 2016, doi:10.1007/s10439-016-1591-9 (CC BY 4.0). Source id `degroote2016-paper` (main text, PMC5043004 XML) and `degroote2016-supplement` (Online Supplement PDF, equations S1–S31 and Table 1).
**Code:** opensim-core at tag `4.6` (commit `52094cc61c3e795552c658e34a73d083f4662c6b`), source id `opensim-core-4.6`, files `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` and `.cpp`. Raw URL `https://raw.githubusercontent.com/opensim-org/opensim-core/4.6/<path>`.

`Source:` gives a paper equation/table or a file and line range at tag 4.6. `Quote:` is verbatim. Paper equations were transcribed from the article XML (main text) and from the rendered supplement pages.

Values marked *computed* were evaluated with `compute_checkpoints.py`; they are not quoted from a source.

## Symbols

| Paper | ASCII | Meaning |
|---|---|---|
| $a$, $e$ | `a`, `e` | activation, excitation |
| $\tau_a$, $\tau_d$, $b$ | `t_act`, `t_deact`, `b` | activation and deactivation time constants (s), tanh smoothing |
| $\tilde l_M=l_M/l_M^0$ | `lMn` | normalised fibre length |
| $\tilde l_T=l_T/l_T^s$ | `lTn` | normalised tendon length |
| $\tilde v_M=v_M/v_M^{max}$ | `vMn` | normalised fibre velocity (positive lengthening) |
| $\tilde F_T=F_T/F_M^0$ | `FTn` | normalised tendon force |
| $\alpha$, $\alpha_0$ | `alpha`, `alpha0` | pennation angle, pennation at optimal fibre length |
| $f_{act}, f_{pas}, f_v, f_t$ | `fact`, `fpas`, `fv`, `ft` | active force–length, passive force–length, force–velocity, tendon force–length characteristics |

## 1. Equations in the paper

**D-1, D-2, activation dynamics.** ASCII:

```
f     = 0.5*tanh( b*(e - a) )                                                      (1)
da/dt = [ (f + 0.5)/( t_act*(0.5 + 1.5*a) ) + (0.5 + 1.5*a)/t_deact*(-f + 0.5) ]*(e - a)   (2)
t_act = 0.015 s,  t_deact = 0.060 s,  b = 0.1
```

$$f=0.5\tanh\big(b(e-a)\big)\quad(1)\qquad
\frac{da}{dt}=\left[\frac{1}{\tau_a(0.5+1.5a)}(f+0.5)+\frac{0.5+1.5a}{\tau_d}(-f+0.5)\right](e-a)\quad(2)$$

Source: paper, section "Musculoskeletal Model", Eqs. (1)–(2)
Quote: "using a tanh function to smoothly transition between activation and deactivation"
Quote: "= 0.015 s is the activation time constant"
Quote: "= 0.060 s is the deactivation time constant, and b = 0.1 is a parameter determining transition smoothness"

**D-3 to D-7, Hill model and geometry.** ASCII:

```
FT = F0*ft(lTn)                                   (3)
FM = F0*[ a*fact(lMn)*fv(vMn) + fpas(lMn) ]       (4)
lMT = lT + lM*cos(alpha)                          (5)
lM*sin(alpha) = lM0*sin(alpha0)                   (6)
FT = FM*cos(alpha)                                (7)
```

$$F_T=F_M^0 f_t(\tilde l_T)\ (3)\qquad F_M=F_M^0\big[a f_{act}(\tilde l_M) f_v(\tilde v_M)+f_{pas}(\tilde l_M)\big]\ (4)$$
$$l_{MT}=l_T+l_M\cos\alpha\ (5)\qquad l_M\sin\alpha=l_M^0\sin\alpha_0\ (6)\qquad F_T=F_M\cos\alpha\ (7)$$

Source: paper, section "Musculoskeletal Model", Eqs. (3)–(7)
Quote: "Tendon was modeled by a nonlinear spring"
Quote: "Muscle was modeled by a contractile element in parallel with a passive element"
Quote: "The interaction between muscle and tendon was described by"

Equation (7) is the fibre–tendon equilibrium. There is no damping term in the paper.

**D-S1, tendon force–length.** ASCII: `ft(lTn) = c1*exp( kT*(lTn - c2) ) - c3`

$$f_t(\tilde l_T)=c_1\exp\big[k_T(\tilde l_T-c_2)\big]-c_3\quad(S1)$$

Source: supplement Sec. 1, Eq. (S1), p. 1
Quote: "normalized tendon length, kT = 35 tendon stiffness at 4% strain, and coefficients"

**D-S2, active force–length (as printed).** ASCII: `fact(lMn) = sum_{i=1..3} b1i*exp( -0.5*(lMn - b2i)^2 / (b3i + b4i*lMn) )`

$$f_{act}(\tilde l_M)=\sum_{i=1}^{3}b_{1i}\exp\!\left[\frac{-0.5(\tilde l_M-b_{2i})^2}{b_{3i}+b_{4i}\tilde l_M}\right]\quad(S2)$$

Source: supplement Sec. 1, Eq. (S2), p. 1
Quote: "is described by the sum of three" / "Gaussian functions"

The denominator is not squared in the supplement. OpenSim squares it and states that the supplement has a typo (section 3, D-C2). In `b_{ji}` the first index is the parameter (1–4) and the second the Gaussian (1–3).

**D-S3, passive force–length.** ASCII: `fpas(lMn) = ( exp( kpe*(lMn - 1)/e0 ) - 1 ) / ( exp(kpe) - 1 )`

$$f_{pas}(\tilde l_M)=\frac{\exp\!\big(k_{pe}(\tilde l_M-1)/e_0\big)-1}{\exp(k_{pe})-1}\quad(S3)$$

Source: supplement Sec. 1, Eq. (S3), p. 1
Quote: "is described as in OpenSim’s Thelen2003Muscle by an" / "exponential function"

**D-S4, force–velocity.** ASCII: `fv(vMn) = d1*log( (d2*vMn + d3) + sqrt( (d2*vMn + d3)^2 + 1 ) ) + d4` (natural logarithm; equivalently `d1*asinh(d2*vMn + d3) + d4`)

$$f_v(\tilde v_M)=d_1\log\!\Big[(d_2\tilde v_M+d_3)+\sqrt{(d_2\tilde v_M+d_3)^2+1}\Big]+d_4\quad(S4)$$

Source: supplement Sec. 1, Eq. (S4), p. 1
Quote: "is described by a logarithmic function"

**Coefficients, supplement Table 1** ("Parameters of the Hill model characteristics", p. 2):

| Curve | Symbol | Value |
|---|---|---|
| Tendon force–length | `kT` | 35 |
|  | `c1` | 0.200 |
|  | `c2` | 0.995 |
|  | `c3` | 0.250 |
| Active muscle force–length | `b11` | 0.815 |
|  | `b21` | 1.055 |
|  | `b31` | 0.162 |
|  | `b41` | 0.063 |
|  | `b12` | 0.433 |
|  | `b22` | 0.717 |
|  | `b32` | −0.030 |
|  | `b42` | 0.200 |
|  | `b13` | 0.100 |
|  | `b23` | 1.000 |
|  | `b33` | 0.354 |
|  | `b43` | 0.000 |
| Passive muscle force–length | `kpe` | 4.0 |
|  | `e0` | 0.6 |
| Muscle force–velocity | `d1` | −0.318 |
|  | `d2` | −8.149 |
|  | `d3` | −0.374 |
|  | `d4` | 0.886 |

Quote (supplement p. 1): "Numerical values for all" / "coefficients are reported in Table 1."

**Contraction dynamics, supplement Sec. 2.** Four formulations: state = normalised tendon force (1, 3) or normalised fibre length (2, 4); explicit differential equation (1, 2) or an added control plus the Hill model as an implicit path constraint (3, 4). The relations used:

```
lTn  = (1/kT)*log( (FTn + c3)/c1 ) + c2                     (S7)   inverse of S1
dFTn/dt = c1*kT*exp( kT*(lTn - c2) ) * dlTn/dt              (S6)
vMT  = vT + vM/cos(alpha)                                   (S11)
vMn  = (1/d2)*sinh( (FMv - d4)/d1 )                         (S13)  as printed
FMv  = ( FMn - fpas(lMn) )/( a*fact(lMn) )                  (S14)
lM   = sqrt( (lM0*sin(alpha0))^2 + (lMT - lT)^2 )           (S17)
cos(alpha) = (lMT - lT)/lM                                  (S18)
FM   = FT/cos(alpha)                                        (S19)
dlMn/dt = (vMmax/lM0)*vMn                                   (S21)
```

$$\tilde l_T=\frac{1}{k_T}\log\!\Big[\frac{1}{c_1}(\tilde F_T+c_3)\Big]+c_2\ (S7)\qquad v_{MT}=v_T+\frac{v_M}{\cos\alpha}\ (S11)\qquad \tilde v_M=\frac{1}{d_2}\sinh\!\Big[\frac{1}{d_1}(\tilde F^v_M-d_4)\Big]\ (S13)$$

Source: supplement Sec. 2, Eqs. (S5)–(S31), pp. 3–6
Quote: "In formulation 1, contraction dynamics is imposed using normalized tendon force"

Two errors in the supplement, found by comparing with the main text and with S4:

- (S13) is not the inverse of (S4): the `- d3` is missing. The inverse of S4 is `vMn = ( sinh( (FMv - d4)/d1 ) - d3 )/d2`. *Computed* with Table 1 values at `FMv = 1`: S13 as printed gives `0.0449`, the true inverse gives `-0.00095`.
- (S26) and (S31) print `a*fact*fv - fpas`; the main text Eq. (4) has `+ fpas`.

## 2. OpenSim properties and defaults

| Property | Default | Unit | Source (tag 4.6) | Quote |
|---|---|---|---|---|
| `activation_time_constant` | 0.015 | s | `OpenSim/Actuators/DeGrooteFregly2016Muscle.cpp` L72 | `constructProperty_activation_time_constant(0.015);` |
| `deactivation_time_constant` | 0.060 | s | same file L73 | `constructProperty_deactivation_time_constant(0.060);` |
| `default_activation` | 0.5 | – | same file L74 | `constructProperty_default_activation(0.5);` |
| `default_normalized_tendon_force` | 0.5 | – | same file L75 | `constructProperty_default_normalized_tendon_force(0.5);` |
| `active_force_width_scale` | 1.0 | – | same file L76 | `constructProperty_active_force_width_scale(1.0);` |
| `fiber_damping` | 0.0 | – | same file L77 | `constructProperty_fiber_damping(0.0);` |
| `passive_fiber_strain_at_one_norm_force` | 0.6 | – | same file L78 | `constructProperty_passive_fiber_strain_at_one_norm_force(0.6);` |
| `tendon_strain_at_one_norm_force` | 0.049 | – | same file L79 | `constructProperty_tendon_strain_at_one_norm_force(0.049);` |
| `ignore_passive_fiber_force` | false | – | same file L80 | `constructProperty_ignore_passive_fiber_force(false);` |
| `tendon_compliance_dynamics_mode` | "explicit" | – | same file L81 | `constructProperty_tendon_compliance_dynamics_mode("explicit");` |
| `activation_dynamics_smoothing` | 0.1 | – | same file L82 | `constructProperty_activation_dynamics_smoothing(0.1);` |
| `max_contraction_velocity` | 10.0 | optimal fibre lengths / s | `OpenSim/Simulation/Model/Muscle.cpp` L154 | `constructProperty_max_contraction_velocity(10.0);` |

Fixed constants in the class:

| Constant | Value | Source | Quote |
|---|---|---|---|
| `b11` | 0.8150671134243542 | `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L950 | `constexpr static double b11 = 0.8150671134243542;` |
| `b21` | 1.055033428970575 | same file L951 | `constexpr static double b21 = 1.055033428970575;` |
| `b31` | 0.162384573599574 | same file L952 | `constexpr static double b31 = 0.162384573599574;` |
| `b41` | 0.063303448465465 | same file L953 | `constexpr static double b41 = 0.063303448465465;` |
| `b12` | 0.433004984392647 | same file L954 | `constexpr static double b12 = 0.433004984392647;` |
| `b22` | 0.716775413397760 | same file L955 | `constexpr static double b22 = 0.716775413397760;` |
| `b32` | −0.029947116970696 | same file L956 | `constexpr static double b32 = -0.029947116970696;` |
| `b42` | 0.200356847296188 | same file L957 | `constexpr static double b42 = 0.200356847296188;` |
| `b13` | 0.1 | same file L958 | `constexpr static double b13 = 0.1;` |
| `b23` | 1.0 | same file L959 | `constexpr static double b23 = 1.0;` |
| `b33` | 0.353553390593274 | same file L960 | `constexpr static double b33 = 0.353553390593274; // 0.5 * sqrt(0.5)` |
| `b43` | 0.0 | same file L961 | `constexpr static double b43 = 0.0;` |
| `kPE` | 4.0 | same file L966 | `constexpr static double kPE = 4.0;` |
| `c1` | 0.200 | same file L970 | `constexpr static double c1 = 0.200;` |
| `c2` | 1.0 | same file L976 | `constexpr static double c2 = 1.0;` |
| `c3` | 0.200 | same file L979 | `constexpr static double c3 = 0.200;` |
| `d1` | −0.3211346127989808 | same file L989 | `constexpr static double d1 = -0.3211346127989808;` |
| `d2` | −8.149 | same file L990 | `constexpr static double d2 = -8.149;` |
| `d3` | −0.374 | same file L991 | `constexpr static double d3 = -0.374;` |
| `d4` | 0.8825327733249912 | same file L992 | `constexpr static double d4 = 0.8825327733249912;` |
| minimum / maximum normalised fibre length | 0.2 / 1.8 | same file L994–995 | `constexpr static double m_minNormFiberLength = 0.2;` |
| minimum / maximum normalised tendon force | 0.0 / 5.0 | same file L997–998 | `constexpr static double m_maxNormTendonForce = 5.0;` |

Where the code says its constants come from:
Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L947–949
Quote: `// Values are taken from https://simtk.org/projects/optcntrlmuscle` / `// rather than the paper supplement. b11 was modified to ensure that` / `// f(1) = 1.`
Source: same file L983–988
Quote: `// The parameters from the paper supplement are rounded/truncated and cause` / `// the curve to not go through the points (-1, 0) and (0, 1). We solved for`

## 3. Curves as coded

**D-C1, activation dynamics.** Same expression as D-1, D-2 with `b = activation_dynamics_smoothing`:

```
z = 0.5 + 1.5*a
f = 0.5*tanh( b*(e - a) )
da/dt = [ (f + 0.5)/(t_act*z) + (-f + 0.5)*z/t_deact ]*(e - a)
```

$$\dot a=\left[\frac{f+0.5}{\tau_a z}+\frac{(0.5-f)\,z}{\tau_d}\right](e-a),\quad z=0.5+1.5a,\quad f=0.5\tanh\big(b(e-a)\big)$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.cpp` L220–238
Quote: `const SimTK::Real timeConstFactor = 0.5 + 1.5 * activation;`
Quote: `0.5 * tanh(tanhSteepness * (excitation - activation));`
Quote: `tempAct * (f + 0.5) + tempDeact * (-f + 0.5);`
Quote: `const SimTK::Real derivative = timeConst * (excitation - activation);`

Activation is not clamped. On the smoothing constant:
Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L101–104
Quote: `@note The default value for activation_dynamics_smoothing is set to 0.1 to` / `match the originally published model, but a value of 10 is recommended`

*Computed* at `a = 0.5, e = 1`, 15/60 ms: `b = 0.1` gives 18.947578 /s, `b = 10` gives 26.665929 /s; the unsmoothed activation branch `(e − a)/(t_act*(0.5 + 1.5a))` is 26.666667 /s. With `b = 0.1` the two branches are blended almost equally for any `|e − a| <= 1`.

**D-C2, active force–length.** ASCII:

```
x    = (lMn - 1)/active_force_width_scale + 1
fact = sum_{i=1..3} b1i*exp( -0.5*(x - b2i)^2 / (b3i + b4i*x)^2 )
```

$$f_{act}(\tilde l_M)=\sum_{i=1}^{3}b_{1i}\exp\!\left[\frac{-0.5\,(x-b_{2i})^2}{(b_{3i}+b_{4i}x)^2}\right],\qquad x=\frac{\tilde l_M-1}{s}+1$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L414–423 and L896–906
Quote: `const double x = (normFiberLength - 1.0) / scale + 1.0;`
Quote: `return b1 * exp(-0.5 * square(x - b2) / square(b3 + b4 * x));`
Quote: `/// The supplement for De Groote et al., 2016 has a typo:` / `/// the denominator should be squared.`

*Computed* at `lMn = 1` with Table 1 coefficients: S2 as printed gives 1.2516667046073613 (maximum 1.2605 near 0.937); squared denominator gives 0.9993334763221878; the code's coefficients give exactly 1.0. The evidence therefore supports the squared form as the intended curve.

**D-C3, force–velocity and its inverse.** ASCII: `fv = d1*log( (d2*vMn + d3) + sqrt( (d2*vMn + d3)^2 + 1 ) ) + d4`; `vMn = ( sinh( (fv - d4)/d1 ) - d3 )/d2`.

$$f_v=d_1\log\!\Big[(d_2\tilde v_M+d_3)+\sqrt{(d_2\tilde v_M+d_3)^2+1}\Big]+d_4,\qquad \tilde v_M=\frac{\sinh\!\big((f_v-d_4)/d_1\big)-d_3}{d_2}$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L449–466
Quote: `return d1 * log(tempLogArg) + d4;`
Quote: `return (sinh(1.0 / d1 * (forceVelocityMult - d4)) - d3) / d2;`
Quote: `// Groote et al., 2016 has an error (it's missing a "-d3" before`

Stated domain and range (L444–445): `/// Domain: [-1, 1]` / `/// Range: [0, 1.794]`. *Computed:* code values `fv(-1) = 0.0`, `fv(0) = 0.9999999999999999`, `fv(1) = 1.7943429635553223`; Table 1 values `fv(-1) = 0.012081678112282557`, `fv(0) = 1.002320622548512`, `fv(1) = 1.7889099602998804`.

**D-C4, passive force–length.** ASCII:

```
offset = exp( kPE*(lmin - 1)/e0 ),   lmin = 0.2
fpas   = ( exp( kPE*(lMn - 1)/e0 ) - offset ) / ( exp(kPE) - offset )
```

$$f_{pas}(\tilde l_M)=\frac{\exp\!\big(k_{PE}(\tilde l_M-1)/e_0\big)-\exp\!\big(k_{PE}(\tilde l_{min}-1)/e_0\big)}{\exp(k_{PE})-\exp\!\big(k_{PE}(\tilde l_{min}-1)/e_0\big)}$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L479–490
Quote: `exp(kPE * (m_minNormFiberLength - 1.0) / e0);`
Quote: `return (exp(kPE * (normFiberLength - 1.0) / e0) - offset) / denom;`
Quote (L474–476): `/// through y = 0 at x = 1.0 and allows for negative forces. We do not want` / `/// negative forces within the allowed range of fiber lengths, so we` / `/// modified the equation to pass through y = 0 at x = minNormFiberLength.`

*Computed:* code `fpas(1.0) = 0.01822882382007152`, `fpas(0.2) = 0`, `fpas(1.6) = 1`; paper S3 `fpas(1.0) = 0`, `fpas(0.8) = -0.013739333567089413`, `fpas(1.6) = 1`.

**D-C5, tendon force–length.** ASCII:

```
kT = log( (1 + c3)/c1 ) / ( 1 + tendon_strain_at_one_norm_force - c2 )
ft(lTn) = c1*exp( kT*(lTn - c2) ) - c3
lTn(ft) = log( (ft + c3)/c1 )/kT + c2
```

$$k_T=\frac{\ln\big((1+c_3)/c_1\big)}{1+\varepsilon_T-c_2},\qquad f_t(\tilde l_T)=c_1\exp\big[k_T(\tilde l_T-c_2)\big]-c_3$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L529–532, L561–565, L891–894
Quote: `return c1 * exp(getTendonStiffnessParameter() * (normTendonLength - c2)) - c3;`
Quote: `return log((1.0 + c3) / c1) /` / `(1.0 + get_tendon_strain_at_one_norm_force() - c2);`
Quote (L973–975): `// This parameter is 0.995 in De Groote et al., which causes the y-value at` / `// 0 strain to be negative. We use 1.0 so that the y-value at 0 strain is 0`

*Computed:* default `kT = ln(6)/0.049 = 36.566519780164434`, `ft(1) = 0`, `ft(1.049) = 1`. With the paper's Table 1 values `ft(1) = -0.01175075667752834`, `ft = 1` at strain `0.047359470392808856`, and the slope at 4% strain is `33.815191326772`.

**D-C6, fibre force and damping.** ASCII: `FM = F0*( a*fact*fv + fpas + fiber_damping*vMn )`.

$$F_M=F_M^0\big(a f_{act} f_v+f_{pas}+\beta\,\tilde v_M\big)$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L583–605
Quote: `maxIsometricForce * get_fiber_damping() * normFiberVelocity;`

## 4. Pennation, states and equilibrium as coded

**D-C7, geometry.** ASCII:

```
w    = lM0*sin(alpha0)                     # fibre width, constant
lT   = lTs*lTn
lMAT = lMT - lT                            # fibre length along the tendon
lM   = sqrt( lMAT^2 + w^2 )
cos(alpha) = lMAT/lM;   sin(alpha) = w/lM
dalpha/dt  = -vM/lM * ( w/lMAT )
```

$$l_M=\sqrt{(l_{MT}-l_T)^2+(l_M^0\sin\alpha_0)^2},\qquad \cos\alpha=\frac{l_{MT}-l_T}{l_M}$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.cpp` L270–305 and L347–350
Quote: `mli.fiberLengthAlongTendon = muscleTendonLength - mli.tendonLength;`
Quote: `mli.cosPennationAngle = mli.fiberLengthAlongTendon / mli.fiberLength;`

There is no maximum pennation angle and no fibre-length clamp. The fibre-length bounds 0.2 and 1.8 are advisory (`DeGrooteFregly2016Muscle.h` L382–384, Quote: `/// bounds cannot be enforced directly. It is upon the user to ensure the`).

**D-C8, states.** Activation, and (if the tendon is compliant) normalised tendon force `FTn`. Fibre length is not a state.
Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L69–72
Quote: `dynamics use normalized tendon force as the state variable (rather than the`

**D-C9, explicit mode (formulation 1), default.** ASCII:

```
lTn  = lTn(FTn)                          # D-C5 inverse
geometry D-C7
fv   = ( FTn/cos(alpha) - fpas )/( a*fact )
vMn  = fv_inverse(fv)                    # D-C3
vM   = vMn*Vmax*lM0
vT   = vMT - vM/cos(alpha)
dFTn/dt = ( vT/lTs ) * c1*kT*exp( kT*(lTn - c2) )
tendon force = F0*FTn
```

$$\frac{d\tilde F_T}{dt}=\frac{v_T}{l_T^s}\,c_1k_T\exp\big[k_T(\tilde l_T-c_2)\big],\qquad v_T=v_{MT}-\frac{v_M}{\cos\alpha},\qquad \tilde v_M=f_v^{-1}\!\left(\frac{\tilde F_T/\cos\alpha-f_{pas}}{a f_{act}}\right)$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.cpp` L314–327 and L244–253
Quote: `(normFiberForce - mli.fiberPassiveForceLengthMultiplier) /`
Quote: `fvi.fiberVelocity / mli.cosPennationAngle;`
Quote: `calcTendonForceMultiplierDerivative(mli.normTendonLength);`

The damping term is not part of this solve: `fv` is computed from the tendon force without subtracting `fiber_damping*vMn`, while the reported fibre force (D-C6) adds it. With the default `fiber_damping = 0` the two agree.

**D-C10, implicit mode (formulation 3).** `dFTn/dt` is supplied by the solver; `vT = lTs*(dFTn/dt)/( c1*kT*exp(kT*(lTn - c2)) )`, `vM = (vMT - vT)*cos(alpha)`, `fv = fv(vMn)`, and the residual to be driven to zero is

```
residual = FTn - ( a*fact*fv + fpas + fiber_damping*vMn )*cos(alpha)
```

$$r=\tilde F_T-\big(a f_{act} f_v(\tilde v_M)+f_{pas}+\beta\tilde v_M\big)\cos\alpha$$

Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.h` L749–773
Quote: `///     residual = normTendonForce - normFiberForce * cosPennationAngle`
Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.cpp` L329–344
Quote: `fvi.fiberVelocityAlongTendon * mli.cosPennationAngle;`

Implicit mode cannot be time-stepped by OpenSim's own integrator (`DeGrooteFregly2016Muscle.h` L78–81, Quote: `that support implicit dynamics (i.e. Moco) and cannot be used to perform a`).

**D-C11, rigid tendon.** `lTn = 1`, `vT = 0`, `vM = vMT*cos(alpha)`, tendon force `= FM*cos(alpha)` (`.cpp` L277–278, L329–330, L395–397).

**D-C12, initial equilibrium.** Bisection on `FTn` in `[0, 5]` of the D-C10 residual with `dFTn/dt = 0`, tolerance `1e-10`, at most 100 iterations.
Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.cpp` L570–598
Quote: `const SimTK::Real normTendonForceDerivative = 0.0;`
Quote: `m_minNormTendonForce, m_maxNormTendonForce, 1e-10, 100);`

## 5. Where paper and code differ

| # | Paper / supplement | OpenSim 4.6 | Evidence |
|---|---|---|---|
| 1 | S2 denominator `b3i + b4i*lMn` | squared, `(b3i + b4i*x)^2`; code calls the supplement a typo | D-S2, D-C2; *computed* values above |
| 2 | Table 1 coefficients to three decimals | full-precision `b` coefficients, which the code says come from the authors' simtk project; `b11` adjusted so `fact(1) = 1`; `b33 = 0.5*sqrt(0.5) = 0.35355…` (0.354 in Table 1) | section 2 |
| 3 | `d1 = −0.318`, `d4 = 0.886` | `d1 = −0.3211346127989808`, `d4 = 0.8825327733249912`, so that `fv(−1) = 0` and `fv(0) = 1` | section 2, D-C3 |
| 4 | S13 inverse without `− d3` | correct inverse | section 1, D-C3 |
| 5 | Passive curve zero at `lMn = 1`, negative below | shifted to be zero at `lMn = 0.2`; `fpas(1) = 0.0182` | D-S3, D-C4 |
| 6 | Tendon `kT = 35`, `c2 = 0.995`, `c3 = 0.250`: `ft(1) = −0.0118`, unit force at 4.74% strain | `c2 = 1.0`, `c3 = 0.200`, `kT` derived from a strain property, default 0.049 (`kT = 36.57`): `ft(1) = 0` | D-S1, D-C5; header L45–48, Quote: `0.049 (same as in TendonForceLengthCurve) rather than 0.0474.` |
| 7 | S26 and S31 print `− fpas` | `+ fpas` (as in main text Eq. 4) | section 1, D-C6 |
| 8 | No damping | optional `fiber_damping`, default 0 | D-C6 |
| 9 | No width scaling | `active_force_width_scale`, default 1 | D-C2 |
| 10 | Four formulations; fibre-length states in 2 and 4 | only tendon-force state (formulations 1 and 3) | D-C8 |
| 11 | Bounds used in the study: activation 0.01–1, normalised fibre length 0.4–1.6, normalised force 0–3 | no activation clamp; advisory fibre-length bounds 0.2–1.8; tendon-force bounds 0–5 | paper Quote: "Muscle activation was bounded between 0.01 and 1 for all formulations", "normalized muscle fiber lengths were bounded between 0.4 and 1.6"; section 2 |
| 12 | `b = 0.1` | default 0.1, with a note recommending 10 | D-C1 |

One behaviour of the 4.6 code that affects any comparison against it: in `computeStateVariableDerivatives` the two time constants and the smoothing constant are read into function-local `static const` variables, so they are fixed by the first `DeGrooteFregly2016Muscle` evaluated in the process and reused for every other one.
Source: `OpenSim/Actuators/DeGrooteFregly2016Muscle.cpp` L223–225
Quote: `static const double actTimeConst = get_activation_time_constant();`
Quote: `static const double tanhSteepness = get_activation_dynamics_smoothing();`
Observed on the 4.6 binary (`crosscheck_opensim_output.txt`): two muscles with `(b, t_act, t_deact) = (0.1, 0.015, 0.060)` and `(10, 0.010, 0.040)` both return the activation rate of whichever was evaluated first.

## 6. Force–velocity curve and Hill's hyperbola

The curve is the inverse hyperbolic sine of S4, not Hill's hyperbola, and neither the paper nor the code states a value of `a/F0`.
Source: supplement Sec. 1, p. 1
Quote: "is described by a logarithmic function"
*Computed* slope at zero velocity, `d1*d2/sqrt(d3^2 + 1)`: 2.427183621901287 with Table 1 values, 2.4511090333688603 with the code's values.

## 7. What the sources state about typical values

| Quantity | Statement | Source |
|---|---|---|
| Activation / deactivation time constants | 0.015 s and 0.060 s; 5 ms each in the limit test against static optimisation | paper Eqs. (1)–(2); Quote: "activation and deactivation time constants of 5 ms instead of 15 and 60 ms" |
| Smoothing constant | `b = 0.1`; "We investigated the influence of the parameter b defining the smoothness of the transition between activation and deactivation dynamics on the optimal solution and found that it was small" | paper, Musculoskeletal Model and Discussion |
| Maximum fibre velocity | not given numerically; one of five parameters "taken from the OpenSim models" (gait10dof18musc, gait2392, OpenSim 3.2). Code default 10 optimal fibre lengths/s | paper Quote: "Values for these five parameters were taken from the OpenSim models described above."; section 2 |
| Tendon strain at maximum isometric force | not stated as a strain; `kT = 35` "tendon stiffness at 4% strain" (unit force at 4.74% strain, *computed*); raised "from 35 to 1000" for the stiff-tendon limit. Code default 0.049 | supplement Eq. (S1); paper Quote: "determining the steepness of the tendon force length characteristic from 35 to 1000"; section 2 |
| Continuity | "All characteristics are at least second order continuous and the tendon force-length characteristic ft is third order continuous" | supplement Sec. 1, p. 1 |

## 8. Checkpoints

`checkpoints.csv`, `formulation = degroote2016`: `activation_dynamics` (`b = 0.1` and `b = 10`), `active_force_length` (Table 1 as printed, Table 1 with squared denominator, OpenSim 4.6), `force_velocity` (Table 1, OpenSim 4.6), `force_velocity_inverse` (OpenSim 4.6), `passive_force_length` (S3, OpenSim 4.6), `tendon_force_length` (Table 1, OpenSim 4.6 default), and static equilibrium of a unit default muscle. All values are computed from this transcription.

# Millard 2013 muscle, paper and OpenSim `Millard2012EquilibriumMuscle`

**Paper:** Millard M, Uchida T, Seth A, Delp SL. Flexing computational muscle: modeling and simulation of musculotendon dynamics. J Biomech Eng 135(2):021005, 2013, doi:10.1115/1.4023390. Source id `millard2013-paper`. Page numbers below are the PDF's running footer (`021004-N`).
**Code:** opensim-core at tag `4.6` (commit `52094cc61c3e795552c658e34a73d083f4662c6b`), source id `opensim-core-4.6`. Paths are relative to the opensim-core root; raw URL `https://raw.githubusercontent.com/opensim-org/opensim-core/4.6/<path>`.

`Source:` gives a paper equation/section or a file and line range at tag 4.6. `Quote:` is verbatim. For paper equations the quote is the sentence that introduces the equation, because the PDF text layer does not carry the mathematics; the equations were transcribed from the rendered pages.

Values marked *computed* were evaluated with `compute_checkpoints.py`; they are not quoted from a source.

## Symbols

Paper notation on the left, the ASCII name used here and in the code on the right.

| Paper | ASCII | Meaning |
|---|---|---|
| $a$, $u$, $a_{min}$ | `a`, `u`, `a_min` | activation, excitation, minimum activation |
| $\tau_A$, $\tau_D$ | `t_act`, `t_deact` | activation and deactivation time constants (s) |
| $\ell^M$, $\tilde\ell^M=\ell^M/\ell^M_o$ | `lce`, `lceN` | fibre length, normalised fibre length |
| $\ell^T$, $\tilde\ell^T=\ell^T/\ell^T_s$ | `tl`, `tlN` | tendon length, normalised tendon length |
| $\ell^{MT}$, $v^{MT}$ | `ml`, `dml` | muscle–tendon length and velocity |
| $v^M$, $\tilde v^M=v^M/v^M_{max}$ | `dlce`, `dlceN` | fibre velocity (positive lengthening), normalised by `Vmax*lopt` |
| $\alpha$, $\alpha_o$, $h$ | `phi`, `alpha0`, `h` | pennation angle, pennation at optimal length, fibre height |
| $f^M_o$ | `Fiso` | maximum isometric force |
| $\mathbf f^L,\mathbf f^{PE},\mathbf f^V,\mathbf f^T$ | `fal`, `fpe`, `fv`, `fse` | active force–length, passive force–length, force–velocity, tendon force–length curves |
| $\beta$ | `beta` | fibre damping coefficient |

## 1. Model equations in the paper

**M-1 to M-3, activation dynamics.** ASCII:

```
a_hat = (a - a_min)/(1 - a_min)                    (1)
da/dt = (u - a_hat)/tau                            (2)
tau   = t_act*(0.5 + 1.5*a_hat)     if u > a_hat   (3)
tau   = t_deact/(0.5 + 1.5*a_hat)   otherwise
```

$$\hat a=\frac{a-a_{min}}{1-a_{min}}\quad(1)\qquad \dot a=\frac{u-\hat a}{\tau}\quad(2)\qquad
\tau=\begin{cases}\tau_A(0.5+1.5\hat a) & u>\hat a\\[2pt] \dfrac{\tau_D}{0.5+1.5\hat a} & \text{otherwise}\end{cases}\quad(3)$$

Source: paper Sec. 2.1, Eqs. (1)–(3), p. 021004-2
Quote: "the activation and deactivation time constants, which are set to 10 ms and 40 ms by default [39]"
Quote: "We have modified the conventional activation state equation [23] so that activation smoothly approaches an adjustable lower bound"

**M-4, fibre force.** ASCII: `fM = Fiso*( a*fal(lceN)*fv(dlceN) + fpe(lceN) )`

$$f^M=f^M_o\big(a\,\mathbf f^L(\tilde\ell^M)\,\mathbf f^V(\tilde v^M)+\mathbf f^{PE}(\tilde\ell^M)\big)\quad(4)$$

Source: paper Sec. 2.2, Eq. (4), p. 021004-2
Quote: "where a is the muscle activation, which ranges from"

**M-5, equilibrium.** ASCII: `Fiso*( a*fal*fv + fpe )*cos(phi) - Fiso*fse(tlN) = 0`

$$f^M_o\big(a\,\mathbf f^L(\tilde\ell^M)\,\mathbf f^V(\tilde v^M)+\mathbf f^{PE}(\tilde\ell^M)\big)\cos\alpha-f^M_o\,\mathbf f^T(\tilde\ell^T)=0\quad(5)$$

Source: paper Sec. 2.2, Eq. (5), p. 021004-2
Quote: "the muscle and tendon forces must be in equilibrium"

**M-6, fibre velocity of the equilibrium model.** ASCII: `dlceN = fv_inverse( ( fse(tlN)/cos(phi) - fpe(lceN) ) / ( a*fal(lceN) ) )`

$$\tilde v^M=\mathbf f^V_{inv}\!\left(\frac{\mathbf f^T(\tilde\ell^T)/\cos\alpha-\mathbf f^{PE}(\tilde\ell^M)}{a\,\mathbf f^L(\tilde\ell^M)}\right)\quad(6)$$

Source: paper Sec. 2.2, Eq. (6), p. 021004-3
Quote: "Although Eq. (5) is devoid of numerical singularities, Eq. (6) has four"

**M-7, lower bound on fibre length.** ASCII: `dlceN = 0 if lceN <= lceN_min and dlceN* < 0; otherwise dlceN*` where `dlceN*` is the candidate from M-6 (or M-8).

$$\tilde v^M=\begin{cases}0 & \tilde\ell^M\le\tilde\ell^M_{min}\ \text{and}\ \tilde v^{M*}<0\\ \tilde v^{M*} & \text{otherwise}\end{cases}\quad(7)$$

Source: paper Sec. 2.2, Eq. (7), p. 021004-3
Quote: "We use a unilateral constraint on muscle length to prevent the muscle from becoming unrealistically short"
Quote: "We use a maximum pennation angle of 84.26 deg because higher pennation angles increase simulation time without improving accuracy."

The minimum length is "the greater of the minimum active muscle length (defined by the active-force–length curve) and the length of the muscle when it is pennated by 84.26 deg (arccos(0.1))" (same paragraph).

**M-8, damped equilibrium.** ASCII: `Fiso*( a*fal*fv(dlceN) + fpe + beta*dlceN )*cos(phi) - Fiso*fse(tlN) = 0`, solved for `dlceN`.

$$f^M_o\big(a\,\mathbf f^L(\tilde\ell^M)\,\mathbf f^V(\tilde v^M)+\mathbf f^{PE}(\tilde\ell^M)+\beta\tilde v^M\big)\cos\alpha-f^M_o\,\mathbf f^T(\tilde\ell^T)=0\quad(8)$$

Source: paper Sec. 2.3, Eq. (8), p. 021004-4
Quote: "results in the following damped equilibrium equation"
Quote: "that reduces simulation time without generating large damping forces"

The default is $\beta = 0.1$, i.e. a damping force of $0.1 f^M_o$ at $v^M_{max}$ (same paragraph, read from the rendered page).

**M-9 to M-13, kinematics (fixed-height parallelogram).** ASCII:

```
ml  = tl + lce*cos(phi)                                  (9)
dml = dtl + dlce*cos(phi) - lce*(dphi/dt)*sin(phi)       (10)
lce*sin(phi) = h                                         (11)
h = lopt*sin(alpha0)                                     (12)
dphi/dt = -( dlce*sin(phi) )/( lce*cos(phi) )            (13)
```

$$\ell^{MT}=\ell^T+\ell^M\cos\alpha\ (9)\quad v^{MT}=v^T+v^M\cos\alpha-\ell^M\dot\alpha\sin\alpha\ (10)\quad \ell^M\sin\alpha=h\ (11)\quad h=\ell^M_o\sin\alpha_o\ (12)\quad \dot\alpha=-\frac{v^M\sin\alpha}{\ell^M\cos\alpha}\ (13)$$

Source: paper Sec. 2.4, Eqs. (9)–(13), p. 021004-4
Quote: "are coupled by the fixed-height-parallelogram pennation model"

**M-14, M-15, rigid-tendon force.** ASCII: `fM* = Fiso*( a*fal*fv + fpe + beta*dlceN )*cos(phi)`; `fM = fM* if fM* > 0 else 0`.

$$f^{M*}=f^M_o\big(a\,\mathbf f^L\mathbf f^V+\mathbf f^{PE}+\beta\tilde v^M\big)\cos\alpha\ (14)\qquad f^M=\begin{cases}f^{M*}&f^{M*}>0\\0&\text{otherwise}\end{cases}\ (15)$$

Source: paper Sec. 2.4, Eqs. (14)–(15), p. 021004-4
Quote: "Since a muscle can generate only tensile force, we constrain Eq. (14) to remain positive"

**M-A1 to M-A8, initialisation (Appendix).** ASCII:

```
lS = lce*cos(phi)                                           (A1)
fS = fM*cos(phi)                                            (A2)
fS - fT = 0                                                 (A3)
ml = lS + tl                                                (A4)
(dfS/dlS)*vS - (dfT/dtl)*(dml - vS) = 0                     (A6)
vS* = (dfT/dtl) / (dfS/dlS + dfT/dtl) * dml                 (A7)
vS  = 0   if |dfS/dlS + dfT/dtl| < eps  or  tlN < 1.0       (A8)
vS  = vS* otherwise
```

$$v^{S*}=\frac{\partial f^T/\partial\ell^T}{\partial f^S/\partial\ell^S+\partial f^T/\partial\ell^T}\,v^{MT}\ (A7)\qquad
v^S=\begin{cases}0 & \left|\dfrac{\partial f^S}{\partial\ell^S}+\dfrac{\partial f^T}{\partial\ell^T}\right|<\epsilon\ \text{or}\ \tilde\ell^T<1.0\\[4pt] v^{S*} & \text{otherwise}\end{cases}\ (A8)$$

Source: paper Appendix, Eqs. (A1)–(A8), pp. 021004-9 and 021004-10
Quote: "The velocity of the musculotendon actuator is divided between the muscle and tendon in proportion to the linearized compliance of each element."

**Curves in the paper.** The paper gives no formula or parameter table for the four curves. It states their representation and the data they were fitted to.

Source: paper Sec. 2.2, p. 021004-3
Quote: "We used quintic Bézier splines [47] to represent the force development curves"
Quote: "the tendon strain developed at one normalized force can be adjusted by changing a single parameter, which proportionally scales the entire tendon-force–length curve along the horizontal axis"

The paper does not give a number for the default tendon strain at one normalised force; Fig. 3(b) shows the default curve on an axis from 1 to 1.05. The number is in the code (section 3).

## 2. Muscle-level properties and defaults in OpenSim

| Property | Default | Unit | Source (tag 4.6) | Quote |
|---|---|---|---|---|
| `fiber_damping` | 0.1 | – | `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L257 | `constructProperty_fiber_damping(0.1); //damped model used by default` |
| `default_activation` | 0.05 | – | same file L258 | `constructProperty_default_activation(0.05);` |
| `activation_time_constant` | 0.010 | s | same file L261 | `constructProperty_activation_time_constant(0.010);` |
| `deactivation_time_constant` | 0.040 | s | same file L262 | `constructProperty_deactivation_time_constant(0.040);` |
| `minimum_activation` | 0.01 | – | same file L263 | `constructProperty_minimum_activation(0.01);` |
| `maximum_pennation_angle` | acos(0.1) = 1.4706289056333368 rad | rad | same file L265 | `constructProperty_maximum_pennation_angle(acos(0.1));` |
| damping threshold | 0.001 | – | same file L33 | `const double MIN_NONZERO_DAMPING_COEFFICIENT = 0.001;` |
| `max_contraction_velocity` | 10.0 | optimal fibre lengths / s | `OpenSim/Simulation/Model/Muscle.cpp` L154 | `constructProperty_max_contraction_velocity(10.0);` |
| `ignore_tendon_compliance` | false | – | same file L155 | `constructProperty_ignore_tendon_compliance(false);` |
| `ignore_activation_dynamics` | false | – | same file L156 | `constructProperty_ignore_activation_dynamics(false);` |

A damping coefficient below 0.001 is set to zero and selects the undamped model.
Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L279–285
Quote: `if (get_fiber_damping() < MIN_NONZERO_DAMPING_COEFFICIENT) {`

Parameters the muscle rewrites when it is finalised:

| Configuration | Change | Source | Quote |
|---|---|---|---|
| Elastic tendon, no damping | `minimum_activation >= 0.01` required; active curve `minimum_value` raised to 0.1 if lower | same file L334–351 | `falCurve.setMinValue(0.1);` |
| Elastic tendon, no damping | force–velocity end slopes raised to half the "near" slopes if lower | same file L354–386 | `conSlopeAtVmax  = conSlopeNearVmax*0.5;` and `eccSlopeAtVmax   = eccSlopeNearVmax*0.5;` |
| Damped, or rigid tendon | active curve `minimum_value` set to 0 | same file L402–407 | `falCurve.setMinValue(0.0);` |
| Damped, or rigid tendon | force–velocity end slopes set to 0 | same file L409–420 | `conSlopeAtVmax  = 0.;` |
| All | inverse force–velocity curve built with end slopes equal to half the "near" slopes | same file L479–485 | `double eccSlopeAtVmaxFvInv  = eccSlopeNearVmax*0.5;` |
| All | minimum fibre length `max(SignificantReal, max(min_norm_active_fiber_length*lopt, pennation minimum))` | same file L530–534 | `max(minActiveFiberLength, minPennatedFiberLength));` |

So the default muscle (elastic tendon, `fiber_damping = 0.1`) uses an active force–length curve with minimum 0, force–velocity end slopes 0, minimum activation 0.01 and a minimum fibre length of `0.4441*lopt` when unpennated (confirmed on the 4.6 binary, `crosscheck_opensim_output.txt`).

## 3. Curve properties and defaults in OpenSim

### Active force–length (`ActiveForceLengthCurve`)

| Property | Default | Source | Quote |
|---|---|---|---|
| `min_norm_active_fiber_length` | 0.47 − 0.0259 = 0.4441 | `OpenSim/Actuators/ActiveForceLengthCurve.cpp` L75 | `constructProperty_min_norm_active_fiber_length(0.47-0.0259);` |
| `transition_norm_fiber_length` | 0.73 | same file L76 | `constructProperty_transition_norm_fiber_length(0.73); //was 0.6259` |
| `max_norm_active_fiber_length` | 1.8123 | same file L80 | `constructProperty_max_norm_active_fiber_length(1.8123);` |
| `shallow_ascending_slope` | 0.8616 | same file L81 | `constructProperty_shallow_ascending_slope(0.8616);` |
| `minimum_value` | 0.1 (the muscle changes it, section 2) | same file L82 | `constructProperty_minimum_value(0.1);` |
| peak location, curviness | 1.0 and 1.0, fixed in the factory call | same file L106–115 | `get_min_norm_active_fiber_length(),` … `1.0,` … `get_shallow_ascending_slope(),` / `1.0,` |

### Force–velocity (`ForceVelocityCurve`)

| Property | Default | Source | Quote |
|---|---|---|---|
| `concentric_slope_at_vmax` | 0.0 | `OpenSim/Actuators/ForceVelocityCurve.cpp` L77 | `constructProperty_concentric_slope_at_vmax(0.0);` |
| `concentric_slope_near_vmax` | 0.25 | same file L78 | `constructProperty_concentric_slope_near_vmax(0.25);` |
| `isometric_slope` | 5.0 | same file L79 | `constructProperty_isometric_slope(5.0);` |
| `eccentric_slope_at_vmax` | 0.0 | same file L80 | `constructProperty_eccentric_slope_at_vmax(0.0);` |
| `eccentric_slope_near_vmax` | 0.15 | same file L81 | `constructProperty_eccentric_slope_near_vmax(0.15); //guess for now` |
| `max_eccentric_velocity_force_multiplier` | 1.4 | same file L82 | `constructProperty_max_eccentric_velocity_force_multiplier(1.4);` |
| `concentric_curviness` | 0.6 | same file L83 | `constructProperty_concentric_curviness(0.6);` |
| `eccentric_curviness` | 0.9 | same file L84 | `constructProperty_eccentric_curviness(0.9);` |

The stand-alone `ForceVelocityInverseCurve` defaults differ only in the end slopes (0.1 and 0.1; `OpenSim/Actuators/ForceVelocityInverseCurve.cpp` L78 and L81, Quote: `constructProperty_concentric_slope_at_vmax(0.1);`). The muscle does not use those defaults; it builds its inverse curve as in section 2.

### Passive fibre force–length (`FiberForceLengthCurve`)

| Property | Default | Source | Quote |
|---|---|---|---|
| `strain_at_zero_force` | 0.0 | `OpenSim/Actuators/FiberForceLengthCurve.cpp` L75 | `constructProperty_strain_at_zero_force(0.0);` |
| `strain_at_one_norm_force` | 0.7 | same file L76 | `constructProperty_strain_at_one_norm_force(0.7);` |
| `stiffness_at_one_norm_force` | 2.0/(e1 − e0) = 2.857142857142857 | same file L130 | `m_stiffnessAtOneNormForceInUse = 2.0/(e1-e0);` |
| `stiffness_at_low_force` | 0.2 | same file L131 | `m_stiffnessAtLowForceInUse     = 0.2;` |
| `curviness` | 0.75 | same file L142 | `m_curvinessInUse = 0.75;` |

### Tendon force–length (`TendonForceLengthCurve`)

| Property | Default | Source | Quote |
|---|---|---|---|
| `strain_at_one_norm_force` | 0.049 | `OpenSim/Actuators/TendonForceLengthCurve.cpp` L84–87 | `constructProperty_strain_at_one_norm_force(0.049);` |
| `stiffness_at_one_norm_force` | 1.375/e0 = 28.06122448979592 | same file L137 | `m_stiffnessAtOneNormForceInUse = 1.375/e0;` |
| `norm_force_at_toe_end` | 2/3 | same file L138 | `m_normForceAtToeEndInUse       = 2.0/3.0;` |
| `curviness` | 0.5 | same file L139 | `m_curvinessInUse               = 0.5;` |

Reason given for 0.049 (L84–86): `// A 4.9% strain matches the strain observed by Maganaris et al. during` / `// in-vivo measurements of tendon strain during a maximum isometric` / `// contraction.`

For the fibre and tendon curves the three optional properties must be all set or all empty; when empty the "fitted" values above are used (`FiberForceLengthCurve.cpp` L106–157, `TendonForceLengthCurve.cpp` L113–153).

## 4. How the curves are built (quintic Bézier factory)

### 4.1 Curviness scaling

**M-B1.** ASCII: `c = 0.1 + 0.8*curviness`

$$c=0.1+0.8\,\kappa$$

Source: `OpenSim/Common/SmoothSegmentedFunctionFactory.cpp` L54–58
Quote: `double c = 0.1 + 0.8*curviness;`

### 4.2 One corner: six control points from two points and two slopes

Inputs: start `(x0, y0)` with slope `dydx0`, end `(x1, y1)` with slope `dydx1`, scaled curviness `c`.

**M-B2.** ASCII:

```
if |dydx0 - dydx1| > sqrt(eps):  xC = (y1 - y0 - x1*dydx1 + x0*dydx0)/(dydx0 - dydx1)
else:                            xC = (x1 + x0)/2
yC = (xC - x1)*dydx1 + y1
require  (x1-x0)^2 + (y1-y0)^2  >  (xC-x0)^2 + (yC-y0)^2   and   > (xC-x1)^2 + (yC-y1)^2
x0_mid = x0 + c*(xC - x0);   y0_mid = y0 + c*(yC - y0)
x1_mid = x1 + c*(xC - x1);   y1_mid = y1 + c*(yC - y1)
X = (x0, x0_mid, x0_mid, x1_mid, x1_mid, x1)
Y = (y0, y0_mid, y0_mid, y1_mid, y1_mid, y1)
```

$$x_C=\frac{y_1-y_0-x_1 y'_1+x_0 y'_0}{y'_0-y'_1},\quad y_C=(x_C-x_1)y'_1+y_1,\quad
P=\big(p_0,\ p_0+c(p_C-p_0),\ p_0+c(p_C-p_0),\ p_1+c(p_C-p_1),\ p_1+c(p_C-p_1),\ p_1\big)$$

`(xC, yC)` is the intersection of the two tangent lines; `eps` is double-precision machine epsilon.

Source: `OpenSim/Common/SegmentedQuinticBezierToolkit.cpp` L141–231
Quote: `xC = (y1-y0-x1*dydx1+x0*dydx0)/(dydx0-dydx1);`
Quote: `yC = (xC-x1)*dydx1 + y1;`
Quote: `SimTK_ERRCHK_ALWAYS( ((c > a) && (c > b)),`
Quote: `double x0_mid = x0 + curviness*(xCx0);`
Quote: `SimTK::Vec6 xPts(x0, x0_mid, x0_mid, x1_mid, x1_mid, x1);`

### 4.3 Quintic Bézier segment

**M-B3.** ASCII: `B(u) = p0*(1-u)^5 + 5*p1*(1-u)^4*u + 10*p2*(1-u)^3*u^2 + 10*p3*(1-u)^2*u^3 + 5*p4*(1-u)*u^4 + p5*u^5`, `0 <= u <= 1`, applied separately to the x and y control points.

$$B(u)=\sum_{i=0}^{5}\binom{5}{i}(1-u)^{5-i}u^{i}\,p_i$$

The code evaluates the same polynomial in expanded form (`u0 = u^5 … u4 = u, u5 = 1`).
Source: `OpenSim/Common/SegmentedQuinticBezierToolkit.cpp` L622–646
Quote: `val = p0 * (u0 * (-0.1e1) + t2 - t3 + t4 - t5 + u5 * 0.1e1)`
Quote: `+ p4 * (-t9 + t2) + p5 * u0 * 0.1e1;`

First derivative with respect to `u` (L647–667): `dB/du = 5*sum_{i=0..4} C(4,i)*(1-u)^(4-i)*u^i*(p_{i+1} - p_i)`; `dy/dx = (dy/du)/(dx/du)` (L351–357, Quote: `double dydx = dydu/dxdu;`).

### 4.4 Evaluating a curve at `x`

**M-B4.** ASCII:

```
if x < x_lo:   y = y_lo + dydx_lo*(x - x_lo)          # linear extrapolation
if x > x_hi:   y = y_hi + dydx_hi*(x - x_hi)
otherwise:     i = first segment with X_i[0] <= x < X_i[5]   (the last segment if x == its end)
               solve B(u; X_i) = x for u in [0, 1]
               y = B(u; Y_i)
```

Source: `OpenSim/Common/SmoothSegmentedFunction.cpp` L604–655
Quote: `return {y0 + dydx0 * (x - x0), dydx0};`
Quote: `return {y1 + dydx1 * (x - x1), dydx1};`
Source: `OpenSim/Common/SegmentedQuinticBezierToolkit.cpp` L852–879
Quote: `if( x >= bezierPtsX[i](0) && x < bezierPtsX[i](5) ){`

OpenSim solves for `u` by Newton iteration from a cubic-spline initial guess (100 samples per segment), clamping `u` to `[0, 1]`, until `|B(u; X_i) - x| <= 100*eps`, at most 20 iterations.
Source: `OpenSim/Common/SmoothSegmentedFunction.cpp` L44–47
Quote: `static constexpr double UTOL = std::numeric_limits<double>::epsilon() * 1e2;`
Quote: `static constexpr int MAXITER = 20;`
Source: `OpenSim/Common/SegmentedQuinticBezierToolkit.cpp` L765–816
Quote: `du = -f/df;`

Any root finder gives the same `u` because the x control points of every default segment are non-decreasing (tables in section 5, *computed*).

### 4.5 Active force–length curve: five corners

Arguments `(x0, x1, x2, x3, ylow, dydx, curviness)` = (`min_norm_active_fiber_length`, `transition_norm_fiber_length`, 1.0, `max_norm_active_fiber_length`, `minimum_value`, `shallow_ascending_slope`, 1.0).

**M-B5.** ASCII:

```
c      = 0.1 + 0.8*curviness
xDelta = 0.05*x2
xs     = x2 - xDelta
y0 = 0;  dydx0 = 0
y1     = 1 - dydx*(xs - x1)
dydx01 = 1.25*(y1 - y0)/(x1 - x0)
x01    = x0 + 0.5*(x1 - x0);      y01 = y0 + 0.5*(y1 - y0)
x1s    = x1 + 0.5*(xs - x1);      y1s = y1 + 0.5*(1 - y1);     dydx1s = dydx
y2 = 1;  dydx2 = 0;  y3 = 0;  dydx3 = 0
x23    = (x2 + xDelta) + 0.5*(x3 - (x2 + xDelta));   y23 = y2 + 0.5*(y3 - y2)
dydx23 = (y3 - y2)/((x3 - xDelta) - (x2 + xDelta))
segments:  corner(x0,  ylow, dydx0,  x01, y01, dydx01, c)
           corner(x01, y01,  dydx01, x1s, y1s, dydx1s, c)
           corner(x1s, y1s,  dydx1s, x2,  y2,  dydx2,  c)
           corner(x2,  y2,   dydx2,  x23, y23, dydx23, c)
           corner(x23, y23,  dydx23, x3,  ylow, dydx3, c)
domain [x0, x3];  outside: y = ylow, slope 0
```

Source: `OpenSim/Common/SmoothSegmentedFunctionFactory.cpp` L94–184
Quote: `double xDelta = 0.05*x2; //half the width of the sarcomere 0.0259,`
Quote: `double y1    = 1 - dydx*(xs-x1);`
Quote: `double dydx01= 1.25*(y1-y0)/(x1-x0);//(y1-y0)/(x1-(x0+xDelta));`
Quote: `double x23 = (x2+xDelta) + 0.5*(x3-(x2+xDelta)); //x2 + 0.5*(x3-x2);`
Quote: `double dydx23   = (y3-y2)/((x3-xDelta)-(x2+xDelta));`
Quote: `calcQuinticBezierCornerControlPoints(x0,ylow,dydx0,x01,y01,dydx01,c);`

Note that the intermediate points are computed with `y0 = 0` and `y3 = 0` whatever `ylow` is; only the first and last control points use `ylow`.

### 4.6 Force–velocity curve: four corners

Arguments `(fmaxE, dydxC, dydxNearC, dydxIso, dydxE, dydxNearE, concCurviness, eccCurviness)`.

**M-B6.** ASCII:

```
cC = 0.1 + 0.8*concCurviness;   cE = 0.1 + 0.8*eccCurviness
xC = -1;  yC = 0
xNearC = -0.9;  yNearC = yC + 0.5*dydxNearC*(xNearC - xC) + 0.5*dydxC*(xNearC - xC)
xIso = 0;  yIso = 1
xE = 1;  yE = fmaxE
xNearE = 0.9;   yNearE = yE + 0.5*dydxNearE*(xNearE - xE) + 0.5*dydxE*(xNearE - xE)
segments:  corner(xC,     yC,     dydxC,     xNearC, yNearC, dydxNearC, cC)
           corner(xNearC, yNearC, dydxNearC, xIso,   yIso,   dydxIso,   cC)
           corner(xIso,   yIso,   dydxIso,   xNearE, yNearE, dydxNearE, cE)
           corner(xNearE, yNearE, dydxNearE, xE,     yE,     dydxE,     cE)
domain [-1, 1];  below: y = yC + dydxC*(x - xC);  above: y = yE + dydxE*(x - xE)
```

Source: `OpenSim/Common/SmoothSegmentedFunctionFactory.cpp` L231–293
Quote: `double xNearC = -0.9;`
Quote: `double yNearC = yC + 0.5*dydxNearC*(xNearC-xC) + 0.5*dydxC*(xNearC-xC);`
Quote: `double yNearE = yE + 0.5*dydxNearE*(xNearE-xE) + 0.5*dydxE*(xNearE-xE);`

The x axis is fibre velocity divided by `Vmax*lopt`; negative is shortening (`OpenSim/Actuators/ForceVelocityCurve.h` L43–44, Quote: `optimal_fiber_lengths per second. Negative normalized velocities correspond` / `to concentric contraction (i.e., shortening).`).

**M-B7, inverse force–velocity curve.** Same eight arguments and the same control points, with x and y exchanged: domain `[yC, yE] = [0, fmaxE]`, extrapolation slopes `1/dydxC` and `1/dydxE` (so both end slopes must be positive).

Source: `OpenSim/Common/SmoothSegmentedFunctionFactory.cpp` L390–402
Quote: `ctrlPtsY,` / `ctrlPtsX,` / `yC,` / `yE,` / `xC,` / `xE,` / `1/dydxC,` / `1/dydxE,`

### 4.7 Passive fibre force–length curve: two corners

Arguments `(eZero, eIso, kLow, kIso, curviness)`.

**M-B8.** ASCII:

```
c      = 0.1 + 0.8*curviness
xZero  = 1 + eZero;  yZero = 0
xIso   = 1 + eIso;   yIso  = 1
deltaX = min( 0.1*(1/kIso), 0.1*(xIso - xZero) )
xLow   = xZero + deltaX
xfoot  = xZero + 0.5*(xLow - xZero);   yfoot = 0
yLow   = yfoot + kLow*(xLow - xfoot)
segments:  corner(xZero, yZero, 0,    xLow, yLow, kLow, c)
           corner(xLow,  yLow,  kLow, xIso, yIso, kIso, c)
domain [xZero, xIso];  below: 0;  above: y = 1 + kIso*(x - xIso)
```

Source: `OpenSim/Common/SmoothSegmentedFunctionFactory.cpp` L628–675
Quote: `double deltaX = min(0.1*(1.0/kIso), 0.1*(xIso-xZero));`
Quote: `double yLow     = yfoot + kLow*(xLow-xfoot);`
Quote: `calcQuinticBezierCornerControlPoints(xLow, yLow, kLow,` / `xIso, yIso, kIso, c);`

### 4.8 Tendon force–length curve: two corners

Arguments `(eIso, kIso, fToe, curviness)`.

**M-B9.** ASCII:

```
c       = 0.1 + 0.8*curviness
x0 = 1;  y0 = 0;  dydx0 = 0
xIso    = 1 + eIso;  yIso = 1;  dydxIso = kIso
yToe    = fToe
xToe    = (yToe - 1)/kIso + xIso
xFoot   = 1 + (xToe - 1)/10;   yFoot = 0
yToeMid = yToe*0.5
xToeMid = (yToeMid - yIso)/kIso + xIso
dydxToeMid = (yToeMid - yFoot)/(xToeMid - xFoot)
xToeCtrl = xFoot + 0.5*(xToeMid - xFoot)
yToeCtrl = yFoot + dydxToeMid*(xToeCtrl - xFoot)
segments:  corner(x0,       y0,       dydx0,      xToeCtrl, yToeCtrl, dydxToeMid, c)
           corner(xToeCtrl, yToeCtrl, dydxToeMid, xToe,     yToe,     dydxIso,    c)
domain [1, xToe];  below: 0;  above: y = yToe + kIso*(x - xToe)
```

The Bézier part ends at the toe point; the linear part above it has slope `kIso` and passes through `(1 + eIso, 1)`.

Source: `OpenSim/Common/SmoothSegmentedFunctionFactory.cpp` L715–779
Quote: `double xToe = (yToe-1)/kIso + xIso;`
Quote: `double xFoot = 1.0+(xToe-1.0)/10.0;`
Quote: `double dydxToeMid = (yToeMid-yFoot)/(xToeMid-xFoot);`
Quote: `double xToeCtrl = xFoot + 0.5*(xToeMid-xFoot);`

## 5. Control points of the default curves (*computed* from section 4)

Ten significant digits; values smaller than 1e-15 in magnitude are shown as 0. Each segment lists its six x control points, then its six y control points.

**Active force–length, `minimum_value = 0` (default damped muscle).** Domain [0.4441, 1.8123], value 0 outside.

| seg |  | p0 | p1 | p2 | p3 | p4 | p5 |
|---|---|---|---|---|---|---|---|
| 0 | x | 0.4441 | 0.469831 | 0.469831 | 0.484126 | 0.484126 | 0.58705 |
|   | y | 0 | 0 | 0 | 0.0405224 | 0.0405224 | 0.405224 |
| 1 | x | 0.58705 | 0.6817072487 | 0.6817072487 | 0.7070022487 | 0.7070022487 | 0.84 |
|   | y | 0.405224 | 0.7406331375 | 0.7406331375 | 0.7906331375 | 0.7906331375 | 0.905224 |
| 2 | x | 0.84 | 0.939 | 0.939 | 0.955 | 0.955 | 1 |
|   | y | 0.905224 | 0.9905224 | 0.9905224 | 1 | 1 | 1 |
| 3 | x | 1 | 1.0675 | 1.0675 | 1.110615 | 1.110615 | 1.43115 |
|   | y | 1 | 1 | 1 | 0.95 | 0.95 | 0.5 |
| 4 | x | 1.43115 | 1.751685 | 1.751685 | 1.7898 | 1.7898 | 1.8123 |
|   | y | 0.5 | 0.05 | 0.05 | 0 | 0 | 0 |

**Active force–length, `minimum_value = 0.1` (curve default; undamped elastic muscle).** Segments 1–3 as above; value 0.1 outside the domain.

| seg |  | p0 | p1 | p2 | p3 | p4 | p5 |
|---|---|---|---|---|---|---|---|
| 0 | x | 0.4441 | 0.4952302853 | 0.4952302853 | 0.5095252853 | 0.5095252853 | 0.58705 |
|   | y | 0.1 | 0.1 | 0.1 | 0.1305224 | 0.1305224 | 0.405224 |
| 4 | x | 1.43115 | 1.687578 | 1.687578 | 1.725693 | 1.725693 | 1.8123 |
|   | y | 0.5 | 0.14 | 0.14 | 0.1 | 0.1 | 0.1 |

Intermediate values: `xDelta = 0.05`, `xs = 0.95`, `y1 = 0.810448`, `dydx01 = 3.5434067855893674`, `x01 = 0.58705`, `x1s = 0.84`, `y1s = 0.905224`, `x23 = 1.43115`, `dydx23 = -1.4039028499227855`, `c = 0.9`.

**Force–velocity, end slopes 0 (default damped muscle).** Domain [−1, 1]; 0 below, 1.4 above. `cC = 0.58`, `cE = 0.82`.

| seg |  | p0 | p1 | p2 | p3 | p4 | p5 |
|---|---|---|---|---|---|---|---|
| 0 | x | -1 | -0.971 | -0.971 | -0.929 | -0.929 | -0.9 |
|   | y | 0 | 0 | 0 | 0.00525 | 0.00525 | 0.0125 |
| 1 | x | -0.9 | -0.4711052632 | -0.4711052632 | -0.09310526316 | -0.09310526316 | 0 |
|   | y | 0.0125 | 0.1197236842 | 0.1197236842 | 0.5344736842 | 0.5344736842 | 1 |
| 2 | x | 0 | 0.04353608247 | 0.04353608247 | 0.2055360825 | 0.2055360825 | 0.9 |
|   | y | 1 | 1.217680412 | 1.217680412 | 1.288330412 | 1.288330412 | 1.3925 |
| 3 | x | 0.9 | 0.941 | 0.941 | 0.959 | 0.959 | 1 |
|   | y | 1.3925 | 1.39865 | 1.39865 | 1.4 | 1.4 | 1.4 |

**Force–velocity, end slopes 0.125 and 0.075.** This is the curve of the undamped elastic muscle, and with x and y exchanged it is the inverse curve every configuration builds (inverse domain [0, 1.4], extrapolation slopes 8 and 13.33333333).

| seg |  | p0 | p1 | p2 | p3 | p4 | p5 |
|---|---|---|---|---|---|---|---|
| 0 | x | -1 | -0.971 | -0.971 | -0.929 | -0.929 | -0.9 |
|   | y | 0 | 0.003625 | 0.003625 | 0.0115 | 0.0115 | 0.01875 |
| 1 | x | -0.9 | -0.4703421053 | -0.4703421053 | -0.09234210526 | -0.09234210526 | 0 |
|   | y | 0.01875 | 0.1261644737 | 0.1261644737 | 0.5382894737 | 0.5382894737 | 1 |
| 2 | x | 0 | 0.04290206186 | 0.04290206186 | 0.2049020619 | 0.2049020619 | 0.9 |
|   | y | 1 | 1.214510309 | 1.214510309 | 1.284485309 | 1.284485309 | 1.38875 |
| 3 | x | 0.9 | 0.941 | 0.941 | 0.959 | 0.959 | 1 |
|   | y | 1.38875 | 1.3949 | 1.3949 | 1.396925 | 1.396925 | 1.4 |

**Passive fibre force–length (fitted default).** Domain [1, 1.7]; 0 below; `1 + 2.857142857*(x − 1.7)` above. `deltaX = 0.035`, `xLow = 1.035`, `xfoot = 1.0175`, `yLow = 0.0035`, `c = 0.7`.

| seg |  | p0 | p1 | p2 | p3 | p4 | p5 |
|---|---|---|---|---|---|---|---|
| 0 | x | 1 | 1.01225 | 1.01225 | 1.02275 | 1.02275 | 1.035 |
|   | y | 0 | 0 | 0 | 0.00105 | 0.00105 | 0.0035 |
| 1 | x | 1.035 | 1.273018817 | 1.273018817 | 1.472518817 | 1.472518817 | 1.7 |
|   | y | 0.0035 | 0.05110376344 | 0.05110376344 | 0.3500537634 | 0.3500537634 | 1 |

**Tendon force–length (fitted default).** Domain [1, 1.037121212]; 0 below; `0.6666666667 + 28.06122449*(x − 1.037121212)` above, which reaches 1 at 1.049. `xFoot = 1.0037121212121212`, `xToeMid = 1.025242424242424`, `dydxToeMid = 15.48205489092198`, `c = 0.5`.

| seg |  | p0 | p1 | p2 | p3 | p4 | p5 |
|---|---|---|---|---|---|---|---|
| 0 | x | 1 | 1.001856061 | 1.001856061 | 1.009094697 | 1.009094697 | 1.014477273 |
|   | y | 0 | 0 | 0 | 0.08333333333 | 0.08333333333 | 0.1666666667 |
| 1 | x | 1.014477273 | 1.019859848 | 1.019859848 | 1.031181818 | 1.031181818 | 1.037121212 |
|   | y | 0.1666666667 | 0.25 | 0.25 | 0.5 | 0.5 | 0.6666666667 |

Re-implementations should build the control points in double precision from section 4; these tables are for inspection.

## 6. Activation dynamics, pennation and state equations as coded

**Activation.** `Millard2012EquilibriumMuscle` uses the same `MuscleFirstOrderActivationDynamicModel` as `Thelen2003Muscle`:

```
ac = clamp(a_min, a, 1);  tau = t_act*(0.5+1.5*ac) if u > ac else t_deact/(0.5+1.5*ac);  da/dt = (u - ac)/tau
```

$$\dot a=\frac{u-\bar a}{\tau},\quad \bar a=\min(\max(a,a_{min}),1),\quad \tau=\begin{cases}\tau_A(0.5+1.5\bar a)&u>\bar a\\ \tau_D/(0.5+1.5\bar a)&\text{otherwise}\end{cases}$$

Source: `OpenSim/Actuators/MuscleFirstOrderActivationDynamicModel.cpp` L77–87
Quote: `return (excitation - activation) / tau;`
Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L624–631
Quote: `return getActivationModel().calcDerivative(getActivation(s),`

This is not Eqs. (1)–(3) of the paper: there is no rescaled `a_hat` (section 8).

**Pennation.** `MuscleFixedWidthPennationModel`, identical to the Thelen file, equation T-PEN in `thelen2003.md` (it implements paper Eqs. 9–13).

**Fibre length and multipliers.** `lce = max(lce_state, lmin)` (rigid tendon: `lce = max( sqrt(h^2 + (ml - tsl)^2), lmin )`), then `fal`, `fpe` at `lce/lopt`.
Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L844–851 and L1434–1437
Quote: `return max(lce, getMinimumFiberLength());`

**M-C1, elastic tendon without damping (paper Eq. 6).** ASCII: `fv = ( fse/cos(phi) - fpe )/( ac*fal )`; `dlceN = fvInverseCurve(fv)`; `dlce = dlceN*Vmax*lopt`.

$$\tilde v^M=\mathbf f^V_{inv}\!\left(\frac{\mathbf f^T/\cos\phi-\mathbf f^{PE}}{\bar a\,\mathbf f^L}\right)$$

Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L106–114 and L1022–1031
Quote: `return (fse / cosphi - fp) / (a * fal);`
Quote: `dlceN = fvInvCurve.calcValue(fv);`

**M-C2, elastic tendon with damping (paper Eq. 8), the default.** Newton iteration on `dlceN`:

```
err   = Fiso*( ac*fal*fv(dlceN) + fpe + beta*dlceN )*cos(phi) - fse*Fiso
derr  = Fiso*( ac*fal*fv'(dlceN) + beta )*cos(phi)
dlceN <- dlceN - err/derr
start: dlceN = fvInverseCurve( (fse/max(cos(phi),0.01) - fpe)/(max(ac,0.01)*max(fal,0.01)) ), limited to [-1, 1]
stop : |err| <= max(1e-10*Fiso, 100*SimTK::SignificantReal), at most 20 iterations
```

$$\text{solve}\quad f^M_o\big(\bar a\,\mathbf f^L\,\mathbf f^V(\tilde v^M)+\mathbf f^{PE}+\beta\tilde v^M\big)\cos\phi-f^M_o\,\mathbf f^T=0\quad\text{for }\tilde v^M$$

Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L137–221
Quote: `double tol  = 1.0e-10 * fiso;`
Quote: `err = fiberForce * cosPhi - fse * fiso;`
Quote: `fiso * (a * fal * fvEval.derivative + beta);`
Quote: `delta    = -err / derr_d_dlceNdt;`
Source: same file L85–97
Quote: `calcFiberForcePassiveDamping(fiso, dlceN, beta));`

Failure to converge throws (L1061–1070).

**M-C3, rigid tendon (paper Eqs. 14–15).** `dlce = dml*cos(phi)`, `fv = fvCurve(dlce/(Vmax*lopt))`; if the tendon would be shorter than slack, `dlce = 0`, `fv = 1`. Fibre force `fm = Fiso*(ac*fal*fv + fpe + beta*dlceN)`; if `fm < 0` it is set to 0 by saturating the damping term. Tendon force `= fm*cos(phi)`.
Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L985–1000 and L1194–1200
Quote: `fv = get_ForceVelocityCurve().calcValue(dlceN);`
Quote: `p2Fm = -aFm - p1Fm;`

**M-C4, fibre-length clamp (paper Eq. 7).** ASCII: clamped if `(lce <= lmin and dlce <= 0) or lce < lmin`; then `dlce = 0`, `dlceN = 0`, `dphi/dt = 0`, `dtl/dt = dml`, `fv = 1`, and the fibre force and stiffness outputs are zero. The tendon force output stays `fse*Fiso`.
Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L1417–1432 and L1092–1102
Quote: `if( (lce <= minFiberLength && dlceN <= 0) || lce < minFiberLength) {`
Source: same file L1222–1232
Quote: `mdi.tendonForce               = fse*fiso;`

**M-C5, initial equilibrium.** `computeInitialFiberEquilibrium` calls `computeFiberEquilibrium(s, false)`: a static solution with fibre and tendon velocity zero (`fv = 1`, no damping force), found by the same step-halving Newton search on fibre length as the Thelen class, starting from `tl = 1.01*tsl`, tolerance `max(1e-8*Fiso, 10*SimTK::SignificantReal)`, at most 200 iterations. The velocity-sharing rule of the paper's Appendix (`dtl = dFmAT_dlceAT/(dFmAT_dlceAT + dFt_d_tl)*dml` if the sum is non-zero and `tlN > 1`, else `dtl = dml`) is used only when `computeFiberEquilibrium(s, true)` is called and the path speed is non-zero.
Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.h` L430–432
Quote: `computeFiberEquilibrium(s, false);`
Source: `OpenSim/Actuators/Millard2012EquilibriumMuscle.cpp` L766–770
Quote: `const double tol = max(1e-8*getMaxIsometricForce(), SimTK::SignificantReal*10);`
Quote: `int maxIter = 200;`
Quote: `double pathSpeed = solveForVelocity ? getLengtheningSpeed(s) : 0;`
Source: same file L1525–1530 and L1583–1600
Quote: `ferr = FmAT - Ft;`
Quote: `dtl = dFmAT_dlceAT / (dFmAT_dlceAT + dFt_d_tl) * dml;`

## 7. Force–velocity curve and Hill's hyperbola

Neither the paper nor the code uses a hyperbola or a constant `a/F0`. The curve is the Bézier of section 4.6, fitted to data.
Source: paper Fig. 3 caption, p. 021004-3
Quote: "Data points in panels (c) and (d) denote experimental data for the force–length [43,44] and force–velocity [45,46] curves."
Source: `OpenSim/Actuators/ForceVelocityCurve.h` L57–61
Quote: `physiologically accurate value for this parameter is 5 (according to` / `Lieber, page 55), which is the default value. Although this parameter`

## 8. Where paper and code differ

| # | Paper | OpenSim 4.6 | Evidence |
|---|---|---|---|
| 1 | Activation dynamics use the rescaled `a_hat = (a − a_min)/(1 − a_min)` in the rate and in the switch (Eqs. 1–3) | Activation is clamped to `[a_min, 1]` and used directly; no rescaling | `MuscleFirstOrderActivationDynamicModel.cpp` L77–87. *Computed* at `a = 0.5, u = 1`, 10/40 ms, `a_min = 0.01`: paper form 40.650 /s, code 40.0 /s |
| 2 | Initialisation shares muscle–tendon velocity between fibre and tendon (Appendix) | The default initialisation is static (zero velocities); sharing only on request | section 6, M-C5 |
| 3 | Damped model can be fully deactivated; the header also says minimum activation is set to zero for the damped and rigid configurations (`Millard2012EquilibriumMuscle.h` L152–155, Quote: `active-force-length value and the minimum permissible activation are set to`) | `minimum_activation` stays at its default 0.01 unless the user changes it; the code only clamps it into [0, 1] | `Millard2012EquilibriumMuscle.cpp` L390–401; binary reports 0.01 |
| 4 | No numeric default for tendon strain at one normalised force | 0.049 | section 3 |
| 5 | Eq. (7) clamps when `l <= l_min` and the candidate velocity is negative | Also clamps whenever `lce < lmin`, and treats zero velocity as clamped (`<= 0`) | section 6, M-C4 |
| 6 | One force–velocity curve and its inverse | The inverse curve always has end slopes of half the "near" slopes; the forward curve of the default damped muscle has end slopes 0. A code comment says the two then agree between the near-vmax points, but the end slope also moves the near-vmax point (`yNearC`, `yNearE` in M-B6), so they agree only at zero velocity: *computed* `inverse(forward(−0.5)) = −0.5089749118791689`, `inverse(forward(0.5)) = 0.5230224653602733`. In the damped model the inverse only seeds the Newton iteration, so results are unaffected; in the undamped model the forward curve is rebuilt with the same end slopes and the inverse is exact | `Millard2012EquilibriumMuscle.cpp` L437–485, Quote: `//fvInvCurve is not the inverse of fvCurve for concentric velocities faster` |
| 7 | PDF running footer article number 021004 | Crossref and the OpenSim header cite 021005 | `sources.toml` |

A helper marked deprecated, `calcActiveFiberForceAlongTendon`, passes the normalised fibre length to `calcPennationAngle`, which expects metres (`Millard2012EquilibriumMuscle.cpp` L1761, Quote: `double phi = getPennationModel().calcPennationAngle(lceN);`). It is not on the simulation path.

## 9. What the sources state about typical values

| Quantity | Statement | Source |
|---|---|---|
| Activation / deactivation time constants | "set to 10 ms and 40 ms by default [39]"; code defaults 0.010 s and 0.040 s | paper Sec. 2.1; section 2 |
| Fitted activation time constant, rat soleus | 22.8 ms (damped), 24.0 ms (equilibrium), 37.8 ms (rigid tendon) | paper Sec. 3, "Maximal-Activation Biological Benchmark", pp. 021004-6 and -7, Quote: "activation time constant (22.8 ms), and damping coefficient (0.016)" |
| Maximum contraction velocity | Code default 10 optimal fibre lengths/s. Fitted for rat soleus: 5.50 (damped), 5.32 (equilibrium), 9.86 (rigid tendon) optimal fibre lengths/s | section 2; same paper passage |
| Damping coefficient | 0.1 default; fitted 0.016 (damped) and 0.024 (rigid tendon) | paper Secs. 2.3, 3 |
| Tendon strain at one normalised force | 0.049 in the code, attributed to Maganaris et al.; no number in the paper | section 3 |
| Lower bounds used with the undamped model | activation ≥ 0.01, active force–length > 0.1, "which deviate substantially from their physiological values of 0" | paper Sec. 2.2, p. 021004-3 |
| Maximum eccentric force multiplier | 1.4 default; "Physiologically accurate values for this parameter range between 1.1 and 1.8" | `OpenSim/Actuators/ForceVelocityCurve.h` L78–79, Quote: `Physiologically accurate values for this parameter range between 1.1` |
| Maximum pennation angle | 84.26° = acos(0.1) | paper Sec. 2.2; section 2 |

## 10. Checkpoints

`checkpoints.csv`, `formulation = millard2013`: `activation_dynamics_code`, `activation_dynamics_paper_eq1to3`, `active_force_length` (minimum 0.1 and 0), `force_velocity` (end slopes 0, and 0.125/0.075), `force_velocity_inverse`, `passive_force_length`, `tendon_force_length`, and static equilibrium of a unit default muscle. All values are computed from this transcription.

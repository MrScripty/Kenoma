//! A deep vein as a compressible channel (vessels round 3, R18b section 6
//! step 2, R14f row 9): a line of stations, each with the vein's reference
//! lumen area, whose lumen follows the [`super::tube_law`] at the
//! transmural pressure there: the venous pressure (the blood column below
//! the heart, [`super::hydrostatic`]) less the tissue's pressure outside.
//!
//! - The **venous pressure** at heart level depends on posture
//!   ([`VenousPressure`]): 11.3 mmHg supine and 4.55 mmHg tilted 70° head-up,
//!   the antecubital vein with the arm held at heart level (`shoemaker1999`,
//!   abstract, n = 6). Below heart level the column adds 0.77 mmHg per
//!   centimetre; above it the pressure falls by as much, and the vein
//!   collapses once it falls below the pressure outside.
//! - The **outside pressure** at each station is given by the caller: the
//!   tissue's (`biomech_arm::veins`), or the tissue pressure about an arm
//!   vein, 2.03 mmHg ([`super::tube_law::TISSUE_PRESSURE`], `ryder1944`,
//!   full; neurovascular round 3, replacing `wiig1983`'s 0 mmHg).
//!
//! **Coupled one way.** The channel reads the tissue and pushes nothing
//! back. What it would push with is [`holding_pressure`]: a vein squeezed to
//! a share of its area resists with the venous pressure less the tube law's
//! transmural pressure at that share, at most the venous pressure itself
//! (tens of mmHg; a few kPa) against muscle pressures of tens of kPa in
//! contraction. A two-way coupling needs the channel's walls as surfaces of
//! the tissue's bodies (the volume's work, after the forearm round F0; the
//! report's section 4).

use super::hydrostatic::{self, MMHG};
use super::tube_law::VenousTubeLaw;

/// The venous pressure in the arm by posture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VenousPressure {
    /// The antecubital venous pressure with the arm at heart level, Pa.
    pub at_heart_level: f64,
}

impl VenousPressure {
    /// Supine: 11.3 ± 1.9 mmHg (`shoemaker1999`, abstract; probably SE).
    pub fn supine() -> Self {
        Self {
            at_heart_level: super::tube_law::REFERENCE_VENOUS_PRESSURE_MMHG * MMHG,
        }
    }

    /// Upright: 4.55 ± 1.3 mmHg at 70° head-up tilt (`shoemaker1999`,
    /// abstract), the arm held at heart level. Standing or sitting with the
    /// arm hanging, the column below the heart is added by
    /// [`Self::at_depth`].
    pub fn upright() -> Self {
        Self {
            at_heart_level: 4.55 * MMHG,
        }
    }

    /// The venous pressure (Pa) `depth` metres below heart level (negative
    /// above it).
    pub fn at_depth(&self, depth: f64) -> f64 {
        hydrostatic::pressure_at_depth(self.at_heart_level, depth)
    }
}

/// The depth of the elbow below the heart with the arm hanging: the column
/// of 23 ± 2 mmHg that `cappelletti2022` (full, 30 adults) computed from
/// each subject's shoulder-to-elbow length, taking the shoulder at heart
/// level, i.e. 0.299 m (derived).
pub fn hanging_elbow_depth() -> f64 {
    23.0 * MMHG / hydrostatic::gradient()
}

/// One station of a channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    /// The vein's lumen area here at the reference pressure, m².
    pub reference_area: f64,
    /// The length of vein this station stands for, m.
    pub length: f64,
}

/// A vein as a line of stations.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub name: String,
    pub stations: Vec<Station>,
}

/// A channel's lumen in one state.
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelState {
    /// Transmural pressure at each station, Pa.
    pub transmural: Vec<f64>,
    /// Lumen area at each station, m².
    pub areas: Vec<f64>,
    /// The lumen's volume, m³.
    pub volume: f64,
    /// Its volume at the reference pressure, m³.
    pub reference_volume: f64,
}

impl ChannelState {
    /// The share of the stations whose lumen is below `share` of its
    /// reference area.
    pub fn narrowed_below(&self, share: f64, channel: &Channel) -> f64 {
        if self.areas.is_empty() {
            return 0.0;
        }
        let narrowed = self
            .areas
            .iter()
            .zip(&channel.stations)
            .filter(|(a, s)| **a < share * s.reference_area)
            .count();
        narrowed as f64 / self.areas.len() as f64
    }
}

/// What went wrong with a channel's inputs.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ChannelError {
    #[error("channel `{channel}`: {what} has {found} values for {expected} stations")]
    WrongLength {
        channel: String,
        what: &'static str,
        expected: usize,
        found: usize,
    },
    #[error("channel `{channel}`: station {station} has a reference area or length that is not positive")]
    BadStation { channel: String, station: usize },
}

impl Channel {
    /// Checks that every station has a positive area and length.
    pub fn new(name: impl Into<String>, stations: Vec<Station>) -> Result<Self, ChannelError> {
        let name = name.into();
        if let Some(station) = stations
            .iter()
            .position(|s| !(s.reference_area > 0.0 && s.length > 0.0))
        {
            return Err(ChannelError::BadStation {
                channel: name,
                station,
            });
        }
        Ok(Self { name, stations })
    }

    /// The lumen with `venous` and `outside` pressures (Pa) at each station.
    pub fn state(
        &self,
        law: &VenousTubeLaw,
        venous: &[f64],
        outside: &[f64],
    ) -> Result<ChannelState, ChannelError> {
        for (what, list) in [("venous", venous), ("outside", outside)] {
            if list.len() != self.stations.len() {
                return Err(ChannelError::WrongLength {
                    channel: self.name.clone(),
                    what,
                    expected: self.stations.len(),
                    found: list.len(),
                });
            }
        }
        let transmural: Vec<f64> = venous.iter().zip(outside).map(|(v, o)| v - o).collect();
        let areas: Vec<f64> = transmural
            .iter()
            .zip(&self.stations)
            .map(|(&p, s)| s.reference_area * law.area_ratio(p))
            .collect();
        let volume = areas
            .iter()
            .zip(&self.stations)
            .map(|(a, s)| a * s.length)
            .sum();
        let reference_volume = self
            .stations
            .iter()
            .map(|s| s.reference_area * s.length)
            .sum();
        Ok(ChannelState {
            transmural,
            areas,
            volume,
            reference_volume,
        })
    }
}

/// The outside pressure (Pa) that holds a vein at `share` of its reference
/// area when the blood inside is at `venous` Pa: what a squeezed channel
/// pushes back on the tissue with (the two-way coupling's load). `None` for
/// a share that is not positive.
pub fn holding_pressure(law: &VenousTubeLaw, venous: f64, share: f64) -> Option<f64> {
    law.transmural_pressure(share).map(|p| venous - p)
}

/// A vein filling a channel of the tissue (neurovascular round 2), as the
/// law of the channel's contents (`crate::tissue::coupled::ChannelLaw`):
/// while the channel's room is at least the vein's free lumen (its tube law
/// at `venous` with `outside` round it) it presses on nothing; closed below
/// it, the walls hold the vein at the room, and it presses on them with
/// [`holding_pressure`] there **less `outside`**, down to a tenth of its
/// zero-pressure lumen (vessels round 3's "fully compressed",
/// `thalhammer2007`), below which the pressure stays (the walls then meet
/// each other: contact, not the vein).
///
/// Why less `outside` (neurovascular round 3, when the interstitial
/// pressure became 2.03 mmHg): the tissue's bodies carry no interstitial
/// pressure of their own (their stress is measured from it), so what a held
/// vein adds to the load on its walls is its holding pressure's excess over
/// the pressure that was there while it was free. The force is then
/// continuous as the walls first close (judgement; with `outside` 0, as
/// before, the two are the same).
///
/// The stored energy is the excess's integral from the free lumen down to
/// the room, `Φ(A) = ∫_A^{A_free} (p − outside) da`, in closed form through
/// the tube law's transmural pressure `t` (`A = c a(t)`, `c` the vein's
/// reference area over the law's): `Φ = c [F(t_f) − F(t) − (t_f − t) a(t)]`,
/// with `t_f = venous − outside` and `F(t) = ∫₀ᵗ a(s) ds`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldVein {
    pub law: VenousTubeLaw,
    /// The vein's reference area, m².
    pub reference: f64,
    /// The venous pressure and the pressure round the vein while it is
    /// free, Pa.
    pub venous: f64,
    pub outside: f64,
}

impl HeldVein {
    /// `c`: the vein's reference area over the law's.
    fn scale(&self) -> f64 {
        self.reference / self.law.area(self.law.reference_pressure)
    }

    /// `F(t) = ∫₀ᵗ a(s) ds` (m²·Pa).
    fn integral(&self, t: f64) -> f64 {
        self.law.area_integral(t)
    }

    /// The transmural pressure at the shut lumen, Pa: a tenth of the law's
    /// zero-pressure area.
    fn shut(&self) -> f64 {
        let k = self.law.collapse_stiffness;
        k * (1.0 - 0.1f64.powf(-1.5))
    }

    /// The vein's free lumen, m².
    pub fn free(&self) -> f64 {
        self.scale() * self.law.area(self.venous - self.outside)
    }

    /// The energy per length, pressure on the walls (the excess over
    /// `outside`) and its slope at transmural pressure `t`, between the
    /// shut and the free lumen.
    fn held(&self, t: f64) -> (f64, f64, f64) {
        let c = self.scale();
        let free = self.venous - self.outside;
        let energy = c * (self.integral(free) - self.integral(t) - (free - t) * self.law.area(t));
        (energy, free - t, -1.0 / (c * self.law.compliance(t)))
    }
}

impl crate::tissue::coupled::ChannelLaw for HeldVein {
    fn at(&self, room: f64) -> crate::tissue::coupled::ChannelForce {
        use crate::tissue::coupled::ChannelForce;
        let shut = self.shut();
        let free = self.venous - self.outside;
        if !room.is_finite() || room >= self.free() || free <= shut {
            return ChannelForce::default();
        }
        let c = self.scale();
        let shut_room = c * self.law.area(shut);
        if room <= shut_room {
            let (energy, pressure, _) = self.held(shut);
            return ChannelForce {
                energy: energy + pressure * (shut_room - room),
                pressure,
                slope: 0.0,
            };
        }
        let t = self
            .law
            .transmural_pressure(room / self.reference)
            .unwrap_or(shut)
            .clamp(shut, free);
        let (energy, pressure, slope) = self.held(t);
        ChannelForce {
            energy,
            pressure,
            slope,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vessel::tube_law::TISSUE_PRESSURE;

    /// The held vein's pressure on its walls is [`holding_pressure`] less
    /// the pressure outside where its walls hold it and nothing where they
    /// do not; its energy's derivative is minus
    /// its pressure and its pressure's derivative its slope (central
    /// differences); its energy is nil at the free lumen.
    #[test]
    fn a_held_veins_energy_is_its_pressures_integral() {
        use crate::tissue::coupled::ChannelLaw;
        let law = VenousTubeLaw::oue2017_brachial();
        let vein = HeldVein {
            law,
            reference: std::f64::consts::PI * 1.41e-3_f64.powi(2),
            venous: 27.6 * MMHG,
            outside: TISSUE_PRESSURE,
        };
        let free = vein.free();
        assert_eq!(vein.at(free * 1.01), Default::default());
        assert!(vein.at(free * (1.0 - 1e-9)).energy.abs() < 1e-12);
        let shut = 0.1 * law.area(0.0) / law.area(law.reference_pressure);
        for share in [0.97, 0.9, 0.7, 0.5, 0.3, 0.1, 0.03] {
            let room = share * free;
            let state = vein.at(room);
            if room / vein.reference > shut {
                let expected = holding_pressure(&law, vein.venous, room / vein.reference)
                    .unwrap_or(0.0)
                    .max(0.0)
                    - vein.outside;
                assert!(
                    (state.pressure - expected).abs() < 1e-6 * expected,
                    "{share}: {} against {expected}",
                    state.pressure
                );
            }
            let h = 1e-6 * room;
            let (up, down) = (vein.at(room + h), vein.at(room - h));
            let force = -(up.energy - down.energy) / (2.0 * h);
            assert!(
                (force - state.pressure).abs() < 1e-4 * state.pressure,
                "{share}: −dΦ/dA {force} against p {}",
                state.pressure
            );
            if state.slope != 0.0 {
                let slope = (up.pressure - down.pressure) / (2.0 * h);
                assert!(
                    (slope - state.slope).abs() < 1e-3 * state.slope.abs(),
                    "{share}: dp/dA {slope} against {}",
                    state.slope
                );
            }
            assert!(
                state.slope <= 0.0 && state.energy > 0.0,
                "{share}: {state:?}"
            );
        }
    }

    fn brachial() -> Result<Channel, ChannelError> {
        // 200 mm of a 2.82 mm vein in 5 mm stations
        let area = std::f64::consts::PI * (1.41e-3f64).powi(2);
        Channel::new(
            "brachial",
            vec![
                Station {
                    reference_area: area,
                    length: 5e-3,
                };
                40
            ],
        )
    }

    /// At its reference venous pressure with the tissue pressure outside, a
    /// channel has its reference volume; the hanging arm (upright, elbow
    /// 0.299 m below the heart) distends it; pressure outside beyond the
    /// venous pressure empties it.
    #[test]
    fn posture_fills_and_outside_pressure_empties_a_vein() -> Result<(), ChannelError> {
        let law = VenousTubeLaw::oue2017_brachial();
        let channel = brachial()?;
        let n = channel.stations.len();
        let zero = vec![TISSUE_PRESSURE; n];
        let rest = channel.state(
            &law,
            &vec![VenousPressure::supine().at_depth(0.0); n],
            &zero,
        )?;
        assert!((rest.volume / rest.reference_volume - 1.0).abs() < 1e-12);
        let hanging = VenousPressure::upright().at_depth(hanging_elbow_depth());
        assert!(((hanging / MMHG) - 27.55).abs() < 0.01);
        let down = channel.state(&law, &vec![hanging; n], &zero)?;
        assert!(down.volume > 1.2 * rest.reference_volume);
        let squeezed = channel.state(&law, &vec![hanging; n], &vec![hanging + 10.0 * MMHG; n])?;
        assert!(squeezed.volume < 0.05 * rest.reference_volume);
        assert_eq!(squeezed.narrowed_below(0.1, &channel), 1.0);
        // raised: 20 cm above the heart, upright, the vein collapses
        let raised = channel.state(
            &law,
            &vec![VenousPressure::upright().at_depth(-0.2); n],
            &zero,
        )?;
        assert!(raised.volume < 0.1 * rest.reference_volume);
        assert!(channel.state(&law, &zero, &[0.0]).is_err());
        // The tissue pressure collapses a vein whose own pressure falls
        // below it: upright at heart level (4.55 mmHg inside, 2.03 outside)
        // the vein is open; 4 cm above heart level (1.46 mmHg inside) the
        // tissue alone shuts it to under a fifth of its reference volume.
        // (`ryder1944`'s Fig. 7, one supine subject: a forearm vein raised
        // from below the atrium collapsed 4 cm above it.)
        let at = |depth: f64| -> Result<f64, ChannelError> {
            let state = channel.state(
                &law,
                &vec![VenousPressure::upright().at_depth(depth); n],
                &zero,
            )?;
            Ok(state.volume / state.reference_volume)
        };
        assert!(at(0.0)? > 0.5);
        assert!(at(-0.04)? < 0.2);
        Ok(())
    }

    /// The pushback a squeezed vein would give the tissue is at most the
    /// venous pressure plus the small collapse stiffness, and equals the
    /// venous pressure less the reference pressure at the reference area.
    #[test]
    fn a_squeezed_vein_pushes_back_with_at_most_its_own_pressure() {
        let law = VenousTubeLaw::oue2017_brachial();
        let venous = 27.55 * MMHG;
        let at_reference = holding_pressure(&law, venous, 1.0).unwrap_or(f64::NAN);
        assert!((at_reference - (venous - law.reference_pressure)).abs() < 1e-6);
        for share in [0.5, 0.2, 0.05] {
            let p = holding_pressure(&law, venous, share).unwrap_or(f64::NAN);
            assert!(p > venous && p < venous + 5.0 * MMHG, "{share}: {p}");
        }
        assert!(Channel::new(
            "bad",
            vec![Station {
                reference_area: 0.0,
                length: 1.0
            }]
        )
        .is_err());
    }
}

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
//!   tissue solution's pressure there (`biomech_arm::veins`), or the
//!   interstitial pressure, about 0 mmHg (`wiig1983`, abstract, wick).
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

#[cfg(test)]
mod tests {
    use super::*;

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

    /// At its reference pressure with nothing outside, a channel has its
    /// reference volume; the hanging arm (upright, elbow 0.299 m below the
    /// heart) distends it; pressure outside beyond the venous pressure
    /// empties it.
    #[test]
    fn posture_fills_and_outside_pressure_empties_a_vein() -> Result<(), ChannelError> {
        let law = VenousTubeLaw::oue2017_brachial();
        let channel = brachial()?;
        let n = channel.stations.len();
        let zero = vec![0.0; n];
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

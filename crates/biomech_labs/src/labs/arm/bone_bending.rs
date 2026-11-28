//! How much the arm's long bones bend and twist under a weight held in the
//! hand, worked out after the fact from the rigid skeleton's loads, and how
//! far that would move the hand.

use biomech::bone::material::IN_VIVO_CEILING;
use biomech::model::Tendon;
use biomech_arm::bone_strain::{ArmBones, BoneAssumptions, BoneFiles, BoneFrame};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_elbow::HELD_JOINTS;
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::figure::Figure;
use super::support::{
    arm_error, atlas_arm, callouts, cite, landmark, measured_series, model_series, plot_spec,
    readout, sweep, Tag,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData};
use crate::{Lab, LabError};

/// The atlas surfaces the sections are cut from, as `bone_strain` reads
/// them: the release files themselves (the drawn humerus is a reduced copy).
const HUMERUS: &str = include_str!(
    "../../../../../models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3368.obj"
);
/// The ulna as the model has it (joint round 14), not the atlas's.
const ULNA: &str = biomech_arm::bone_surfaces::ULNA_OBJ;
const RADIUS: &str = include_str!("../../../assets/bones/radius.obj");
/// Standard gravity, m/s².
const GRAVITY: f64 = 9.80665;
/// Registry id of the measured strain the plot is compared with.
const CEILING_SOURCE: &str = "burr1996";
const FIRST_ANGLE: f64 = 20.0;
const LAST_ANGLE: f64 = 140.0;
const SWEEP_PERIOD: f64 = 12.0;
const HOME: Camera = Camera {
    target: [0.1, 1.0, 0.2],
    extent: [0.8, 0.8],
    azimuth: 90.0,
    elevation: 5.0,
};
/// The assumption sets, in the order of the choice.
const SETS: [&str; 3] = [
    "central: walls 3.86 (humerus) and 2.9 mm (forearm), E 17.9 GPa",
    "soft: the thinnest donor's walls, E 14 GPa",
    "stiff: the thickest donor's walls, E 22 GPa",
];

fn assumptions(choice: usize) -> BoneAssumptions {
    match choice {
        1 => BoneAssumptions::soft(),
        2 => BoneAssumptions::stiff(),
        _ => BoneAssumptions::central(),
    }
}

/// The arm with every joint but the elbow held and `mass` kilograms at the
/// grip. Without `own_weight` every body is made nearly massless, so that
/// the weight in the hand alone loads the bones.
fn loaded_arm(definition: &ArmDefinition, mass: f64, own_weight: bool) -> Result<Arm, LabError> {
    let mut definition = definition.clone();
    if !own_weight {
        for body in &mut definition.bodies {
            body.mass = 1e-9;
            body.inertia = [[1e-12, 0.0, 0.0], [0.0, 1e-12, 0.0], [0.0, 0.0, 1e-12]];
        }
    }
    let held = definition.holding(&HELD_JOINTS);
    let held = if mass > 0.0 {
        held.carrying("grip", mass).map_err(arm_error)?
    } else {
        held
    };
    Arm::assemble(held, Tendon::Rigid).map_err(arm_error)
}

/// The bones of `arm` held still at `elbow` degrees with no muscle pulling.
pub(crate) fn hold(arm: &Arm, bones: &ArmBones, elbow: f64) -> Result<BoneFrame, LabError> {
    let zero = DVector::zeros(arm.coordinates.len());
    let mut q = zero.clone();
    if let Some(index) = arm.coordinate("elbow_flexion") {
        q[index] = elbow.to_radians();
    }
    let tensions = vec![0.0; arm.model.muscles().len()];
    bones
        .analyse(arm, &q, &zero, &zero, &tensions)
        .map_err(|error| LabError::Model(error.to_string()))
}

/// The signed axial strain of larger size at each station of one segment,
/// against the station's fraction of the segment's length, in microstrain.
fn profile(
    segment: &biomech::bone::loads::BoneSegment,
    frame: &[biomech::bone::beam::StationStrain],
) -> Vec<[f64; 2]> {
    segment
        .geometry
        .stations
        .iter()
        .zip(frame)
        .filter_map(|(station, strain)| {
            strain
                .members
                .iter()
                .flatten()
                .map(|member| member.extreme())
                .max_by(|a, b| a.abs().total_cmp(&b.abs()))
                .map(|extreme| [station.fraction, 1e6 * extreme])
        })
        .collect()
}

pub(crate) struct BoneBendingLab {
    definition: ArmDefinition,
    /// The drawn arm, at its own weight, every joint free.
    atlas: Arm,
    figure: Figure,
    /// The loaded arm and its bones, rebuilt when a choice changes.
    arm: Arm,
    bones: ArmBones,
    panel: Panel,
    problem: String,
    time: f64,
}

impl BoneBendingLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let atlas = atlas_arm()?;
        let definition = atlas.definition.clone();
        let figure = Figure::new(&atlas, HOME)?;
        let panel = Panel::new()
            .range(
                "elbow",
                "Elbow: bend",
                "°",
                (FIRST_ANGLE, LAST_ANGLE, 1.0),
                90.0,
                false,
            )
            .range(
                "mass",
                "Weight in the hand",
                "kg",
                (0.0, 10.0, 0.5),
                2.0,
                false,
            )
            .choice(
                "load",
                "What loads the bones",
                &[
                    "the weight in the hand alone",
                    "the weight and the arm's own weight",
                ],
                0,
            )
            .choice("bone", "Bone walls and stiffness", &SETS, 0);
        let arm = loaded_arm(&definition, 2.0, false)?;
        let bones = ArmBones::new(&arm, &files(), BoneAssumptions::central())
            .map_err(|error| LabError::Model(error.to_string()))?;
        Ok(Self {
            definition,
            atlas,
            figure,
            arm,
            bones,
            panel,
            problem: String::new(),
            time: 0.0,
        })
    }

    fn rebuild(&mut self) {
        let choice = self.panel.get("bone").round().max(0.0) as usize;
        let built = loaded_arm(
            &self.definition,
            self.panel.get("mass"),
            self.panel.get("load") > 0.5,
        )
        .and_then(|arm| {
            let bones = ArmBones::new(&arm, &files(), assumptions(choice))
                .map_err(|error| LabError::Model(error.to_string()))?;
            Ok((arm, bones))
        });
        match built {
            Ok((arm, bones)) => {
                self.arm = arm;
                self.bones = bones;
                self.problem.clear();
            }
            Err(error) => self.problem = error.to_string(),
        }
    }

    fn angle(&self) -> f64 {
        sweep(
            self.panel.get("elbow"),
            (FIRST_ANGLE, LAST_ANGLE),
            self.time,
            SWEEP_PERIOD,
        )
    }

    /// The bones held at the lab's current angle.
    pub(crate) fn now(&self) -> Result<BoneFrame, LabError> {
        hold(&self.arm, &self.bones, self.angle())
    }

    /// The tip of the arrow drawn down from the grip for the weight in the
    /// hand: 4 mm per newton, up to 100 N.
    fn weight_tip(&self, grip: &Vector3<f64>) -> Vector3<f64> {
        let weight = self.panel.get("mass") * GRAVITY;
        grip - Vector3::new(0.0, 0.004 * weight.min(100.0), 0.0)
    }
}

fn files() -> BoneFiles<'static> {
    BoneFiles {
        humerus: HUMERUS,
        ulna: ULNA,
        radius: RADIUS,
    }
}

impl Lab for BoneBendingLab {
    fn describe(&self) -> Description {
        let mut sources = Vec::new();
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            "morgan-bone-2018",
            "Stiffness and yield strain of cortical bone.",
        );
        cite(
            &mut sources,
            "multis-simtk",
            "Thickness of the bones' cortex, on the CT of nine donors.",
        );
        cite(
            &mut sources,
            "tingart2003",
            "Thickness of the humerus's cortex on radiographs, the cross-check.",
        );
        cite(
            &mut sources,
            "drew2019",
            "Where along the bone the thick shaft wall runs.",
        );
        cite(
            &mut sources,
            CEILING_SOURCE,
            "The largest strain measured in living human bone, in vigorous running.",
        );
        cite(&mut sources, "deleva1996", "Masses of the arm's segments.");
        cite(
            &mut sources,
            "lamas2023",
            "Stiffness of the distal radioulnar joint, which joins the forearm's bones.",
        );
        cite(
            &mut sources,
            "carrillo2020",
            "Stiffness of the interosseous membrane's central band.",
        );
        cite(
            &mut sources,
            "shiode2024",
            "Where the membrane's central band attaches.",
        );
        Description {
            name: "bone-bending".into(),
            title: "How much does a bone bend?".into(),
            summary: "The humerus and the two forearm bones of the arm model held still with a \
                      weight in the hand and no muscle pulling: the strain along each shaft, \
                      worked out from the rigid skeleton's loads by treating each bone as a \
                      hollow beam, and how far the bending and twisting would move the hand. \
                      For the twist, and for how the two forearm bones share it, the forearm's \
                      bones are a frame, joined at the elbow, at the wrist's radioulnar joint \
                      and by the membrane between them, with the forearm's turning held where \
                      its joint is. The beams are straight-line theory (sections stay plane), \
                      the bones' material is uniform, and the muscles' relief of the bones is \
                      left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "strain",
                "Largest strain along each shaft",
                "fraction of the bone's length from its upper end",
                "strain (microstrain)",
            )],
            sources,
            camera: HOME,
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.figure.assets()
    }

    fn view(&self) -> Option<Camera> {
        let q = self.atlas_pose().ok()?;
        let kinematics = self.atlas.model.skeleton().kinematics(&q).ok()?;
        // The weight's arrow hangs below the hand; the view holds it so
        // that its label is on screen.
        let grip = landmark(&self.atlas, "grip", &kinematics).ok()?;
        self.figure.view_of(
            &self.atlas,
            &kinematics,
            &["humerus", "ulna", "radius", "hand"],
            &[grip, self.weight_tip(&grip)],
        )
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        if control != "elbow" {
            self.rebuild();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let angle = self.angle();
        let mut scene = Vec::new();
        let mut notice = self.problem.clone();
        let mut readouts = vec![readout("Elbow angle", angle, "°")];
        let mut plots = Vec::new();
        if let Ok(q) = self.atlas_pose() {
            if let Ok(kinematics) = self.atlas.model.skeleton().kinematics(&q) {
                if let Err(error) = self.figure.bones(&mut scene, &self.atlas, &kinematics) {
                    notice = error.to_string();
                }
                if let Ok(grip) = landmark(&self.atlas, "grip", &kinematics) {
                    let weight = self.panel.get("mass") * GRAVITY;
                    let tip = self.weight_tip(&grip);
                    scene.push(Item::Arrow {
                        from: [grip.x, grip.y, grip.z],
                        to: [tip.x, tip.y, tip.z],
                        role: crate::view::Role::Load,
                        label: format!("{weight:.1} N"),
                    });
                    if let Ok(frame) = self.now() {
                        callouts(
                            &mut scene,
                            vec![Tag {
                                text: format!(
                                    "hand {:.1} mm from where rigid bones put it",
                                    1e3 * frame.hand_error.norm()
                                ),
                                names: grip + Vector3::new(0.0, 0.01, 0.0),
                            }],
                            &[grip],
                        );
                    }
                }
            }
        }
        match self.now() {
            Ok(frame) => {
                let (h, f) = (frame.humerus_peak, frame.forearm_peak);
                let humerus = h.tension.max(-h.compression);
                let forearm = f.tension.max(-f.compression);
                readouts.push(readout(
                    "Humerus: largest shaft strain",
                    1e6 * humerus,
                    "µε",
                ));
                readouts.push(readout(
                    "Forearm: largest shaft strain",
                    1e6 * forearm,
                    "µε",
                ));
                readouts.push(readout(
                    "Forearm's largest strain ÷ the most measured in living bone",
                    forearm / IN_VIVO_CEILING,
                    "",
                ));
                readouts.push(readout(
                    "Humerus: turn of its lower end on its upper end",
                    h.rotation.to_degrees(),
                    "°",
                ));
                readouts.push(readout(
                    "Forearm: turn of the wrist end on the elbow end",
                    f.rotation.to_degrees(),
                    "°",
                ));
                readouts.push(readout(
                    "Hand moved by the bending and twisting",
                    1e3 * frame.hand_error.norm(),
                    "mm",
                ));
                readouts.push(readout("Force through the elbow", f.joint_force, "N"));
                plots.push(PlotData {
                    name: "strain".into(),
                    series: vec![
                        model_series(
                            "Humerus",
                            profile(&self.bones.humerus, &frame.humerus.strains),
                        ),
                        model_series(
                            "Ulna and radius",
                            profile(&self.bones.forearm, &frame.forearm.strains),
                        ),
                        measured_series(
                            "Most measured in living bone, running (tibia, two people)",
                            vec![[0.0, 1e6 * IN_VIVO_CEILING], [1.0, 1e6 * IN_VIVO_CEILING]],
                            CEILING_SOURCE,
                        ),
                        measured_series(
                            "The same, compression",
                            vec![[0.0, -1e6 * IN_VIVO_CEILING], [1.0, -1e6 * IN_VIVO_CEILING]],
                            CEILING_SOURCE,
                        ),
                    ],
                    cursor: None,
                });
            }
            Err(error) => notice = error.to_string(),
        }
        Frame {
            time: self.time,
            readouts,
            scene,
            plots,
            notice,
        }
    }
}

impl BoneBendingLab {
    fn atlas_pose(&self) -> Result<DVector<f64>, LabError> {
        super::support::pose(&self.atlas, &[("elbow_flexion", self.angle())])
    }
}

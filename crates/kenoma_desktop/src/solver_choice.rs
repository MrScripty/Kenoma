//! The header's choice of the tissue solver's back end: the CPU (the
//! reference) or the GPU, through `biomech::tissue::backend`.
//!
//! The GPU entry is offered only when the back end can run here: a build
//! with the `cuda` feature, an NVIDIA device and cuDSS. Otherwise it is
//! shown disabled, with the reason on hover. A change applies to every
//! pattern the solver analyses from then on, in every laboratory; the
//! starting choice is the one `KENOMA_SOLVER` makes.

use biomech::tissue::backend::{self, SolverBackend};

/// Draws the choice with its label before it, in a row laid out either
/// way; returns a problem to show when a selection is refused.
pub fn ui(ui: &mut egui::Ui) -> Option<String> {
    let right_to_left = ui.layout().prefer_right_to_left();
    if !right_to_left {
        ui.weak("Solver");
    }
    let problem = choice(ui);
    if right_to_left {
        ui.weak("Solver");
    }
    problem
}

fn choice(ui: &mut egui::Ui) -> Option<String> {
    let current = backend::selected();
    let status = backend::cuda_status();
    let mut chosen = current;
    let mut problem = None;
    egui::ComboBox::from_id_salt("solver-backend")
        .selected_text(current.label())
        .show_ui(ui, |ui| {
            for option in SolverBackend::ALL {
                let available = backend::check(option).is_ok();
                let response = ui
                    .add_enabled_ui(available, |ui| {
                        ui.selectable_value(&mut chosen, option, option.label())
                    })
                    .inner;
                match (&status, option) {
                    (Ok(device), SolverBackend::Cuda) => {
                        response.on_hover_text(format!(
                            "Sparse Cholesky on {device}, in double precision, for systems \
                             of at least {} unknowns; smaller ones stay on the CPU.",
                            backend::cuda_min_unknowns()
                        ));
                    }
                    (Err(error), SolverBackend::Cuda) => {
                        response.on_disabled_hover_text(error.to_string());
                    }
                    (_, SolverBackend::Cpu) => {
                        response.on_hover_text(
                            "Sparse Cholesky by faer on the CPU: the reference back end.",
                        );
                    }
                }
            }
        });
    if chosen != current {
        if let Err(error) = backend::select(chosen) {
            problem = Some(error.to_string());
        }
    }
    problem
}

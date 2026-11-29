//! Plots of a lab's series, drawn with `egui_plot`.
//!
//! How a series looks is decided by [`series_styles`], which follows the
//! browser viewer: exact solutions are dashed in the neutral axis colour,
//! published measurements are markers, model output is a solid line, and the
//! non-exact series take the palette colours load, force, accent, velocity in
//! turn.

use biomech_labs::view::{PlotData, PlotSpec, Role, Series, SeriesKind};
use egui_plot::{Line, LineStyle, MarkerShape, Plot, PlotPoints, Points};

use crate::theme::{color32, Palette};

/// The colours handed out, in order, to series that are not exact solutions.
pub const SERIES_ROLES: [Role; 4] = [Role::Load, Role::Force, Role::Accent, Role::Velocity];

const LINE_WIDTH: f32 = 1.8;
const DASH_LENGTH: f32 = 6.0;
const MARKER_RADIUS: f32 = 3.2;
const CURSOR_RADIUS: f32 = 3.5;
/// Grid lines closer together than `min` logical pixels are not drawn; they
/// reach full strength at `max`.
const GRID_SPACING: egui::Rangef = egui::Rangef {
    min: 18.0,
    max: 200.0,
};

/// Where a series takes its colour from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeriesColor {
    /// The neutral axis colour, shared by all exact solutions.
    Axis,
    /// A palette colour.
    Role(Role),
}

/// How a series is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeriesMark {
    SolidLine,
    DashedLine,
    Markers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeriesStyle {
    pub mark: SeriesMark,
    pub color: SeriesColor,
}

/// The style of each series of one plot, in order.
pub fn series_styles(series: &[Series]) -> Vec<SeriesStyle> {
    let mut roles = SERIES_ROLES.iter().copied().cycle();
    series
        .iter()
        .map(|series| match series.kind {
            SeriesKind::Exact => SeriesStyle {
                mark: SeriesMark::DashedLine,
                color: SeriesColor::Axis,
            },
            SeriesKind::Model | SeriesKind::Measured => SeriesStyle {
                mark: if series.kind == SeriesKind::Measured {
                    SeriesMark::Markers
                } else {
                    SeriesMark::SolidLine
                },
                // `cycle` over a non-empty array never ends.
                color: roles.next().map_or(SeriesColor::Axis, SeriesColor::Role),
            },
        })
        .collect()
}

/// The legend text of a series: its label, followed by the source id in
/// brackets when the series is published data.
pub fn legend_entry(series: &Series) -> String {
    match &series.source {
        Some(source) => format!("{} ({source})", series.label),
        None => series.label.clone(),
    }
}

fn resolve(color: SeriesColor, palette: &Palette) -> egui::Color32 {
    color32(match color {
        SeriesColor::Axis => palette.axis,
        SeriesColor::Role(role) => palette.role_hex(role),
    })
}

/// Points with both coordinates finite; the rest cannot be placed on a plot.
fn finite(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points
        .iter()
        .copied()
        .filter(|[x, y]| x.is_finite() && y.is_finite())
        .collect()
}

/// Width and height of the sample of a series drawn before its legend entry.
const KEY_SIZE: egui::Vec2 = egui::vec2(20.0, 10.0);
/// The least height left to the plot itself when a long legend takes room.
const LEAST_PLOT_HEIGHT: f32 = 40.0;

/// The legend: one row per series, in the lab's order, each a sample of how
/// the series is drawn and its [`legend_entry`] text, wrapped if the column
/// is too narrow for it. It is set outside the plot, as the browser viewer
/// sets its legend, so that it never covers a point.
fn legend(ui: &mut egui::Ui, series: &[Series], palette: &Palette) {
    ui.vertical(|ui| {
        for (series, style) in series.iter().zip(series_styles(series)) {
            let color = resolve(style.color, palette);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(KEY_SIZE, egui::Sense::hover());
                let painter = ui.painter();
                let (left, right) = (rect.left_center(), rect.right_center());
                match style.mark {
                    SeriesMark::Markers => {
                        painter.circle_filled(rect.center(), MARKER_RADIUS + 0.8, color);
                    }
                    SeriesMark::SolidLine => {
                        painter.line_segment([left, right], egui::Stroke::new(2.5, color));
                    }
                    SeriesMark::DashedLine => {
                        painter.extend(egui::Shape::dashed_line(
                            &[left, right],
                            egui::Stroke::new(2.5, color),
                            DASH_LENGTH * 0.75,
                            DASH_LENGTH * 0.6,
                        ));
                    }
                }
                ui.add(egui::Label::new(legend_entry(series)).wrap());
            });
        }
    });
}

/// Draws one plot `height` logical pixels tall, with its title above it and
/// its legend between the title and the plot.
///
/// `id` must differ between labs so the zoom of one lab's plot is not applied
/// to another's. `data` is `None` when the lab's frame has no data for this
/// plot; the empty axes are still drawn.
pub fn show(
    ui: &mut egui::Ui,
    id: impl egui::AsId,
    spec: &PlotSpec,
    data: Option<&PlotData>,
    palette: &Palette,
    height: f32,
) {
    ui.vertical(|ui| {
        ui.strong(&spec.title);
        let top = ui.cursor().top();
        if let Some(data) = data.filter(|data| !data.series.is_empty()) {
            legend(ui, &data.series, palette);
        }
        let legend_height = ui.cursor().top() - top;
        Plot::new(id)
            .height((height - legend_height).max(LEAST_PLOT_HEIGHT))
            .x_axis_label(spec.x_label.as_str())
            .y_axis_label(spec.y_label.as_str())
            // A sparse grid in the palette's grid colour, as in the browser viewer.
            .grid_color(color32(palette.axis))
            .grid_spacing(GRID_SPACING)
            .allow_scroll(false)
            .show(ui, |plot| {
                let Some(data) = data else {
                    return;
                };
                for (series, style) in data.series.iter().zip(series_styles(&data.series)) {
                    let color = resolve(style.color, palette);
                    let name = legend_entry(series);
                    let points = PlotPoints::from(finite(&series.points));
                    match style.mark {
                        SeriesMark::Markers => plot.points(
                            Points::new(name, points)
                                .shape(MarkerShape::Circle)
                                .filled(true)
                                .radius(MARKER_RADIUS)
                                .color(color),
                        ),
                        SeriesMark::SolidLine | SeriesMark::DashedLine => {
                            let line_style = if style.mark == SeriesMark::DashedLine {
                                LineStyle::Dashed {
                                    length: DASH_LENGTH,
                                }
                            } else {
                                LineStyle::Solid
                            };
                            plot.line(
                                Line::new(name, points)
                                    .width(LINE_WIDTH)
                                    .style(line_style)
                                    .color(color),
                            );
                        }
                    }
                }
                // The current state, unnamed: it has no legend entry.
                if let Some([x, y]) = data.cursor.filter(|[x, y]| x.is_finite() && y.is_finite()) {
                    plot.points(
                        Points::new("", PlotPoints::from(vec![[x, y]]))
                            .shape(MarkerShape::Circle)
                            .filled(true)
                            .radius(CURSOR_RADIUS)
                            .color(color32(palette.text)),
                    );
                }
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(kind: SeriesKind, source: Option<&str>) -> Series {
        Series {
            label: "elbow torque".into(),
            points: vec![[0.0, 0.0], [1.0, 1.0]],
            kind,
            source: source.map(Into::into),
        }
    }

    #[test]
    fn model_is_solid_exact_is_dashed_neutral_and_measured_is_markers() {
        let styles = series_styles(&[
            series(SeriesKind::Model, None),
            series(SeriesKind::Exact, None),
            series(SeriesKind::Measured, Some("murray-1995")),
        ]);
        assert_eq!(
            styles,
            [
                SeriesStyle {
                    mark: SeriesMark::SolidLine,
                    color: SeriesColor::Role(Role::Load),
                },
                SeriesStyle {
                    mark: SeriesMark::DashedLine,
                    color: SeriesColor::Axis,
                },
                // The exact series did not use up a palette colour.
                SeriesStyle {
                    mark: SeriesMark::Markers,
                    color: SeriesColor::Role(Role::Force),
                },
            ]
        );
    }

    #[test]
    fn exact_first_leaves_the_first_palette_colour_for_the_model() {
        // The time-stepping lab's plots list the exact series first.
        let styles = series_styles(&[
            series(SeriesKind::Exact, None),
            series(SeriesKind::Model, None),
        ]);
        let colors: Vec<SeriesColor> = styles.iter().map(|s| s.color).collect();
        assert_eq!(colors, [SeriesColor::Axis, SeriesColor::Role(Role::Load)]);
    }

    #[test]
    fn palette_colours_repeat_after_four_series() {
        let many: Vec<Series> = (0..6).map(|_| series(SeriesKind::Model, None)).collect();
        let colors: Vec<SeriesColor> = series_styles(&many).iter().map(|s| s.color).collect();
        assert_eq!(
            colors,
            [
                SeriesColor::Role(Role::Load),
                SeriesColor::Role(Role::Force),
                SeriesColor::Role(Role::Accent),
                SeriesColor::Role(Role::Velocity),
                SeriesColor::Role(Role::Load),
                SeriesColor::Role(Role::Force),
            ]
        );
    }

    #[test]
    fn legend_names_the_source_of_published_data() {
        assert_eq!(
            legend_entry(&series(SeriesKind::Measured, Some("murray-1995"))),
            "elbow torque (murray-1995)"
        );
        assert_eq!(
            legend_entry(&series(SeriesKind::Model, None)),
            "elbow torque"
        );
    }

    #[test]
    fn points_that_are_not_finite_are_left_out() {
        let kept = finite(&[
            [0.0, 1.0],
            [f64::NAN, 2.0],
            [3.0, f64::INFINITY],
            [4.0, 5.0],
        ]);
        assert_eq!(kept, [[0.0, 1.0], [4.0, 5.0]]);
    }
}

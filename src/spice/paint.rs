//! What a theme draws that Spotifast otherwise would not.

use std::cell::Cell;
use std::f32::consts::TAU;
use std::sync::Arc;

use egui::epaint::text::VariationCoords;
use egui::epaint::{Brush, Mesh, Vertex};
use egui::{
    Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Margin, Rect,
    Shape, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use fastframe_fonts::Weight;

use super::{Colors, Corners, Face, Panes};

/// The gap around a titled pane's border, which its name sits across.
pub const PANE_GAP: i8 = 8;
/// A record's turn, in seconds, as Turntable's stylesheet has it.
const TURN_SECONDS: f32 = 24.0;
/// How often a turning record is redrawn.
const TURN_FRAME: std::time::Duration = std::time::Duration::from_millis(33);
const STARS: u32 = 160;

thread_local! {
    // The record to turn this frame, applied once its cover has been painted.
    static SPIN: Cell<Option<(Rect, f32)>> = const { Cell::new(None) };
}

/// The side of a pane that faces its neighbour.
//[derive(Clone, Copy)]
pub enum Edge {
    Top,
    Left,
    Right,
    None,
}

/// A pane's frame, dressed as the theme sets panes apart.
pub fn pane(mut frame: Frame) -> Frame {
    let Some(active) = super::active() else {
        return frame;
    };
    match active.look.panes {
        Panes::Titled => frame = frame.outer_margin(Margin::same(PANE_GAP)),
        Panes::Floating(gap) => {
            frame = frame
                .outer_margin(Margin::same((gap / 2) as i8))
                .corner_radius(CornerRadius::same(10));
        }
        Panes::Flush | Panes::Lined(_) => {}
    }
    // The window-wide sky shows through.
    if active.look.stars {
        frame = frame.fill(Color32::TRANSPARENT);
    }
    frame
}

/// Draws what goes over a pane once its contents are in: its box and name, or
/// the rule along the side facing its neighbour. `outer` includes the margin
/// [`pane`] added.
pub fn pane_edges(ui: &egui::Ui, outer: Rect, title: &str, edge: Edge) {
    let Some(active) = super::active() else {
        return;
    };
    match active.look.panes {
        Panes::Titled => titled_box(
            ui,
            outer.shrink(f32::from(PANE_GAP) - 2.0),
            title,
            &active.colors,
        ),
        Panes::Lined(width) => {
            let width = f32::from(width);
            let inside = outer.shrink(width / 2.0);
            let line = match edge {
                Edge::Top => [inside.left_top(), inside.right_top()],
                Edge::Left => [inside.left_top(), inside.left_bottom()],
                Edge::Right => [inside.right_top(), inside.right_bottom()],
                Edge::None => return,
            };
            ui.ctx()
                .layer_painter(ui.layer_id())
                .line_segment(line, Stroke::new(width, active.colors.border));
        }
        Panes::Flush | Panes::Floating(_) => {}
    }
}

/// Reshapes everything painted to the theme's corners, in one place rather
/// than at each of the interface's rectangles.
#[derive(Default)]
pub struct Restyle;

impl egui::Plugin for Restyle {
    fn debug_name(&self) -> &'static str {
        "spice-restyle"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        let spin = SPIN.take();
        let corners = super::look().corners;
        if spin.is_none() && corners == Corners::Keep {
            return;
        }
        for clipped in &mut output.shapes {
            restyle(&mut clipped.shape, corners, spin);
        }
    }
}

fn restyle(shape: &mut Shape, corners: Corners, spin: Option<(Rect, f32)>) {
    match shape {
        Shape::Vec(shapes) => {
            for shape in shapes {
                restyle(shape, corners, spin);
            }
        }
        Shape::Rect(rect) => {
            if let Some((record, angle)) = spin
                && let Some(brush) = &rect.brush
                && (rect.rect.center() - record.center()).length() < 1.0
                && (rect.rect.width() - record.width()).abs() < 1.0
            {
                let disc = record_disc(rect.rect, brush, rect.fill, angle);
                *shape = Shape::mesh(disc);
                return;
            }
            let side = rect.rect.width().min(rect.rect.height());
            match corners {
                Corners::Keep => {}
                Corners::Square => rect.corner_radius = CornerRadius::ZERO,
                Corners::Round(radius) => {
                    // Thin rules and tracks keep their own, and so do pills
                    // and discs.
                    if side >= 20.0 {
                        let round = |corner: &mut u8| {
                            if *corner > 0 && f32::from(*corner) < side / 2.0 - 1.0 {
                                *corner = radius.min((side / 2.0) as u8);
                            }
                        };
                        let c = &mut rect.corner_radius;
                        round(&mut c.nw);
                        round(&mut c.ne);
                        round(&mut c.sw);
                        round(&mut c.se);
                    }
                }
            }
        }
        _ => {}
    }
}

/// Puts `face` ahead of Inter at every weight, leaving Inter and the system's
/// faces behind it for the characters it lacks.
pub fn add_face(fonts: &mut FontDefinitions, face: Face) {
    let scale = match face {
        Face::Inter => return,
        // Monospace runs wide; a little smaller keeps rows from cutting off.
        Face::JetBrainsMono => 0.93,
        Face::Montserrat => 0.95,
        Face::Arial => 1.0,
    };
    // Arial is the computer's own, and only Windows keeps it here.
    let arial = |file: &str| {
        std::env::var_os("WINDIR")
            .map(|dir| std::path::PathBuf::from(dir).join("Fonts").join(file))
            .and_then(|path| std::fs::read(path).ok())
    };
    for weight in Weight::ALL {
        let variable = |bytes: &'static [u8]| {
            let mut data = FontData::from_static(bytes);
            data.tweak.coords = VariationCoords::new([(b"wght", weight.value())]);
            Some(data)
        };
        let data = match face {
            Face::Inter => None,
            Face::JetBrainsMono => variable(include_bytes!("../../assets/fonts/JetBrainsMono.ttf")),
            Face::Montserrat => variable(include_bytes!("../../assets/fonts/Montserrat.ttf")),
            Face::Arial => arial(if weight.value() >= 600.0 {
                "arialbd.ttf"
            } else {
                "arial.ttf"
            })
            .map(FontData::from_owned),
        };
        let Some(mut data) = data else {
            continue;
        };
        data.tweak.scale = scale;
        let key = format!("spice-{}", weight.name());
        fonts.font_data.insert(key.clone(), Arc::new(data));
        let mut families = vec![weight.family()];
        if face == Face::JetBrainsMono && weight == Weight::Regular {
            families.push(FontFamily::Monospace);
        }
        for family in families {
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, key.clone());
        }
    }
}

/// A fixed scatter of stars over a sky fading from top to bottom.
pub fn sky(painter: &egui::Painter, rect: Rect, colors: &Colors) {
    gradient(painter, rect, colors.sky_top, colors.sky_bottom);
    // A hash of the star's number places it, so the sky holds still and
    // costs nothing to animate.
    let place = |seed: u32| {
        let mut x = seed.wrapping_mul(0x9e37_79b9);
        x = (x ^ (x >> 16)).wrapping_mul(0x85eb_ca6b);
        x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
        ((x ^ (x >> 16)) >> 8) as f32 / 16_777_216.0
    };
    for star in 0..STARS {
        let at = pos2(
            rect.left() + place(star * 4 + 1) * rect.width(),
            rect.top() + place(star * 4 + 2) * rect.height(),
        );
        let radius = 0.5 + place(star * 4 + 3);
        let color = colors.star.gamma_multiply(0.25 + 0.6 * place(star * 4 + 4));
        painter.circle_filled(at, radius, color);
    }
}

/// Shades `rect` from `top` to `bottom`.
pub fn gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    quad(painter, rect, [top, top, bottom, bottom]);
}

/// Shades `rect` from `left` to `right`.
pub fn across(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    quad(painter, rect, [left, right, right, left]);
}

fn quad(painter: &egui::Painter, rect: Rect, colors: [Color32; 4]) {
    painter.add(mesh(rect, colors));
}

/// A rectangle with a color at each corner, clockwise from the top left.
fn mesh(rect: Rect, colors: [Color32; 4]) -> Shape {
    let mut mesh = Mesh::default();
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    for (at, color) in corners.into_iter().zip(colors) {
        mesh.colored_vertex(at, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    Shape::mesh(mesh)
}

/// A terminal box around `rect` with `title` set into its top border. The
/// pane under the pointer lights up.
fn titled_box(ui: &egui::Ui, rect: Rect, title: &str, colors: &Colors) {
    let painter = ui.ctx().layer_painter(ui.layer_id());
    let hovered = ui.rect_contains_pointer(rect);
    let border = if hovered {
        colors.border_active
    } else {
        colors.border
    };
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, border), StrokeKind::Inside);
    let galley = painter.layout_no_wrap(
        title.to_owned(),
        crate::theme::regular(11.0),
        if hovered {
            colors.border_active
        } else {
            colors.header
        },
    );
    let label = Align2::LEFT_CENTER.anchor_size(rect.left_top() + vec2(10.0, 0.5), galley.size());
    painter.rect_filled(label.expand2(Vec2::new(4.0, 0.0)), 0.0, colors.page);
    painter.galley(label.min, galley, colors.header);
}

/// Turns the record painted at `rect` this frame. `key` keeps its angle, so
/// it resumes where it paused.
pub fn spin(ui: &egui::Ui, key: &str, rect: Rect, playing: bool) {
    let id = egui::Id::new(("spice-record", key));
    let now = ui.input(|input| input.time);
    let (mut angle, seen) = ui
        .ctx()
        .data(|data| data.get_temp::<(f32, f64)>(id))
        .unwrap_or((0.0, now));
    if playing {
        // A long gap, as after the window was hidden, turns it only a step.
        let step = (now - seen).clamp(0.0, 0.5) as f32;
        angle = (angle + step / TURN_SECONDS * TAU) % TAU;
        crate::theme::repaint_after(ui.ctx(), TURN_FRAME);
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, (angle, now)));
    SPIN.set(Some((rect, angle)));
}

/// A record's spindle, over its cover.
pub fn spindle(painter: &egui::Painter, rect: Rect, background: Color32) {
    painter.circle(
        rect.center(),
        rect.width() * 0.09,
        background,
        Stroke::new(1.0, Color32::from_white_alpha(120)),
    );
    painter.circle_stroke(
        rect.center(),
        rect.width() / 2.0,
        Stroke::new(1.5, Color32::from_gray(0xaa)),
    );
}

/// Nightlight's dotted ring around a round cover.
pub fn dotted_ring(painter: &egui::Painter, rect: Rect, color: Color32) {
    const DOTS: u32 = 28;
    let radius = rect.width() / 2.0 + 1.5;
    for dot in 0..DOTS {
        let angle = dot as f32 / DOTS as f32 * TAU;
        painter.circle_filled(rect.center() + radius * Vec2::angled(angle), 1.4, color);
    }
}

/// Nightlight's purple-to-pink pill behind the playing song's name.
pub fn title_pill(rect: Rect) -> Shape {
    mesh(
        rect,
        [
            Color32::from_rgb(0x7a, 0x00, 0xef),
            Color32::from_rgb(0xd7, 0x00, 0x7d),
            Color32::from_rgb(0xd7, 0x00, 0x7d),
            Color32::from_rgb(0x7a, 0x00, 0xef),
        ],
    )
}

/// The cover in `rect` as a disc turned by `angle`. egui textures a rotated
/// rectangle from where its points land, which leaves the picture upright, so
/// the points are turned here and each keeps its own part of the picture.
fn record_disc(rect: Rect, brush: &Brush, tint: Color32, angle: f32) -> Mesh {
    const SIDES: u32 = 64;
    let mut mesh = Mesh::with_texture(brush.fill_texture_id);
    let center = rect.center();
    let radius = rect.width() / 2.0;
    let turn = egui::emath::Rot2::from_angle(angle);
    let mut vertex = |offset: Vec2| {
        let share = Vec2::splat(0.5) + offset / rect.size();
        mesh.vertices.push(Vertex {
            pos: center + turn * offset,
            uv: brush.uv.min + share * brush.uv.size(),
            color: tint,
        });
    };
    vertex(Vec2::ZERO);
    for side in 0..SIDES {
        vertex(radius * Vec2::angled(side as f32 / SIDES as f32 * TAU));
    }
    for side in 0..SIDES {
        mesh.add_triangle(0, 1 + side, 1 + (side + 1) % SIDES);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_record_moves_its_points_but_not_its_picture() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), Vec2::splat(10.0));
        let brush = Brush {
            fill_texture_id: egui::TextureId::default(),
            uv: Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        };
        let still = record_disc(rect, &brush, Color32::WHITE, 0.0);
        let turned = record_disc(rect, &brush, Color32::WHITE, TAU / 4.0);
        assert!(still.is_valid() && turned.is_valid());
        // The point at the right edge goes to the bottom, with its picture.
        assert!((turned.vertices[1].pos - pos2(5.0, 10.0)).length() < 0.01);
        assert_eq!(turned.vertices[1].uv, still.vertices[1].uv);
    }
}

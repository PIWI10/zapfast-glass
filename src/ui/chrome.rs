//! WhatsApp Glass: the painted backdrop and the glass that floats over it.
//!
//! egui cannot blur what lies behind a shape, and the window stays opaque,
//! so the glass is made of layers. A dark graphite backdrop with a few very
//! faint grey halos is painted first, under everything. Cards then lay
//! the panel colour over it at partial opacity, a sheen of white easing down
//! from their top, and a rim: a hairline that is brightest along the top
//! edge and fades down the sides. The halos are smooth already, so what shows
//! through a card reads as frosted without any blur. Everything is neutral
//! grey and translucent white: no hue of its own, whatever the accent.
//!
//! Gradients are epaint's own tessellation of a rounded shape drawn in
//! white, recoloured vertex by vertex: the anti-aliased edge the tessellator
//! feathers keeps its coverage, so every gradient edge stays as smooth as a
//! plain fill's. A frame's few cards and bubbles cost a few hundred vertices.

use egui::epaint::{Mesh, Tessellator};
use egui::{Color32, CornerRadius, Margin, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};

use crate::theme::Palette;

/// Room between the cards, and between a card and the window's edges.
pub const GAP: f32 = 10.0;
/// [`GAP`] as a frame margin.
pub const GAP_MARGIN: i8 = 10;
/// Corner radius of the big cards: the rail, the list, the header, panes.
pub const CARD_RADIUS: f32 = 18.0;
/// Corner radius of a chat row's pill.
pub const ROW_RADIUS: f32 = 14.0;
/// Corner radius of a glass bubble, and of its corner toward the sender at
/// the top of a run, where WhatsApp draws its tail.
pub const BUBBLE_RADIUS: u8 = 16;
pub const BUBBLE_TAIL_RADIUS: u8 = 5;
/// How long a row's hover fades in and out.
pub const HOVER_SECONDS: f32 = 0.14;

/// How opaque the cards are: the side columns, and what floats over the
/// messages (the header and the composer), a little denser.
pub const PANEL_OPACITY: f32 = 0.52;
pub const FLOAT_OPACITY: f32 = 0.70;

/// Whether this frame is drawn as glass, for code that only has the
/// context. `ui::show` sets it before anything is drawn.
pub fn active(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(active_id()))
        .unwrap_or(false)
}

pub(super) fn set_active(ctx: &egui::Context, glassy: bool) {
    ctx.data_mut(|data| data.insert_temp(active_id(), glassy));
}

fn active_id() -> egui::Id {
    egui::Id::unique("glass-chrome-active")
}

/// The frame margin that leaves [`GAP`] on the given sides.
pub fn gap(left: bool, right: bool, top: bool, bottom: bool) -> Margin {
    let side = |on: bool| if on { GAP_MARGIN } else { 0 };
    Margin {
        left: side(left),
        right: side(right),
        top: side(top),
        bottom: side(bottom),
    }
}

/// `rect` without `margin`: where a card sits inside a panel.
pub fn inset(rect: Rect, margin: Margin) -> Rect {
    Rect::from_min_max(
        rect.min + vec2(f32::from(margin.left), f32::from(margin.top)),
        rect.max - vec2(f32::from(margin.right), f32::from(margin.bottom)),
    )
}

// ---------------------------------------------------------------------------
// Backdrop

/// One soft halo: where its centre sits as a share of the window, its
/// radius as a share of the window's longer side, its colour and how strong
/// it is at the centre.
struct Halo {
    at: Vec2,
    radius: f32,
    color: Color32,
    peak: f32,
}

fn halos() -> [Halo; 3] {
    let grey = Color32::from_gray(HALO_GREY);
    [
        // Light from the top left, over the list and the conversation's top.
        Halo {
            at: vec2(0.22, -0.08),
            radius: 0.70,
            color: grey,
            peak: 0.09,
        },
        // A fainter one rising from the bottom right corner.
        Halo {
            at: vec2(0.96, 1.06),
            radius: 0.55,
            color: grey,
            peak: 0.05,
        },
        // A breath in the middle, so the conversation never goes flat.
        Halo {
            at: vec2(0.62, 0.45),
            radius: 0.40,
            color: grey,
            peak: 0.025,
        },
    ]
}

/// The halos' neutral grey.
const HALO_GREY: u8 = 170;

/// Paints the window's backdrop over `rect`: a diagonal gradient of the
/// window colour toward graphite and the faint grey halos over it.
pub fn backdrop(painter: &egui::Painter, palette: &Palette, rect: Rect) {
    let (top, bottom) = palette.glass_base();
    let middle = top.lerp_to_gamma(bottom, 0.5);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), middle);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), middle);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
    let size = rect.width().max(rect.height());
    for halo in halos() {
        let center = rect.min + rect.size() * halo.at;
        painter.add(halo_mesh(center, size * halo.radius, halo.color, halo.peak));
    }
}

/// Rings and segments of a halo: enough that its falloff reads as a curve
/// at any window size.
const HALO_RINGS: u32 = 24;
const HALO_SEGMENTS: u32 = 96;

/// A disc of `color` that fades from `peak` at its centre to nothing at
/// `radius`, along `(1 - t²)³`, which looks Gaussian and ends exactly.
fn halo_mesh(center: Pos2, radius: f32, color: Color32, peak: f32) -> Shape {
    let mut mesh = Mesh::default();
    let at = |t: f32| {
        let fall = 1.0 - t * t;
        color.gamma_multiply(peak * fall * fall * fall)
    };
    mesh.colored_vertex(center, at(0.0));
    for ring in 1..=HALO_RINGS {
        let t = ring as f32 / HALO_RINGS as f32;
        let color = at(t);
        for segment in 0..HALO_SEGMENTS {
            let angle = segment as f32 / HALO_SEGMENTS as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(center + vec2(angle.cos(), angle.sin()) * radius * t, color);
        }
    }
    for segment in 0..HALO_SEGMENTS {
        let next = (segment + 1) % HALO_SEGMENTS;
        mesh.add_triangle(0, 1 + segment, 1 + next);
    }
    for ring in 1..HALO_RINGS {
        let inner = 1 + (ring - 1) * HALO_SEGMENTS;
        let outer = 1 + ring * HALO_SEGMENTS;
        for segment in 0..HALO_SEGMENTS {
            let next = (segment + 1) % HALO_SEGMENTS;
            mesh.add_triangle(inner + segment, outer + segment, outer + next);
            mesh.add_triangle(inner + segment, outer + next, inner + next);
        }
    }
    Shape::mesh(mesh)
}

// ---------------------------------------------------------------------------
// Gradients

/// `shape`, drawn in white, tessellated as egui would at this scale.
fn tessellated(pixels_per_point: f32, shape: Shape) -> Mesh {
    let options = egui::epaint::TessellationOptions::default();
    let mut tessellator = Tessellator::new(pixels_per_point, options, [1, 1], Vec::new());
    let mut mesh = Mesh::default();
    tessellator.tessellate_shape(shape, &mut mesh);
    mesh
}

/// `white`, a shape drawn in opaque white, with each vertex recoloured by
/// `color_at` and its anti-aliasing coverage kept.
fn shaded(pixels_per_point: f32, white: Shape, color_at: impl Fn(Pos2) -> Color32) -> Shape {
    let mut mesh = tessellated(pixels_per_point, white);
    for vertex in &mut mesh.vertices {
        let coverage = f32::from(vertex.color.a()) / 255.0;
        vertex.color = color_at(vertex.pos).gamma_multiply(coverage);
    }
    Shape::mesh(mesh)
}

/// A rounded rect filled with `color_at` of each point.
pub fn gradient_fill(
    pixels_per_point: f32,
    rect: Rect,
    radius: CornerRadius,
    color_at: impl Fn(Pos2) -> Color32,
) -> Shape {
    shaded(
        pixels_per_point,
        Shape::rect_filled(rect, radius, Color32::WHITE),
        color_at,
    )
}

/// A rounded rect's inside hairline, coloured by `color_at` of each point.
pub fn gradient_rim(
    pixels_per_point: f32,
    rect: Rect,
    radius: CornerRadius,
    width: f32,
    color_at: impl Fn(Pos2) -> Color32,
) -> Shape {
    shaded(
        pixels_per_point,
        Shape::rect_stroke(
            rect,
            radius,
            Stroke::new(width, Color32::WHITE),
            StrokeKind::Inside,
        ),
        color_at,
    )
}

/// How far down `rect` a point is, from 0 at the top to 1 at `depth` below
/// it, eased so a sheen or a rim fades out softly.
fn down(rect: Rect, depth: f32, point: Pos2) -> f32 {
    let t = ((point.y - rect.top()) / depth.max(1.0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far along `rect`'s diagonal a point is, from its top left (0) to its
/// bottom right (1).
fn diagonal(rect: Rect, point: Pos2) -> f32 {
    let span = rect.size();
    let length = span.length_sq().max(1.0);
    ((point - rect.min).dot(span) / length).clamp(0.0, 1.0)
}

/// The white rim of a piece of glass: `top` along its top edge, easing to
/// `rest` within `depth` points down its sides.
fn rim(
    pixels_per_point: f32,
    palette: &Palette,
    rect: Rect,
    radius: CornerRadius,
    (top, rest, depth): (f32, f32, f32),
) -> Shape {
    let white = |strength: f32| palette.glass_white(strength);
    gradient_rim(pixels_per_point, rect, radius, 1.0, |point| {
        white(top).lerp_to_gamma(white(rest), down(rect, depth, point))
    })
}

/// The sheen inside a piece of glass: `strength` of white at its top,
/// easing to nothing `depth` points down.
fn sheen(
    pixels_per_point: f32,
    palette: &Palette,
    rect: Rect,
    radius: CornerRadius,
    strength: f32,
    depth: f32,
) -> Shape {
    let white = palette.glass_white(strength);
    gradient_fill(pixels_per_point, rect, radius, |point| {
        white.lerp_to_gamma(Color32::TRANSPARENT, down(rect, depth, point))
    })
}

// ---------------------------------------------------------------------------
// Cards

/// A card of glass over `rect`: its body at `opacity`, the sheen, the rim,
/// and when `lifted`, a soft shadow that floats it over what is beside it.
pub fn card(
    pixels_per_point: f32,
    palette: &Palette,
    rect: Rect,
    radius: f32,
    opacity: f32,
    lifted: bool,
) -> Shape {
    if !rect.is_positive() {
        return Shape::Noop;
    }
    let corner = CornerRadius::from(radius);
    let mut shapes = Vec::with_capacity(4);
    if lifted {
        shapes.push(Shape::from(
            egui::epaint::Shadow {
                offset: [0, 10],
                blur: 30,
                spread: 0,
                color: Color32::from_black_alpha(70),
            }
            .as_shape(rect, corner),
        ));
    }
    shapes.push(Shape::rect_filled(
        rect,
        corner,
        palette.glass_card(opacity),
    ));
    let depth = (rect.height() * 0.45).min(160.0);
    shapes.push(sheen(pixels_per_point, palette, rect, corner, 0.045, depth));
    shapes.push(rim(
        pixels_per_point,
        palette,
        rect,
        corner,
        (0.20, 0.055, depth.min(70.0)),
    ));
    Shape::Vec(shapes)
}

/// A card under a panel: reserve its place before the panel draws, then
/// fill it with [`card`] once the panel's rect is known.
pub struct Slot(egui::layers::ShapeIdx);

impl Slot {
    pub fn reserve(ui: &egui::Ui) -> Self {
        Self(ui.painter().add(Shape::Noop))
    }

    /// Where the slot sits in its layer, to fill it with another shape.
    pub fn index(self) -> egui::layers::ShapeIdx {
        self.0
    }

    /// Fills the slot with a card over `panel` without `margin`.
    pub fn card(self, ui: &egui::Ui, palette: &Palette, panel: Rect, margin: Margin, opacity: f32) {
        let rect = inset(panel, margin);
        ui.painter().set(
            self.0,
            card(
                ui.ctx().pixels_per_point(),
                palette,
                rect,
                CARD_RADIUS,
                opacity,
                false,
            ),
        );
    }
}

/// A field on glass (search, the composer's pill): a little white, a rim,
/// and a brighter white edge while it has the keyboard.
pub fn field(
    pixels_per_point: f32,
    palette: &Palette,
    rect: Rect,
    radius: f32,
    focused: bool,
) -> Shape {
    let corner = CornerRadius::from(radius);
    let mut shapes = vec![Shape::rect_filled(
        rect,
        corner,
        palette.glass_white(if focused { 0.085 } else { 0.055 }),
    )];
    shapes.push(rim(
        pixels_per_point,
        palette,
        rect,
        corner,
        (0.16, 0.05, rect.height() * 0.8),
    ));
    if focused {
        shapes.push(Shape::rect_stroke(
            rect,
            corner,
            Stroke::new(1.0, palette.glass_white(0.24)),
            StrokeKind::Inside,
        ));
    }
    Shape::Vec(shapes)
}

// ---------------------------------------------------------------------------
// Rows

/// The pill behind a chat-list row or a rail destination: `hover` (0 to 1,
/// eased) of a white tint under the pointer, and for the selected one a
/// denser white, fading from its left, with a brighter rim.
pub fn row_pill(
    pixels_per_point: f32,
    palette: &Palette,
    rect: Rect,
    radius: f32,
    selected: bool,
    hover: f32,
) -> Shape {
    let corner = CornerRadius::from(radius);
    let mut shapes = Vec::with_capacity(3);
    if selected {
        let start = palette.glass_white(0.11 + 0.03 * hover);
        let end = palette.glass_white(0.055 + 0.03 * hover);
        shapes.push(gradient_fill(pixels_per_point, rect, corner, |point| {
            let t = ((point.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
            start.lerp_to_gamma(end, t)
        }));
        shapes.push(rim(
            pixels_per_point,
            palette,
            rect,
            corner,
            (0.26, 0.07, rect.height() * 0.7),
        ));
    } else if hover > 0.0 {
        shapes.push(Shape::rect_filled(
            rect,
            corner,
            palette.glass_white(0.05 * hover),
        ));
        shapes.push(rim(
            pixels_per_point,
            palette,
            rect,
            corner,
            (0.12 * hover, 0.03 * hover, rect.height() * 0.8),
        ));
    }
    Shape::Vec(shapes)
}

/// How far a row's hover has faded in, 0 to 1, following `hovered`.
pub fn hover(ctx: &egui::Context, id: egui::Id, hovered: bool) -> f32 {
    let t = ctx.animate_bool_with_time(id.with("glass-hover"), hovered, HOVER_SECONDS);
    t * t * (3.0 - 2.0 * t)
}

// ---------------------------------------------------------------------------
// Bubbles

/// A message bubble of glass: incoming ones white over the backdrop, our own
/// dark slate grey, both with a sheen and a rim and lifted a little.
pub fn bubble(
    pixels_per_point: f32,
    palette: &Palette,
    rect: Rect,
    corners: CornerRadius,
    own: bool,
) -> Shape {
    let mut shapes = Vec::with_capacity(4);
    shapes.push(Shape::from(
        egui::epaint::Shadow {
            offset: [0, 3],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(if own { 70 } else { 40 }),
        }
        .as_shape(rect, corners),
    ));
    if own {
        let (start, end) = palette.glass_bubble_out();
        shapes.push(gradient_fill(pixels_per_point, rect, corners, |point| {
            start.lerp_to_gamma(end, diagonal(rect, point))
        }));
        shapes.push(sheen(
            pixels_per_point,
            palette,
            rect,
            corners,
            0.10,
            (rect.height() * 0.6).min(48.0),
        ));
        shapes.push(rim(
            pixels_per_point,
            palette,
            rect,
            corners,
            (0.30, 0.07, (rect.height() * 0.7).min(40.0)),
        ));
    } else {
        shapes.push(Shape::rect_filled(
            rect,
            corners,
            palette.glass_white(crate::theme::GLASS_BUBBLE_IN),
        ));
        shapes.push(sheen(
            pixels_per_point,
            palette,
            rect,
            corners,
            0.035,
            (rect.height() * 0.6).min(48.0),
        ));
        shapes.push(rim(
            pixels_per_point,
            palette,
            rect,
            corners,
            (0.18, 0.05, (rect.height() * 0.7).min(40.0)),
        ));
    }
    Shape::Vec(shapes)
}

/// A glass bubble's corners: round, but for a small one toward the sender
/// on the first bubble of a run, where WhatsApp draws its tail.
pub fn bubble_corners(tail: Option<super::widgets::Side>) -> CornerRadius {
    let mut corners = CornerRadius::same(BUBBLE_RADIUS);
    match tail {
        Some(super::widgets::Side::Left) => corners.nw = BUBBLE_TAIL_RADIUS,
        Some(super::widgets::Side::Right) => corners.ne = BUBBLE_TAIL_RADIUS,
        None => {}
    }
    corners
}

// ---------------------------------------------------------------------------
// Avatars

/// The ring around an avatar of `radius`: a thin band of translucent white,
/// a little clear of the picture, brightest at the top left as if lit from
/// there, at `strength`.
pub fn avatar_ring(
    pixels_per_point: f32,
    palette: &Palette,
    center: Pos2,
    radius: f32,
    strength: f32,
) -> Shape {
    const SEGMENTS: u32 = 72;
    let width = if radius >= 18.0 { 1.6 } else { 1.2 };
    let inner = radius + if radius >= 18.0 { 2.4 } else { 1.8 };
    let outer = inner + width;
    let feather = 1.0 / pixels_per_point;
    let lit = palette.glass_white(0.34);
    let shade = palette.glass_white(0.10);
    let mut mesh = Mesh::default();
    let radii = [inner - feather, inner, outer, outer + feather];
    for segment in 0..SEGMENTS {
        let angle = segment as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        // Brightest at the top left, dimmest at the bottom right.
        let toward = (1.0 - (angle - std::f32::consts::FRAC_PI_4).cos()) / 2.0;
        let color = shade.lerp_to_gamma(lit, toward).gamma_multiply(strength);
        let direction = vec2(angle.cos(), angle.sin());
        for (index, ring) in radii.iter().enumerate() {
            let shade = if index == 0 || index == 3 {
                Color32::TRANSPARENT
            } else {
                color
            };
            mesh.colored_vertex(center + direction * *ring, shade);
        }
    }
    for segment in 0..SEGMENTS {
        let next = (segment + 1) % SEGMENTS;
        for band in 0..3 {
            let a = segment * 4 + band;
            let b = next * 4 + band;
            mesh.add_triangle(a, b, b + 1);
            mesh.add_triangle(a, b + 1, a + 1);
        }
    }
    Shape::mesh(mesh)
}

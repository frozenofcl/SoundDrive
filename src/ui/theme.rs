use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke};

/// Default and minimum Windows desktop dimensions.
pub const WINDOW_WIDTH: f32 = 1000.0;
pub const WINDOW_HEIGHT: f32 = 632.0;
pub const MIN_WINDOW_WIDTH: f32 = 860.0;
pub const MIN_WINDOW_HEIGHT: f32 = 560.0;
pub const LEFT_RACK_WIDTH: f32 = 348.0;

/// Strict black-and-white monochrome studio surface palette.
pub const BG_CHASSIS: Color32 = Color32::from_rgb(8, 8, 10);
pub const BG_TOOLBAR: Color32 = Color32::from_rgb(12, 12, 14);
pub const BG_CARD: Color32 = Color32::from_rgb(17, 17, 20);
pub const BG_RECESSED: Color32 = Color32::from_rgb(10, 10, 12);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(26, 26, 31);
pub const BG_HOVER: Color32 = Color32::from_rgb(38, 38, 45);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(34, 34, 41);
pub const BORDER_ACCENT: Color32 = Color32::from_rgb(66, 66, 76);

/// Monochrome high-contrast accents (pure white primary, silver glow, slate cut).
pub const ACCENT_PRIMARY: Color32 = Color32::from_rgb(255, 255, 255);
pub const ACCENT_GLOW: Color32 = Color32::from_rgb(232, 232, 238);
pub const ACCENT_MID: Color32 = Color32::from_rgb(164, 164, 176);
pub const ACCENT_CUT: Color32 = Color32::from_rgb(106, 106, 118);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 248, 250);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(164, 164, 176);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(102, 102, 114);

/// Shorthand helper avoiding `f32`/`f64` float literal ambiguity on `Stroke::new`.
pub fn stroke(width: f32, color: Color32) -> Stroke {
    Stroke::new(width, color)
}

/// Applies strict black-and-white studio styling to the egui context.
pub fn configure_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.override_text_color = Some(TEXT_PRIMARY);
    style.visuals.panel_fill = BG_CHASSIS;
    style.visuals.window_fill = BG_CARD;
    style.visuals.window_stroke = stroke(1.0, BORDER_ACCENT);
    style.visuals.window_corner_radius = CornerRadius::same(12);
    style.visuals.extreme_bg_color = BG_RECESSED;
    style.visuals.faint_bg_color = BG_ELEVATED;
    style.visuals.slider_trailing_fill = true;

    style.visuals.widgets.noninteractive.bg_fill = BG_CARD;
    style.visuals.widgets.noninteractive.bg_stroke = stroke(1.0, BORDER_SUBTLE);
    style.visuals.widgets.noninteractive.fg_stroke = stroke(1.0, TEXT_SECONDARY);
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    style.visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    style.visuals.widgets.inactive.bg_stroke = stroke(1.0, BORDER_SUBTLE);
    style.visuals.widgets.inactive.fg_stroke = stroke(1.2, TEXT_PRIMARY);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(7);

    style.visuals.widgets.hovered.bg_fill = BG_HOVER;
    style.visuals.widgets.hovered.bg_stroke = stroke(1.0, ACCENT_MID);
    style.visuals.widgets.hovered.fg_stroke = stroke(1.5, TEXT_PRIMARY);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(7);

    style.visuals.widgets.active.bg_fill = Color32::from_rgb(56, 56, 66);
    style.visuals.widgets.active.bg_stroke = stroke(1.0, ACCENT_PRIMARY);
    style.visuals.widgets.active.fg_stroke = stroke(1.5, TEXT_PRIMARY);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(7);

    style.visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 42);
    style.visuals.selection.stroke = stroke(1.0, ACCENT_PRIMARY);

    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    ctx.set_style(style);
}

/// Standard elevated monochrome card container used across console sections.
pub fn card_frame(margin: Margin) -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(stroke(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(margin)
}

/// Linearly interpolates between two colors.
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

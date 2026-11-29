use super::theme::{
    stroke, ACCENT_PRIMARY, BG_CHASSIS, BG_ELEVATED, BG_HOVER, BORDER_SUBTLE, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Response, Sense, Vec2};

const SOUNDDRIVE_LOGO_PNG: &[u8] = include_bytes!("../../SoundDrive.png");

/// Crops the tight bounding box of the SD monogram in `SoundDrive.png` and extracts an
/// anti-aliased pure-white transparent logo `(width, height, rgba)` for the dark toolbar.
pub fn build_toolbar_logo_rgba(target_h: u32) -> (u32, u32, Vec<u8>) {
    let src = image::load_from_memory(SOUNDDRIVE_LOGO_PNG)
        .expect("embedded SoundDrive.png must decode")
        .to_rgba8();

    let (sw, sh) = src.dimensions();
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (sw, sh, 0u32, 0u32);
    for y in 0..sh {
        for x in 0..sw {
            let p = src.get_pixel(x, y);
            let luma = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
            if luma < 180.0 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }

    let pad = 16u32;
    let cx0 = min_x.saturating_sub(pad);
    let cy0 = min_y.saturating_sub(pad);
    let cx1 = (max_x + pad).min(sw - 1);
    let cy1 = (max_y + pad).min(sh - 1);
    let cw = (cx1 - cx0 + 1).max(1);
    let ch = (cy1 - cy0 + 1).max(1);

    let cropped = image::imageops::crop_imm(&src, cx0, cy0, cw, ch).to_image();
    let target_w = ((cw as f32 / ch as f32) * target_h as f32).round().max(1.0) as u32;
    let resized = image::imageops::resize(
        &cropped,
        target_w,
        target_h,
        image::imageops::FilterType::Lanczos3,
    );

    let mut rgba = vec![0u8; (target_w * target_h * 4) as usize];
    for y in 0..target_h {
        for x in 0..target_w {
            let px = resized.get_pixel(x, y);
            let luma = 0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32;
            let alpha = ((205.0 - luma) / 160.0).clamp(0.0, 1.0);
            let idx = ((y * target_w + x) * 4) as usize;
            rgba[idx] = 250;
            rgba[idx + 1] = 250;
            rgba[idx + 2] = 252;
            rgba[idx + 3] = (alpha * 255.0).round() as u8;
        }
    }

    (target_w, target_h, rgba)
}

/// Renders a crisp 64x64 black-and-white rounded Windows taskbar/window icon from `SoundDrive.png`.
pub fn build_brand_badge_rgba(size: u32) -> Vec<u8> {
    let decoded = image::load_from_memory(SOUNDDRIVE_LOGO_PNG)
        .expect("embedded SoundDrive.png must decode")
        .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
        .to_rgba8();

    let s = size as f32;
    let half = (s - 1.0) * 0.5;
    let corner_r = s * 0.22;
    let inner_half = half - corner_r;
    let mut out = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let px = decoded.get_pixel(x, y);
            let luma = 0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32;
            let sd_mask = ((205.0 - luma) / 160.0).clamp(0.0, 1.0);

            let dx = (x as f32 - half).abs() - inner_half;
            let dy = (y as f32 - half).abs() - inner_half;
            let outside = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - corner_r;
            let edge_alpha = (0.75 - outside).clamp(0.0, 1.0);
            if edge_alpha <= 0.0 {
                continue;
            }

            // Pure black obsidian badge with crisp white border and white SD monogram
            let vt = y as f32 / (s - 1.0).max(1.0);
            let mut base = 18.0 - vt * 8.0;
            if outside > -1.5 {
                base = 232.0;
            }

            let val = (base + (252.0 - base) * sd_mask).round() as u8;
            let idx = ((y * size + x) * 4) as usize;
            out[idx] = val;
            out[idx + 1] = val;
            out[idx + 2] = val;
            out[idx + 3] = (edge_alpha * 255.0).round() as u8;
        }
    }

    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    Close,
    Headphones,
    Speakers,
    Optical,
    SwitchArrows,
    ChevronLeft,
    ChevronRight,
    Save,
    Reset,
    Trash,
}

/// Draws a crisp monochrome vector icon inside `rect`.
pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: IconKind, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke_w = (s * 0.18).clamp(1.25_f32, 2.1_f32);
    let line_stroke = stroke(stroke_w, color);

    match icon {
        IconKind::Close => {
            let d = s * 0.5;
            painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], line_stroke);
            painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], line_stroke);
        }
        IconKind::Headphones => {
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    let ang = std::f32::consts::PI + t * std::f32::consts::PI;
                    Pos2::new(c.x + ang.cos() * s * 0.68, c.y + s * 0.05 + ang.sin() * s * 0.68)
                })
                .collect();
            painter.add(egui::Shape::line(pts, line_stroke));
            let cup_size = Vec2::new(s * 0.34, s * 0.62);
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(c.x - s * 0.64, c.y + s * 0.32), cup_size),
                2.5,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(c.x + s * 0.64, c.y + s * 0.32), cup_size),
                2.5,
                color,
            );
        }
        IconKind::Speakers => {
            let cone = vec![
                Pos2::new(c.x - s * 0.65, c.y - s * 0.25),
                Pos2::new(c.x - s * 0.3, c.y - s * 0.25),
                Pos2::new(c.x + s * 0.08, c.y - s * 0.58),
                Pos2::new(c.x + s * 0.08, c.y + s * 0.58),
                Pos2::new(c.x - s * 0.3, c.y + s * 0.25),
                Pos2::new(c.x - s * 0.65, c.y + s * 0.25),
            ];
            painter.add(egui::Shape::convex_polygon(cone, color, egui::Stroke::NONE));
            for r in [0.42_f32, 0.72] {
                let arc: Vec<Pos2> = (0..=10)
                    .map(|i| {
                        let t = i as f32 / 10.0;
                        let ang = -0.75 + t * 1.5;
                        Pos2::new(c.x + s * 0.05 + ang.cos() * s * r, c.y + ang.sin() * s * r)
                    })
                    .collect();
                painter.add(egui::Shape::line(arc, line_stroke));
            }
        }
        IconKind::Optical => {
            painter.circle_stroke(c, s * 0.65, line_stroke);
            painter.circle_filled(c, s * 0.26, color);
        }
        IconKind::SwitchArrows => {
            let top_y = c.y - s * 0.26;
            let bot_y = c.y + s * 0.26;
            painter.line_segment([Pos2::new(c.x - s * 0.65, top_y), Pos2::new(c.x + s * 0.65, top_y)], line_stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.32, top_y - s * 0.25), Pos2::new(c.x + s * 0.65, top_y)], line_stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.32, top_y + s * 0.25), Pos2::new(c.x + s * 0.65, top_y)], line_stroke);

            painter.line_segment([Pos2::new(c.x - s * 0.65, bot_y), Pos2::new(c.x + s * 0.65, bot_y)], line_stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.32, bot_y - s * 0.25), Pos2::new(c.x - s * 0.65, bot_y)], line_stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.32, bot_y + s * 0.25), Pos2::new(c.x - s * 0.65, bot_y)], line_stroke);
        }
        IconKind::ChevronLeft => {
            painter.line_segment([Pos2::new(c.x + s * 0.28, c.y - s * 0.5), Pos2::new(c.x - s * 0.28, c.y)], line_stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.28, c.y), Pos2::new(c.x + s * 0.28, c.y + s * 0.5)], line_stroke);
        }
        IconKind::ChevronRight => {
            painter.line_segment([Pos2::new(c.x - s * 0.28, c.y - s * 0.5), Pos2::new(c.x + s * 0.28, c.y)], line_stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.28, c.y), Pos2::new(c.x - s * 0.28, c.y + s * 0.5)], line_stroke);
        }
        IconKind::Save => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 1.3));
            painter.rect_stroke(r, 2.0, line_stroke, egui::StrokeKind::Middle);
            let top = Rect::from_min_max(
                Pos2::new(r.left() + s * 0.28, r.top()),
                Pos2::new(r.right() - s * 0.28, r.top() + s * 0.48),
            );
            painter.rect_stroke(top, 1.0, line_stroke, egui::StrokeKind::Middle);
            let bot = Rect::from_min_max(
                Pos2::new(r.left() + s * 0.26, r.bottom() - s * 0.48),
                Pos2::new(r.right() - s * 0.26, r.bottom()),
            );
            painter.rect_filled(bot, 1.0, color);
        }
        IconKind::Reset => {
            let pts: Vec<Pos2> = (0..=18)
                .map(|i| {
                    let t = i as f32 / 18.0;
                    let ang = -0.35 + t * std::f32::consts::PI * 1.55;
                    Pos2::new(c.x + ang.cos() * s * 0.58, c.y + ang.sin() * s * 0.58)
                })
                .collect();
            painter.add(egui::Shape::line(pts, line_stroke));
            let head = Pos2::new(c.x + (-0.35_f32).cos() * s * 0.58, c.y + (-0.35_f32).sin() * s * 0.58);
            painter.line_segment([head, head + Vec2::new(-s * 0.34, -s * 0.04)], line_stroke);
            painter.line_segment([head, head + Vec2::new(-s * 0.02, -s * 0.34)], line_stroke);
        }
        IconKind::Trash => {
            painter.line_segment([Pos2::new(c.x - s * 0.6, c.y - s * 0.42), Pos2::new(c.x + s * 0.6, c.y - s * 0.42)], line_stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.24, c.y - s * 0.65), Pos2::new(c.x + s * 0.24, c.y - s * 0.65)], line_stroke);
            let bin = Rect::from_min_max(
                Pos2::new(c.x - s * 0.46, c.y - s * 0.32),
                Pos2::new(c.x + s * 0.46, c.y + s * 0.64),
            );
            painter.rect_stroke(bin, 1.5, line_stroke, egui::StrokeKind::Middle);
        }
    }
}

/// Renders a monochrome rounded icon button with subtle hover/active ring.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: IconKind,
    size: f32,
    active: bool,
    accent: Option<Color32>,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hovered = response.hovered();

    if hovered || active {
        let bg = if active { ACCENT_PRIMARY } else { BG_HOVER };
        let border = if active { ACCENT_PRIMARY } else { BORDER_SUBTLE };
        ui.painter().rect(
            rect,
            CornerRadius::same(7),
            bg,
            stroke(1.0, border),
            egui::StrokeKind::Middle,
        );
    }

    let icon_color = if active {
        BG_CHASSIS
    } else if hovered {
        accent.unwrap_or(TEXT_PRIMARY)
    } else {
        accent.unwrap_or(TEXT_SECONDARY)
    };

    let icon_rect = rect.shrink(size * 0.22);
    paint_icon(ui.painter(), icon_rect, icon, icon_color);

    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.on_hover_text(tooltip)
}

/// Inverted-contrast monochrome pill button (solid pure white when active, dark slate when inactive).
pub fn pill_button(ui: &mut egui::Ui, label: &str, active: bool, _accent: Color32) -> Response {
    let fill = if active { ACCENT_PRIMARY } else { BG_ELEVATED };
    let border_stroke = stroke(1.0, if active { ACCENT_PRIMARY } else { BORDER_SUBTLE });
    let text_color = if active { BG_CHASSIS } else { TEXT_SECONDARY };
    let resp = ui.add(
        egui::Button::new(egui::RichText::new(label).size(11.0).strong().color(text_color))
            .fill(fill)
            .stroke(border_stroke)
            .corner_radius(CornerRadius::same(6)),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::{build_brand_badge_rgba, build_toolbar_logo_rgba};

    #[test]
    fn brand_badge_decodes_and_shapes_rounded_icon() {
        let size = 64u32;
        let rgba = build_brand_badge_rgba(size);
        assert_eq!(rgba.len(), (size * size * 4) as usize);
        assert_eq!(rgba[3], 0);
        let mid = (((size / 2) * size + (size / 2)) * 4) as usize;
        assert_eq!(rgba[mid + 3], 255);
    }

    #[test]
    fn toolbar_logo_extracts_cropped_white_monogram() {
        let (w, h, rgba) = build_toolbar_logo_rgba(24);
        assert_eq!(h, 24);
        assert!(w > h);
        assert_eq!(rgba.len(), (w * h * 4) as usize);
        assert!(rgba.chunks_exact(4).any(|px| px[3] > 200 && px[0] > 240));
    }
}

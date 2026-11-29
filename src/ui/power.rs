use super::icons::pill_button;
use super::theme::{
    card_frame, lerp_color, stroke, ACCENT_GLOW, ACCENT_MID, ACCENT_PRIMARY, BG_ELEVATED,
    BG_RECESSED, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::dsp::DspEngine;
use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, Sense, Vec2};

/// Renders the monochrome precision rotary Power Core and stereo peak-hold output telemetry.
pub fn render_power_hero(ui: &mut egui::Ui, dsp: &mut DspEngine) {
    card_frame(Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());

        let total_w = ui.available_width();
        let orb_col_w = 106.0;
        let meters_col_w = (total_w - orb_col_w - 12.0).max(140.0);

        ui.horizontal(|ui| {
            // Left: Precision Rotary Power Core
            ui.allocate_ui_with_layout(
                Vec2::new(orb_col_w, 108.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    let orb_size = 76.0;
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::splat(orb_size), Sense::click());

                    if response.clicked() {
                        dsp.power = !dsp.power;
                    }
                    if response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }

                    let painter = ui.painter();
                    let center = rect.center();
                    let active_t = dsp.power_anim;
                    let hover_boost = if response.hovered() { 0.18 } else { 0.0 };
                    let pulse = if dsp.is_processing() {
                        0.5 + 0.5 * (dsp.anim_phase * 0.9).sin()
                    } else {
                        0.0
                    };

                    // Subtle white radial luminance halo when active
                    if active_t > 0.01 {
                        for (radius, base_alpha) in [(37.0, 12.0), (33.0, 22.0), (29.0, 34.0)] {
                            let alpha = ((base_alpha + pulse * 10.0 + hover_boost * 24.0) * active_t)
                                .clamp(0.0, 255.0) as u8;
                            painter.circle_filled(
                                center,
                                radius,
                                Color32::from_rgba_unmultiplied(255, 255, 255, alpha),
                            );
                        }
                    }

                    // 24 precision degree ticks around outer bezel
                    let tick_count = 24;
                    for i in 0..tick_count {
                        let angle = (i as f32 / tick_count as f32) * std::f32::consts::TAU;
                        let r0 = 33.0;
                        let r1 = if i % 6 == 0 { 36.5 } else { 35.0 };
                        let tick_alpha = if dsp.is_processing() {
                            (65.0 + 70.0 * active_t) as u8
                        } else {
                            42
                        };
                        painter.line_segment(
                            [
                                center + Vec2::new(angle.cos() * r0, angle.sin() * r0),
                                center + Vec2::new(angle.cos() * r1, angle.sin() * r1),
                            ],
                            stroke(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, tick_alpha)),
                        );
                    }

                    let button_r = 26.5;
                    let cap_off = Color32::from_rgb(18, 18, 22);
                    let cap_on = Color32::from_rgb(34, 34, 40);
                    painter.circle_filled(center, button_r, lerp_color(cap_off, cap_on, active_t));

                    let ring_off = if response.hovered() {
                        Color32::from_rgb(130, 130, 142)
                    } else {
                        Color32::from_rgb(66, 66, 76)
                    };
                    let ring_on = if dsp.ab_bypass && dsp.power {
                        ACCENT_MID
                    } else {
                        lerp_color(ACCENT_GLOW, ACCENT_PRIMARY, pulse * 0.5 + hover_boost)
                    };
                    let ring_color = if dsp.power {
                        lerp_color(ring_off, ring_on, active_t.max(0.45))
                    } else {
                        ring_off
                    };
                    painter.circle_stroke(center, button_r, stroke(2.2, ring_color));

                    // IEC 5009 monochrome power symbol
                    let sym_color = if !dsp.power {
                        TEXT_MUTED
                    } else if dsp.ab_bypass {
                        ACCENT_MID
                    } else {
                        lerp_color(TEXT_SECONDARY, ACCENT_PRIMARY, active_t)
                    };
                    let sym_stroke = stroke(2.4, sym_color);
                    painter.line_segment(
                        [center - Vec2::new(0.0, 12.0), center - Vec2::new(0.0, 2.5)],
                        sym_stroke,
                    );

                    let arc_r = 11.0;
                    let start_a = -std::f32::consts::FRAC_PI_2 + 0.58;
                    let end_a = start_a + std::f32::consts::TAU - 1.16;
                    let arc_pts: Vec<Pos2> = (0..=28)
                        .map(|i| {
                            let t = i as f32 / 28.0;
                            let a = start_a + t * (end_a - start_a);
                            center + Vec2::new(a.cos() * arc_r, a.sin() * arc_r)
                        })
                        .collect();
                    painter.add(egui::Shape::line(arc_pts, sym_stroke));

                    ui.add_space(4.0);
                    let (status_text, status_color) = if !dsp.power {
                        ("OFF", TEXT_MUTED)
                    } else if dsp.ab_bypass {
                        ("BYPASSED", ACCENT_MID)
                    } else {
                        ("ACTIVE", ACCENT_PRIMARY)
                    };
                    ui.label(
                        egui::RichText::new(status_text)
                            .size(10.0)
                            .strong()
                            .color(status_color),
                    );
                },
            );

            ui.add_space(4.0);

            // Right: Peak-hold 18-segment L/R meters + dBFS readout + 2x2 parameter chips
            ui.allocate_ui_with_layout(
                Vec2::new(meters_col_w, 108.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("OUTPUT")
                                .size(9.5)
                                .strong()
                                .color(TEXT_MUTED),
                        );
                        let db_text = if dsp.power {
                            format!("{:+.1} dBFS", dsp.output_dbfs())
                        } else {
                            "-inf dBFS".to_string()
                        };
                        ui.label(
                            egui::RichText::new(db_text)
                                .size(9.5)
                                .monospace()
                                .color(TEXT_SECONDARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let ab_lbl = if dsp.ab_bypass { "DRY" } else { "A/B" };
                            let resp = pill_button(ui, ab_lbl, dsp.ab_bypass, ACCENT_PRIMARY);
                            if resp.clicked() {
                                dsp.ab_bypass = !dsp.ab_bypass;
                            }
                            resp.on_hover_text("Toggle instant A/B dry bypass (Shortcut: B)");
                        });
                    });

                    ui.add_space(4.0);
                    render_led_meter(ui, "L", dsp.level_l, dsp.peak_l, meters_col_w);
                    ui.add_space(4.0);
                    render_led_meter(ui, "R", dsp.level_r, dsp.peak_r, meters_col_w);
                    ui.add_space(10.0);

                    let gain_text = if dsp.master_gain.abs() < 0.05 {
                        "0.0 dB".to_string()
                    } else {
                        format!("{:+.1} dB", dsp.master_gain)
                    };
                    let norm_pct = (dsp.normalization * 100.0).round() as i32;
                    let bal_str = if dsp.balance.abs() < 0.03 {
                        "CTR".to_string()
                    } else if dsp.balance < 0.0 {
                        format!("L{:.0}%", (-dsp.balance * 100.0).round())
                    } else {
                        format!("R{:.0}%", (dsp.balance * 100.0).round())
                    };

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        render_telemetry_chip(ui, "GAIN", &gain_text);
                        render_telemetry_chip(ui, "Q", &format!("{:.1}", dsp.filter_q));
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        render_telemetry_chip(ui, "NORM", &format!("{norm_pct}%"));
                        render_telemetry_chip(ui, "BAL", &bal_str);
                    });
                },
            );
        });
    });
}

fn render_led_meter(ui: &mut egui::Ui, channel: &str, level: f32, peak: f32, width: f32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.add_sized(
            [11.0, 10.0],
            egui::Label::new(egui::RichText::new(channel).size(9.5).strong().color(TEXT_SECONDARY)),
        );
        let bar_w = (width - 18.0).max(40.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 8.0), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, 3.0, BG_RECESSED);

        let segments = 18usize;
        let gap = 1.8;
        let seg_w = (rect.width() - gap * (segments - 1) as f32) / segments as f32;
        let lit = (level * segments as f32).round() as usize;
        let peak_idx = ((peak * segments as f32).round() as usize)
            .saturating_sub(1)
            .min(segments - 1);

        for i in 0..segments {
            let x = rect.left() + i as f32 * (seg_w + gap);
            let seg_rect = Rect::from_min_size(Pos2::new(x, rect.top() + 1.0), Vec2::new(seg_w, 6.0));
            let is_peak_cap = peak > 0.04 && i == peak_idx;

            let color = if is_peak_cap {
                ACCENT_PRIMARY
            } else if i < lit {
                let t = i as f32 / (segments - 1) as f32;
                lerp_color(Color32::from_rgb(138, 138, 150), ACCENT_PRIMARY, t)
            } else {
                BG_ELEVATED
            };
            painter.rect_filled(seg_rect, 1.2, color);
        }
    });
}

fn render_telemetry_chip(ui: &mut egui::Ui, label: &str, value: &str) {
    let label_galley = ui.painter().layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(8.5),
        TEXT_MUTED,
    );
    let value_galley = ui.painter().layout_no_wrap(
        value.to_string(),
        egui::FontId::proportional(9.5),
        TEXT_PRIMARY,
    );

    let pad_x = 6.0;
    let pad_y = 2.5;
    let gap = 4.0;
    let w = pad_x * 2.0 + label_galley.size().x + gap + value_galley.size().x;
    let h = pad_y * 2.0 + label_galley.size().y.max(value_galley.size().y);

    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(5),
        BG_RECESSED,
        stroke(1.0, BORDER_SUBTLE),
        egui::StrokeKind::Middle,
    );

    let ly = rect.center().y - label_galley.size().y * 0.5;
    let vx = rect.left() + pad_x + label_galley.size().x + gap;
    let vy = rect.center().y - value_galley.size().y * 0.5;
    painter.galley(Pos2::new(rect.left() + pad_x, ly), label_galley, TEXT_MUTED);
    painter.galley(Pos2::new(vx, vy), value_galley, TEXT_PRIMARY);
}

/// Renders a crisp monochrome horizontal fader used in Enhancement and Settings.
pub fn precision_horizontal_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    default_reset: f32,
    step: f32,
    active: bool,
    bipolar: bool,
) -> egui::Response {
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(0.001);

    let desired = Vec2::new(ui.available_width(), 20.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());

    let track_h = 5.0;
    let pad_x = 8.0;
    let track_rect = Rect::from_min_max(
        Pos2::new(rect.left() + pad_x, rect.center().y - track_h * 0.5),
        Pos2::new(rect.right() - pad_x, rect.center().y + track_h * 0.5),
    );

    if response.double_clicked() {
        *value = default_reset.clamp(min, max);
    } else if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let t = ((pos.x - track_rect.left()) / track_rect.width()).clamp(0.0, 1.0);
            let raw = min + t * span;
            let snapped = (raw / step).round() * step;
            *value = snapped.clamp(min, max);
        }
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_y.abs() > 0.5 {
            let dir = if scroll_y > 0.0 { 1.0 } else { -1.0 };
            *value = (*value + dir * step).clamp(min, max);
        }
    }

    let painter = ui.painter();
    painter.rect(
        track_rect,
        CornerRadius::same(2),
        BG_RECESSED,
        stroke(1.0, BORDER_SUBTLE),
        egui::StrokeKind::Middle,
    );

    for frac in [0.25_f32, 0.5, 0.75] {
        let tx = track_rect.left() + frac * track_rect.width();
        painter.line_segment(
            [Pos2::new(tx, track_rect.top() + 1.0), Pos2::new(tx, track_rect.bottom() - 1.0)],
            stroke(1.0, Color32::from_rgb(46, 46, 54)),
        );
    }

    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let knob_x = track_rect.left() + t * track_rect.width();
    let fill_color = if !active {
        Color32::from_rgb(76, 76, 86)
    } else {
        ACCENT_PRIMARY
    };

    if bipolar {
        let zero_t = ((0.0 - min) / span).clamp(0.0, 1.0);
        let zero_x = track_rect.left() + zero_t * track_rect.width();
        let (x0, x1) = if knob_x >= zero_x {
            (zero_x, knob_x)
        } else {
            (knob_x, zero_x)
        };
        if (x1 - x0) > 1.0 {
            let fill_rect = Rect::from_min_max(
                Pos2::new(x0, track_rect.top()),
                Pos2::new(x1, track_rect.bottom()),
            );
            painter.rect_filled(fill_rect, 2.5, fill_color);
        }
    } else if t > 0.005 {
        let fill_rect = Rect::from_min_max(
            track_rect.left_top(),
            Pos2::new(knob_x, track_rect.bottom()),
        );
        painter.rect_filled(fill_rect, 2.5, fill_color);
    }

    let knob_center = Pos2::new(knob_x, track_rect.center().y);
    let is_hot = response.hovered() || response.dragged();
    if active && is_hot {
        painter.circle_filled(
            knob_center,
            9.5,
            Color32::from_rgba_unmultiplied(255, 255, 255, 42),
        );
    }
    let rim = if !active {
        TEXT_MUTED
    } else if is_hot {
        ACCENT_PRIMARY
    } else {
        ACCENT_GLOW
    };
    painter.circle_filled(knob_center, 6.0, BG_RECESSED);
    painter.circle_stroke(knob_center, 6.0, stroke(1.9, rim));
    if active && (*value - min).abs() > 0.01 {
        painter.circle_filled(knob_center, 2.1, ACCENT_PRIMARY);
    }

    response
}

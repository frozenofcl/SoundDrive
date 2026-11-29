use super::icons::{icon_button, pill_button, IconKind};
use super::theme::{
    card_frame, lerp_color, stroke, ACCENT_CUT, ACCENT_GLOW, ACCENT_MID, ACCENT_PRIMARY,
    BG_ELEVATED, BG_RECESSED, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::dsp::{DspEngine, SPECTRUM_BAR_COUNT};
use crate::presets::EqBand;
use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, Sense, Vec2};

const MIN_FREQ: f32 = 20.0;
const MAX_FREQ: f32 = 20_000.0;
const GAIN_LIMIT: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AnalyzerMode {
    #[default]
    Bars,
    Trace,
    CurveOnly,
}

impl AnalyzerMode {
    const ALL: [(AnalyzerMode, &'static str); 3] = [
        (AnalyzerMode::Bars, "BARS"),
        (AnalyzerMode::Trace, "FFT"),
        (AnalyzerMode::CurveOnly, "CURVE"),
    ];
}

/// Renders the monochrome Windows desktop Parametric Equalizer stage with selectable analyzer modes.
pub fn render_equalizer_card(
    ui: &mut egui::Ui,
    dsp: &DspEngine,
    bands: &mut [EqBand],
    analyzer_mode: &mut AnalyzerMode,
) {
    let target_h = ui.available_height().max(420.0);
    card_frame(Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height((target_h - 24.0).max(390.0));

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("PARAMETRIC EQUALIZER")
                    .size(11.5)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            egui::Frame::new()
                .fill(BG_ELEVATED)
                .corner_radius(CornerRadius::same(5))
                .inner_margin(Margin::symmetric(7, 2))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("10-BAND • 20 Hz – 20 kHz")
                            .size(9.5)
                            .monospace()
                            .color(TEXT_SECONDARY),
                    );
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if icon_button(
                    ui,
                    IconKind::Reset,
                    22.0,
                    false,
                    Some(TEXT_SECONDARY),
                    "Flatten all 10 EQ bands to 0.0 dB",
                )
                .clicked()
                {
                    for band in bands.iter_mut() {
                        band.gain = 0.0;
                    }
                }

                // Segmented analyzer mode pills
                for &(mode, label) in AnalyzerMode::ALL.iter().rev() {
                    if pill_button(ui, label, *analyzer_mode == mode, ACCENT_PRIMARY).clicked() {
                        *analyzer_mode = mode;
                    }
                }
            });
        });

        ui.add_space(8.0);
        let remaining_h = (ui.available_height() - 10.0).max(320.0);
        let graph_h = (remaining_h * 0.46).clamp(150.0, 340.0);
        let faders_h = (remaining_h - graph_h - 12.0).max(150.0);

        let hovered_fader_id = egui::Id::new("eq_hovered_fader_idx");
        let hovered_fader: Option<usize> = ui.data(|d| d.get_temp(hovered_fader_id)).flatten();

        render_interactive_eq_graph(ui, dsp, bands, *analyzer_mode, hovered_fader, graph_h);
        ui.add_space(10.0);
        let next_hovered = render_bipolar_faders(ui, dsp, bands, faders_h);
        ui.data_mut(|d| d.insert_temp(hovered_fader_id, next_hovered));
    });
}

fn freq_to_t(freq_hz: f32) -> f32 {
    let f = freq_hz.clamp(MIN_FREQ, MAX_FREQ);
    (f / MIN_FREQ).ln() / (MAX_FREQ / MIN_FREQ).ln()
}

fn gain_to_y(rect: Rect, db: f32) -> f32 {
    let mid_y = rect.center().y;
    (mid_y - (db / GAIN_LIMIT) * (rect.height() * 0.46)).clamp(rect.top() + 2.0, rect.bottom() - 2.0)
}

fn y_to_gain(rect: Rect, y: f32) -> f32 {
    let mid_y = rect.center().y;
    let raw = ((mid_y - y) / (rect.height() * 0.46)) * GAIN_LIMIT;
    ((raw * 2.0).round() * 0.5).clamp(-GAIN_LIMIT, GAIN_LIMIT)
}

fn render_interactive_eq_graph(
    ui: &mut egui::Ui,
    dsp: &DspEngine,
    bands: &mut [EqBand],
    analyzer_mode: AnalyzerMode,
    hovered_fader: Option<usize>,
    graph_h: f32,
) {
    let (graph_rect, graph_resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), graph_h), Sense::click_and_drag());

    let plot_rect = Rect::from_min_max(
        Pos2::new(graph_rect.left() + 28.0, graph_rect.top() + 8.0),
        Pos2::new(graph_rect.right() - 10.0, graph_rect.bottom() - 16.0),
    );

    let active_band_id = egui::Id::new("eq_graph_drag_band");
    let mut active_band: Option<usize> = ui.data(|d| d.get_temp(active_band_id)).flatten();
    let mut hovered_band: Option<usize> = None;

    if let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) {
        if graph_rect.contains(pointer) {
            let mut best_dist = 20.0_f32;
            for (idx, band) in bands.iter().enumerate() {
                let nx = plot_rect.left() + freq_to_t(band.cf) * plot_rect.width();
                let ny = gain_to_y(plot_rect, band.gain * dsp.power_anim);
                let dist = pointer.distance(Pos2::new(nx, ny));
                if dist < best_dist {
                    best_dist = dist;
                    hovered_band = Some(idx);
                }
            }
        }
    }

    if graph_resp.double_clicked() {
        if let Some(idx) = hovered_band {
            bands[idx].gain = 0.0;
        }
    }

    if graph_resp.drag_started() || (graph_resp.clicked() && active_band.is_none()) {
        if let Some(pos) = graph_resp.interact_pointer_pos() {
            let mut closest = None;
            let mut min_dx = f32::MAX;
            for (idx, band) in bands.iter().enumerate() {
                let nx = plot_rect.left() + freq_to_t(band.cf) * plot_rect.width();
                let dist = (pos.x - nx).abs();
                if dist < min_dx {
                    min_dx = dist;
                    closest = Some(idx);
                }
            }
            active_band = closest;
            ui.data_mut(|d| d.insert_temp(active_band_id, active_band));
        }
    }

    if graph_resp.dragged() || graph_resp.clicked() {
        if let (Some(idx), Some(pos)) = (active_band, graph_resp.interact_pointer_pos()) {
            if let Some(band) = bands.get_mut(idx) {
                band.gain = y_to_gain(plot_rect, pos.y);
            }
        }
    }

    if graph_resp.drag_stopped() {
        active_band = None;
        ui.data_mut(|d| d.remove::<Option<usize>>(active_band_id));
    }

    if hovered_band.is_some() || active_band.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }

    let painter = ui.painter_at(graph_rect);
    painter.rect(
        graph_rect,
        CornerRadius::same(8),
        BG_RECESSED,
        stroke(1.0, BORDER_SUBTLE),
        egui::StrokeKind::Middle,
    );

    // Horizontal dB gridlines (+12, +6, 0, -6, -12)
    let mid_y = gain_to_y(plot_rect, 0.0);
    for (db, is_zero) in [(12.0, false), (6.0, false), (0.0, true), (-6.0, false), (-12.0, false)] {
        let y = gain_to_y(plot_rect, db);
        let line_stroke = if is_zero {
            stroke(1.0, Color32::from_rgb(56, 56, 66))
        } else {
            stroke(1.0, Color32::from_rgb(24, 24, 30))
        };
        painter.line_segment(
            [Pos2::new(plot_rect.left(), y), Pos2::new(plot_rect.right(), y)],
            line_stroke,
        );
    }

    // Logarithmic frequency gridlines
    for (freq, label) in [
        (31.25, "31"),
        (62.5, "62"),
        (125.0, "125"),
        (250.0, "250"),
        (500.0, "500"),
        (1000.0, "1k"),
        (2000.0, "2k"),
        (4000.0, "4k"),
        (8000.0, "8k"),
        (16000.0, "16k"),
    ] {
        let x = plot_rect.left() + freq_to_t(freq) * plot_rect.width();
        painter.line_segment(
            [Pos2::new(x, plot_rect.top()), Pos2::new(x, plot_rect.bottom())],
            stroke(1.0, Color32::from_rgb(22, 22, 28)),
        );
        painter.text(
            Pos2::new(x, graph_rect.bottom() - 3.0),
            egui::Align2::CENTER_BOTTOM,
            label,
            egui::FontId::proportional(8.5),
            Color32::from_rgb(104, 104, 116),
        );
    }

    // Left edge dB axis labels
    for (db, lbl, align) in [
        (12.0, "+12", egui::Align2::RIGHT_TOP),
        (6.0, "+6", egui::Align2::RIGHT_CENTER),
        (0.0, "0", egui::Align2::RIGHT_CENTER),
        (-6.0, "-6", egui::Align2::RIGHT_CENTER),
        (-12.0, "-12", egui::Align2::RIGHT_BOTTOM),
    ] {
        let y = if db > 11.0 {
            plot_rect.top()
        } else if db < -11.0 {
            plot_rect.bottom()
        } else {
            gain_to_y(plot_rect, db)
        };
        painter.text(
            Pos2::new(plot_rect.left() - 5.0, y),
            align,
            lbl,
            egui::FontId::proportional(8.5),
            Color32::from_rgb(104, 104, 116),
        );
    }

    // Spectrum Visualization (Bars or continuous FFT Trace)
    let spec_bottom = plot_rect.bottom();
    let spec_max_h = plot_rect.height().max(24.0);
    match analyzer_mode {
        AnalyzerMode::Bars => {
            let cell_w = plot_rect.width() / SPECTRUM_BAR_COUNT as f32;
            for i in 0..SPECTRUM_BAR_COUNT {
                let level = dsp.spectrum_bars[i];
                let peak = dsp.peak_holds[i];
                let x = plot_rect.left() + i as f32 * cell_w + cell_w * 0.16;
                let w = (cell_w * 0.68).max(2.0);

                if level > 0.015 {
                    let h = (level * spec_max_h).clamp(2.0, spec_max_h);
                    let bar_r = Rect::from_min_size(Pos2::new(x, spec_bottom - h), Vec2::new(w, h));
                    let bar_alpha = (18.0 + level * 42.0) as u8;
                    painter.rect_filled(
                        bar_r,
                        1.5,
                        Color32::from_rgba_unmultiplied(255, 255, 255, bar_alpha),
                    );
                }

                if peak > 0.04 {
                    let py = (spec_bottom - peak * spec_max_h).clamp(plot_rect.top(), spec_bottom - 2.0);
                    painter.line_segment(
                        [Pos2::new(x, py), Pos2::new(x + w, py)],
                        stroke(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, 115)),
                    );
                }
            }
        }
        AnalyzerMode::Trace => {
            let trace_pts: Vec<Pos2> = (0..SPECTRUM_BAR_COUNT)
                .map(|i| {
                    let t = i as f32 / (SPECTRUM_BAR_COUNT - 1) as f32;
                    let x = plot_rect.left() + t * plot_rect.width();
                    let y = (spec_bottom - dsp.spectrum_bars[i] * spec_max_h)
                        .clamp(plot_rect.top(), spec_bottom);
                    Pos2::new(x, y)
                })
                .collect();

            if trace_pts.len() >= 2 && dsp.power_anim > 0.02 {
                let mut mesh = egui::Mesh::default();
                let top_rgba = Color32::from_rgba_unmultiplied(255, 255, 255, 42);
                let bot_rgba = Color32::from_rgba_unmultiplied(255, 255, 255, 4);
                for pair in trace_pts.windows(2) {
                    let p0 = pair[0];
                    let p1 = pair[1];
                    let base = mesh.vertices.len() as u32;
                    mesh.colored_vertex(p0, top_rgba);
                    mesh.colored_vertex(p1, top_rgba);
                    mesh.colored_vertex(Pos2::new(p1.x, spec_bottom), bot_rgba);
                    mesh.colored_vertex(Pos2::new(p0.x, spec_bottom), bot_rgba);
                    mesh.add_triangle(base, base + 1, base + 2);
                    mesh.add_triangle(base, base + 2, base + 3);
                }
                painter.add(egui::Shape::mesh(mesh));
                painter.add(egui::Shape::line(
                    trace_pts,
                    stroke(1.3, Color32::from_rgba_unmultiplied(255, 255, 255, 128)),
                ));
            }
        }
        AnalyzerMode::CurveOnly => {}
    }

    // Ghost target curve when bypassed or powered off
    let num_pts = 96;
    if dsp.power_anim < 0.95 {
        let ghost_pts: Vec<Pos2> = (0..=num_pts)
            .map(|idx| {
                let t = idx as f32 / num_pts as f32;
                let freq = MIN_FREQ * (MAX_FREQ / MIN_FREQ).powf(t);
                let db = dsp.raw_response_at_freq(freq, bands);
                Pos2::new(plot_rect.left() + t * plot_rect.width(), gain_to_y(plot_rect, db))
            })
            .collect();
        painter.add(egui::Shape::line(
            ghost_pts,
            stroke(1.1, Color32::from_rgba_unmultiplied(255, 255, 255, 44)),
        ));
    }

    // Continuous Parametric EQ Curve + monochrome area fog
    let curve_pts: Vec<Pos2> = (0..=num_pts)
        .map(|idx| {
            let t = idx as f32 / num_pts as f32;
            let freq = MIN_FREQ * (MAX_FREQ / MIN_FREQ).powf(t);
            let db = dsp.animated_response_at_freq(freq, bands);
            Pos2::new(plot_rect.left() + t * plot_rect.width(), gain_to_y(plot_rect, db))
        })
        .collect();

    let is_active = dsp.is_processing();
    let curve_color = lerp_color(Color32::from_rgb(104, 104, 114), ACCENT_PRIMARY, dsp.power_anim);

    if curve_pts.len() >= 2 && dsp.power_anim > 0.02 {
        let mut mesh = egui::Mesh::default();
        let fill_rgba = Color32::from_rgba_unmultiplied(
            255,
            255,
            255,
            (32.0 * dsp.power_anim) as u8,
        );
        for pair in curve_pts.windows(2) {
            let p0 = pair[0];
            let p1 = pair[1];
            let base = mesh.vertices.len() as u32;
            mesh.colored_vertex(p0, fill_rgba);
            mesh.colored_vertex(p1, fill_rgba);
            mesh.colored_vertex(Pos2::new(p1.x, mid_y), Color32::TRANSPARENT);
            mesh.colored_vertex(Pos2::new(p0.x, mid_y), Color32::TRANSPARENT);
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
        }
        painter.add(egui::Shape::mesh(mesh));

        painter.add(egui::Shape::line(
            curve_pts.clone(),
            stroke(
                5.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, (32.0 * dsp.power_anim) as u8),
            ),
        ));
    }

    painter.add(egui::Shape::line(curve_pts, stroke(2.1, curve_color)));

    // 10 Interactive Band Nodes + cross-linked crosshair guides
    let focus_band = active_band.or(hovered_band).or(hovered_fader);
    for (idx, band) in bands.iter().enumerate() {
        let nx = plot_rect.left() + freq_to_t(band.cf) * plot_rect.width();
        let ny = gain_to_y(plot_rect, band.gain * dsp.power_anim);
        let pos = Pos2::new(nx, ny);
        let is_focus = focus_band == Some(idx);

        if is_focus {
            let guide_stroke = stroke(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 42));
            painter.line_segment(
                [Pos2::new(nx, plot_rect.top()), Pos2::new(nx, plot_rect.bottom())],
                guide_stroke,
            );
            painter.line_segment(
                [Pos2::new(plot_rect.left(), ny), Pos2::new(plot_rect.right(), ny)],
                guide_stroke,
            );
            painter.circle_filled(pos, 9.0, Color32::from_rgba_unmultiplied(255, 255, 255, 52));
        }

        let node_color = if !is_active {
            TEXT_MUTED
        } else if is_focus {
            ACCENT_PRIMARY
        } else if band.gain.abs() > 0.1 {
            ACCENT_GLOW
        } else {
            ACCENT_MID
        };
        let node_r = if is_focus { 4.8 } else { 3.4 };
        painter.circle_filled(pos, node_r, BG_RECESSED);
        painter.circle_stroke(pos, node_r, stroke(1.8, node_color));
    }

    if let Some(idx) = focus_band {
        if let Some(band) = bands.get(idx) {
            let badge = format!("{} Hz  {:+.1} dB", band.freq_label(), band.gain);
            let badge_rect = Rect::from_min_size(
                Pos2::new(graph_rect.right() - 114.0, graph_rect.top() + 8.0),
                Vec2::new(104.0, 19.0),
            );
            painter.rect(
                badge_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(12, 12, 15, 238),
                stroke(1.0, ACCENT_PRIMARY),
                egui::StrokeKind::Middle,
            );
            painter.text(
                badge_rect.center(),
                egui::Align2::CENTER_CENTER,
                badge,
                egui::FontId::proportional(10.0),
                TEXT_PRIMARY,
            );
        }
    }
}

fn render_bipolar_faders(
    ui: &mut egui::Ui,
    dsp: &DspEngine,
    bands: &mut [EqBand],
    faders_h: f32,
) -> Option<usize> {
    let total_avail = ui.available_width();
    let count = bands.len().max(1);
    let spacing = 4.0_f32;
    let col_w = (total_avail - (count - 1) as f32 * spacing) / count as f32;
    let is_active = dsp.is_processing();
    let fader_track_h = (faders_h - 40.0).max(100.0);
    let mut hovered_idx = None;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = spacing;
        for (idx, band) in bands.iter_mut().enumerate() {
            ui.allocate_ui(Vec2::new(col_w, faders_h), |ui| {
                ui.vertical_centered(|ui| {
                    let gain_str = if band.gain.abs() < 0.05 {
                        "0".to_string()
                    } else if (band.gain - band.gain.round()).abs() < 0.05 {
                        format!("{:+.0}", band.gain.round())
                    } else {
                        format!("{:+.1}", band.gain)
                    };
                    let val_color = if !is_active || band.gain.abs() < 0.05 {
                        TEXT_MUTED
                    } else if band.gain > 0.0 {
                        ACCENT_PRIMARY
                    } else {
                        ACCENT_MID
                    };
                    ui.label(
                        egui::RichText::new(gain_str)
                            .size(10.5)
                            .strong()
                            .monospace()
                            .color(val_color),
                    );
                    ui.add_space(4.0);

                    if bipolar_vertical_fader(ui, &mut band.gain, is_active, col_w, fader_track_h) {
                        hovered_idx = Some(idx);
                    }

                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(band.freq_label())
                            .size(9.5)
                            .color(TEXT_SECONDARY),
                    );
                });
            });
        }
    });

    hovered_idx
}

fn bipolar_vertical_fader(
    ui: &mut egui::Ui,
    gain: &mut f32,
    active: bool,
    col_w: f32,
    fader_h: f32,
) -> bool {
    let fader_size = Vec2::new(col_w.clamp(28.0, 44.0), fader_h);
    let (rect, response) = ui.allocate_exact_size(fader_size, Sense::click_and_drag());

    let pad_y = 7.0;
    let track_w = 4.5;
    let track_rect = Rect::from_min_max(
        Pos2::new(rect.center().x - track_w * 0.5, rect.top() + pad_y),
        Pos2::new(rect.center().x + track_w * 0.5, rect.bottom() - pad_y),
    );

    if response.double_clicked() {
        *gain = 0.0;
    } else if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let t = ((track_rect.bottom() - pos.y) / track_rect.height()).clamp(0.0, 1.0);
            let raw = -GAIN_LIMIT + t * (GAIN_LIMIT * 2.0);
            *gain = ((raw * 2.0).round() * 0.5).clamp(-GAIN_LIMIT, GAIN_LIMIT);
        }
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_y.abs() > 0.5 {
            let dir = if scroll_y > 0.0 { 0.5 } else { -0.5 };
            *gain = (*gain + dir).clamp(-GAIN_LIMIT, GAIN_LIMIT);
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

    // Subtle +6 / 0 / -6 horizontal graduation ticks
    for frac in [0.25_f32, 0.5, 0.75] {
        let ty = track_rect.top() + frac * track_rect.height();
        let half_w = if (frac - 0.5).abs() < 0.01 { 7.0 } else { 4.5 };
        let col = if (frac - 0.5).abs() < 0.01 {
            Color32::from_rgb(76, 76, 88)
        } else {
            Color32::from_rgb(42, 42, 50)
        };
        painter.line_segment(
            [
                Pos2::new(track_rect.left() - half_w, ty),
                Pos2::new(track_rect.right() + half_w, ty),
            ],
            stroke(1.0, col),
        );
    }

    let mid_y = track_rect.center().y;
    let norm = (*gain / GAIN_LIMIT).clamp(-1.0, 1.0);
    let knob_y = mid_y - norm * (track_rect.height() * 0.5);

    if gain.abs() > 0.05 {
        let (y0, y1) = if knob_y <= mid_y {
            (knob_y, mid_y)
        } else {
            (mid_y, knob_y)
        };
        let fill_color = if !active {
            Color32::from_rgb(76, 76, 86)
        } else if *gain > 0.0 {
            ACCENT_PRIMARY
        } else {
            ACCENT_CUT
        };
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(track_rect.left(), y0), Pos2::new(track_rect.right(), y1)),
            2.0,
            fill_color,
        );
    }

    let knob_center = Pos2::new(track_rect.center().x, knob_y);
    let is_hot = response.hovered() || response.dragged();
    let cap_rect = Rect::from_center_size(knob_center, Vec2::new(20.0, 10.0));
    let cap_stroke = if !active {
        TEXT_MUTED
    } else if is_hot || *gain > 0.05 {
        ACCENT_PRIMARY
    } else if *gain < -0.05 {
        ACCENT_MID
    } else {
        Color32::from_rgb(104, 104, 116)
    };
    painter.rect(
        cap_rect,
        CornerRadius::same(3),
        BG_ELEVATED,
        stroke(1.5, cap_stroke),
        egui::StrokeKind::Middle,
    );
    painter.line_segment(
        [
            Pos2::new(cap_rect.left() + 4.0, knob_y),
            Pos2::new(cap_rect.right() - 4.0, knob_y),
        ],
        stroke(1.2, cap_stroke),
    );

    is_hot
}

use super::icons::{icon_button, pill_button, IconKind};
use super::power::precision_horizontal_slider;
use super::theme::{
    stroke, ACCENT_MID, ACCENT_PRIMARY, BG_CARD, BG_ELEVATED, BG_RECESSED, BORDER_ACCENT,
    BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::dsp::DspEngine;
use crate::presets::Preset;
use eframe::egui::{self, Color32, CornerRadius, Margin, Sense, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Settings,
    Presets,
}

/// State backing the Preset Save / Import / Export modal.
#[derive(Default)]
pub struct PresetModalState {
    pub name_input: String,
    pub json_input: String,
    pub status_msg: Option<(String, bool)>,
}

#[derive(Default)]
pub struct ModalOutcome {
    pub restore_defaults: bool,
    pub save_presets: bool,
}

/// Renders centered monochrome overlay modals with dimmed backdrop.
pub fn render_modal_overlay(
    ctx: &egui::Context,
    modal: &mut ActiveModal,
    dsp: &mut DspEngine,
    close_to_tray: &mut bool,
    presets: &mut Vec<Preset>,
    current_idx: &mut usize,
    preset_modal: &mut PresetModalState,
) -> ModalOutcome {
    let mut outcome = ModalOutcome::default();
    if *modal == ActiveModal::None {
        return outcome;
    }

    let screen_rect = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal_backdrop"))
        .fixed_pos(screen_rect.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen_rect.size(), Sense::click());
            ui.painter().rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(4, 4, 6, 200),
            );
            if resp.clicked() {
                *modal = ActiveModal::None;
            }
        });

    let title = match modal {
        ActiveModal::Settings => "Audio Engine & Settings",
        ActiveModal::Presets => "Save & Share Presets",
        ActiveModal::None => "",
    };

    egui::Window::new(title)
        .id(egui::Id::new("console_modal_window"))
        .order(egui::Order::Tooltip)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(400.0, 0.0))
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .frame(
            egui::Frame::new()
                .fill(BG_CARD)
                .stroke(stroke(1.0, BORDER_ACCENT))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).size(14.0).strong().color(TEXT_PRIMARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button(ui, IconKind::Close, 24.0, false, Some(TEXT_SECONDARY), "Close (Esc)").clicked() {
                        *modal = ActiveModal::None;
                    }
                });
            });
            ui.add_space(10.0);

            match modal {
                ActiveModal::Settings => {
                    render_settings_body(ui, dsp, close_to_tray, &mut outcome.restore_defaults);
                }
                ActiveModal::Presets => {
                    render_presets_body(ui, presets, current_idx, preset_modal, &mut outcome.save_presets);
                }
                ActiveModal::None => {}
            }
        });

    outcome
}

struct SliderMeta<'a> {
    label: &'a str,
    range: std::ops::RangeInclusive<f32>,
    reset: f32,
    step: f32,
    bipolar: bool,
    display: String,
}

fn render_settings_body(
    ui: &mut egui::Ui,
    dsp: &mut DspEngine,
    close_to_tray: &mut bool,
    on_restore_defaults: &mut bool,
) {
    let gain_label = format!("{:+.1} dB", dsp.master_gain);
    render_setting_slider_row(
        ui,
        &mut dsp.master_gain,
        SliderMeta {
            label: "Master Gain",
            range: -12.0..=12.0,
            reset: 0.0,
            step: 0.5,
            bipolar: true,
            display: gain_label,
        },
    );
    ui.add_space(6.0);

    let norm_pct = (dsp.normalization * 100.0).round() as i32;
    render_setting_slider_row(
        ui,
        &mut dsp.normalization,
        SliderMeta {
            label: "Normalization",
            range: 0.0..=1.0,
            reset: 0.0,
            step: 0.05,
            bipolar: false,
            display: format!("{norm_pct}%"),
        },
    );
    ui.add_space(6.0);

    let bal_str = if dsp.balance.abs() < 0.03 {
        "Center".to_string()
    } else if dsp.balance < 0.0 {
        format!("L {:.0}%", (-dsp.balance * 100.0).round())
    } else {
        format!("R {:.0}%", (dsp.balance * 100.0).round())
    };
    render_setting_slider_row(
        ui,
        &mut dsp.balance,
        SliderMeta {
            label: "Stereo Balance",
            range: -1.0..=1.0,
            reset: 0.0,
            step: 0.05,
            bipolar: true,
            display: bal_str,
        },
    );
    ui.add_space(6.0);

    let q_label = format!("{:.1}", dsp.filter_q);
    render_setting_slider_row(
        ui,
        &mut dsp.filter_q,
        SliderMeta {
            label: "EQ Filter Q",
            range: 0.5..=3.0,
            reset: 1.0,
            step: 0.1,
            bipolar: false,
            display: q_label,
        },
    );

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Spectrum Analyzer").size(12.0).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let lbl = if dsp.visualizer_enabled { "Enabled" } else { "Paused" };
            if pill_button(ui, lbl, dsp.visualizer_enabled, ACCENT_PRIMARY).clicked() {
                dsp.visualizer_enabled = !dsp.visualizer_enabled;
            }
        });
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Close Button Behavior").size(12.0).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let lbl = if *close_to_tray { "Minimize to Tray" } else { "Exit App" };
            if pill_button(ui, lbl, *close_to_tray, ACCENT_PRIMARY).clicked() {
                *close_to_tray = !*close_to_tray;
            }
        });
    });

    ui.add_space(12.0);
    egui::Frame::new()
        .fill(BG_RECESSED)
        .stroke(stroke(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new("SHORTCUTS").size(9.5).strong().color(TEXT_MUTED));
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Space: Power  •  B: A/B Bypass  •  [ / ]: Switch Preset  •  Esc: Close")
                    .size(10.5)
                    .color(TEXT_SECONDARY),
            );
        });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        if pill_button(ui, "Restore Factory Defaults", false, ACCENT_PRIMARY).clicked() {
            *on_restore_defaults = true;
        }
    });
}

fn render_setting_slider_row(ui: &mut egui::Ui, value: &mut f32, meta: SliderMeta<'_>) {
    let total_w = ui.available_width();
    let label_w = 104.0;
    let val_w = 56.0;
    let slider_w = (total_w - label_w - val_w - 16.0).max(80.0);

    ui.horizontal(|ui| {
        ui.add_sized(
            Vec2::new(label_w, 20.0),
            egui::Label::new(egui::RichText::new(meta.label).size(12.0).color(TEXT_SECONDARY)),
        );
        ui.allocate_ui(Vec2::new(slider_w, 20.0), |ui| {
            precision_horizontal_slider(
                ui,
                value,
                meta.range,
                meta.reset,
                meta.step,
                true,
                meta.bipolar,
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_sized(
                Vec2::new(val_w, 20.0),
                egui::Label::new(egui::RichText::new(meta.display).size(11.0).monospace().color(ACCENT_PRIMARY)),
            );
        });
    });
}

fn render_presets_body(
    ui: &mut egui::Ui,
    presets: &mut Vec<Preset>,
    current_idx: &mut usize,
    state: &mut PresetModalState,
    on_save_presets: &mut bool,
) {
    ui.label(egui::RichText::new("Save current tuning as User Preset").size(11.5).color(TEXT_SECONDARY));
    ui.add_space(4.0);

    ui.horizontal(|ui| {
        let edit_w = (ui.available_width() - 96.0).max(140.0);
        ui.add_sized(
            Vec2::new(edit_w, 28.0),
            egui::TextEdit::singleline(&mut state.name_input)
                .hint_text("e.g. Late Night Mix"),
        );

        if pill_button(ui, "Save New", true, ACCENT_PRIMARY).clicked() {
            let trimmed = state.name_input.trim().to_string();
            if trimmed.is_empty() {
                state.status_msg = Some(("Please enter a preset name.".to_string(), false));
            } else {
                let mut new_preset = presets[*current_idx].clone();
                new_preset.name = trimmed.clone();
                new_preset.is_factory = false;
                if let Some(existing_idx) = presets
                    .iter()
                    .position(|p| !p.is_factory && p.name.eq_ignore_ascii_case(&trimmed))
                {
                    presets[existing_idx] = new_preset;
                    *current_idx = existing_idx;
                    state.status_msg = Some((format!("Updated user preset \"{trimmed}\"."), true));
                } else {
                    presets.push(new_preset);
                    *current_idx = presets.len() - 1;
                    state.status_msg = Some((format!("Saved \"{trimmed}\"."), true));
                }
                state.name_input.clear();
                *on_save_presets = true;
            }
        }
    });

    let user_indices: Vec<usize> = presets
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.is_factory)
        .map(|(i, _)| i)
        .collect();

    if !user_indices.is_empty() {
        ui.add_space(10.0);
        ui.label(egui::RichText::new("User Presets").size(11.0).strong().color(TEXT_MUTED));
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
            let mut to_delete = None;
            for idx in user_indices {
                let is_curr = idx == *current_idx;
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(is_curr, &presets[idx].name)
                        .clicked()
                    {
                        *current_idx = idx;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, IconKind::Trash, 20.0, false, Some(TEXT_PRIMARY), "Delete preset").clicked() {
                            to_delete = Some(idx);
                        }
                    });
                });
            }
            if let Some(del_idx) = to_delete {
                let removed = presets.remove(del_idx);
                if *current_idx >= presets.len() {
                    *current_idx = presets.len().saturating_sub(1);
                } else if *current_idx > del_idx {
                    *current_idx -= 1;
                }
                state.status_msg = Some((format!("Deleted \"{}\".", removed.name), true));
                *on_save_presets = true;
            }
        });
    }

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Share / Import JSON").size(11.5).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if pill_button(ui, "Copy Current JSON", false, ACCENT_PRIMARY).clicked() {
                match presets[*current_idx].to_json_pretty() {
                    Ok(json) => {
                        ui.ctx().copy_text(json.clone());
                        state.json_input = json;
                        state.status_msg = Some(("Copied preset JSON to clipboard.".to_string(), true));
                    }
                    Err(e) => {
                        state.status_msg = Some((format!("Export failed: {e}"), false));
                    }
                }
            }
        });
    });
    ui.add_space(4.0);
    egui::ScrollArea::vertical().max_height(84.0).show(ui, |ui| {
        ui.add(
            egui::TextEdit::multiline(&mut state.json_input)
                .desired_width(f32::INFINITY)
                .desired_rows(4)
                .font(egui::TextStyle::Monospace)
                .hint_text("Paste exported preset JSON here and click Import..."),
        );
    });
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        if pill_button(ui, "Import JSON Preset", true, ACCENT_PRIMARY).clicked() {
            match Preset::from_json_str(&state.json_input) {
                Ok(imported) => {
                    let name = imported.name.clone();
                    presets.push(imported);
                    *current_idx = presets.len() - 1;
                    state.status_msg = Some((format!("Imported \"{name}\"."), true));
                    *on_save_presets = true;
                }
                Err(err) => {
                    state.status_msg = Some((err, false));
                }
            }
        }
    });

    if let Some((msg, ok)) = &state.status_msg {
        ui.add_space(8.0);
        egui::Frame::new()
            .fill(BG_ELEVATED)
            .stroke(stroke(1.0, if *ok { ACCENT_PRIMARY } else { ACCENT_MID }))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(msg)
                        .size(11.0)
                        .color(if *ok { ACCENT_PRIMARY } else { TEXT_PRIMARY }),
                );
            });
    }
}

use super::icons::{icon_button, IconKind};
use super::power::precision_horizontal_slider;
use super::theme::{
    card_frame, ACCENT_PRIMARY, BG_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::presets::{EffectKind, Preset};
use eframe::egui::{self, CornerRadius, Margin, Vec2};

/// Renders the 5 monochrome enhancement faders, filling the left console rack cleanly.
pub fn render_effects_rack(ui: &mut egui::Ui, preset: &mut Preset, is_processing: bool) {
    let target_h = ui.available_height().max(220.0);
    card_frame(Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height((target_h - 22.0).max(200.0));

        let active_count = EffectKind::ALL
            .iter()
            .filter(|&&k| preset.effect(k) > 0.05)
            .count();

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("ENHANCEMENT")
                    .size(11.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );

            egui::Frame::new()
                .fill(BG_ELEVATED)
                .corner_radius(CornerRadius::same(5))
                .inner_margin(Margin::symmetric(6, 2))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!("{active_count}/5"))
                            .size(9.5)
                            .monospace()
                            .color(if is_processing && active_count > 0 {
                                ACCENT_PRIMARY
                            } else {
                                TEXT_MUTED
                            }),
                    );
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(
                    ui,
                    IconKind::Reset,
                    22.0,
                    false,
                    Some(TEXT_SECONDARY),
                    "Zero all 5 enhancement modules",
                )
                .clicked()
                {
                    preset.reset_effects();
                }
            });
        });

        let remaining_h = (ui.available_height() - 10.0).max(160.0);
        let row_slot_h = remaining_h / EffectKind::ALL.len() as f32;

        ui.add_space(4.0);
        for kind in EffectKind::ALL {
            ui.allocate_ui(Vec2::new(ui.available_width(), row_slot_h), |ui| {
                ui.vertical(|ui| {
                    let top_pad = ((row_slot_h - 40.0) * 0.35).max(1.0);
                    ui.add_space(top_pad);
                    render_effect_row(ui, kind, preset.effect_mut(kind), is_processing);
                });
            });
        }
    });
}

fn render_effect_row(
    ui: &mut egui::Ui,
    kind: EffectKind,
    value: &mut f32,
    is_processing: bool,
) {
    let total_w = ui.available_width();
    let label_w = 96.0;
    let readout_w = 34.0;
    let slider_w = (total_w - label_w - readout_w - 12.0).max(70.0);

    ui.horizontal(|ui| {
        let label_color = if is_processing && *value > 0.05 {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        };
        let label_resp = ui
            .allocate_ui_with_layout(
                Vec2::new(label_w, 20.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_width(label_w);
                    ui.set_max_width(label_w);
                    ui.label(egui::RichText::new(kind.label()).size(11.5).color(label_color))
                },
            )
            .inner;
        label_resp.on_hover_text(format!("{} (Double-click slider to zero)", kind.description()));

        ui.allocate_ui(Vec2::new(slider_w, 20.0), |ui| {
            precision_horizontal_slider(ui, value, 0.0..=10.0, 0.0, 0.1, is_processing, false);
        });

        let val_color = if !is_processing || *value <= 0.05 {
            TEXT_MUTED
        } else {
            ACCENT_PRIMARY
        };

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_sized(
                Vec2::new(readout_w, 20.0),
                egui::Label::new(
                    egui::RichText::new(format!("{:.1}", *value))
                        .size(11.5)
                        .strong()
                        .monospace()
                        .color(val_color),
                ),
            );
        });
    });

    ui.label(
        egui::RichText::new(kind.description())
            .size(9.0)
            .color(TEXT_MUTED),
    );
}

use crate::dsp::DspEngine;
use crate::presets::{default_factory_presets, load_presets, save_user_presets, Preset};
use crate::tray::{extract_hwnd, TrayAction, TrayController};
use crate::ui::effects::render_effects_rack;
use crate::ui::equalizer::{render_equalizer_card, AnalyzerMode};
use crate::ui::icons::{build_toolbar_logo_rgba, icon_button, paint_icon, pill_button, IconKind};
use crate::ui::modals::{render_modal_overlay, ActiveModal, PresetModalState};
use crate::ui::power::render_power_hero;
use crate::ui::theme::{
    card_frame, stroke, ACCENT_MID, ACCENT_PRIMARY, BG_CHASSIS, BG_ELEVATED, BG_TOOLBAR,
    BORDER_SUBTLE, LEFT_RACK_WIDTH, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use eframe::egui::{self, CornerRadius, Margin, Sense, Vec2};
use std::path::PathBuf;

#[derive(Clone, Debug)]
struct OutputDevice {
    name: &'static str,
    kind: IconKind,
}

const OUTPUT_DEVICES: [OutputDevice; 3] = [
    OutputDevice {
        name: "Headphones (High Definition Audio)",
        kind: IconKind::Headphones,
    },
    OutputDevice {
        name: "Speakers (Realtek(R) Audio)",
        kind: IconKind::Speakers,
    },
    OutputDevice {
        name: "Digital Audio (S/PDIF)",
        kind: IconKind::Optical,
    },
];

pub struct SoundDriveApp {
    presets: Vec<Preset>,
    baseline_presets: Vec<Preset>,
    current_preset_idx: usize,
    dsp: DspEngine,
    current_device_idx: usize,
    analyzer_mode: AnalyzerMode,
    active_modal: ActiveModal,
    preset_modal: PresetModalState,
    brand_logo: egui::TextureHandle,
    brand_logo_size: Vec2,
    tray: Option<TrayController>,
    close_to_tray: bool,
    should_exit: bool,
    screenshot_path: Option<PathBuf>,
    frame_count: u32,
    screenshot_taken: bool,
    last_frame_time: Option<f64>,
}

impl SoundDriveApp {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot_path: Option<PathBuf>) -> Self {
        let ctx = &cc.egui_ctx;
        let baseline_presets = load_presets();
        let presets = baseline_presets.clone();
        let default_idx = presets
            .iter()
            .position(|p| p.name == "General")
            .unwrap_or(0);

        let dsp = DspEngine::default();
        let (logo_w, logo_h, rgba) = build_toolbar_logo_rgba(44);
        let logo_img =
            egui::ColorImage::from_rgba_unmultiplied([logo_w as usize, logo_h as usize], &rgba);
        let brand_logo =
            ctx.load_texture("sounddrive_brand_mono", logo_img, egui::TextureOptions::LINEAR);
        let display_h = 20.0;
        let display_w = (logo_w as f32 / logo_h as f32) * display_h;

        let tray = if screenshot_path.is_none() {
            let hwnd = extract_hwnd(cc);
            TrayController::new(ctx, hwnd, &presets, default_idx, dsp.power, dsp.ab_bypass).ok()
        } else {
            None
        };

        Self {
            presets,
            baseline_presets,
            current_preset_idx: default_idx,
            dsp,
            current_device_idx: 0,
            analyzer_mode: AnalyzerMode::default(),
            active_modal: ActiveModal::None,
            preset_modal: PresetModalState::default(),
            brand_logo,
            brand_logo_size: Vec2::new(display_w, display_h),
            tray,
            close_to_tray: true,
            should_exit: false,
            screenshot_path,
            frame_count: 0,
            screenshot_taken: false,
            last_frame_time: None,
        }
    }

    fn next_preset(&mut self) {
        if !self.presets.is_empty() {
            self.current_preset_idx = (self.current_preset_idx + 1) % self.presets.len();
        }
    }

    fn prev_preset(&mut self) {
        if !self.presets.is_empty() {
            if self.current_preset_idx == 0 {
                self.current_preset_idx = self.presets.len() - 1;
            } else {
                self.current_preset_idx -= 1;
            }
        }
    }

    fn is_current_modified(&self) -> bool {
        let current = &self.presets[self.current_preset_idx];
        self.baseline_presets
            .get(self.current_preset_idx)
            .map(|base| !current.matches_tuning(base))
            .unwrap_or(false)
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && self.active_modal != ActiveModal::None
        {
            self.active_modal = ActiveModal::None;
            return;
        }
        if self.active_modal != ActiveModal::None {
            return;
        }

        ctx.input(|i| {
            if i.key_pressed(egui::Key::Space) {
                self.dsp.power = !self.dsp.power;
            }
            if i.key_pressed(egui::Key::B) {
                self.dsp.ab_bypass = !self.dsp.ab_bypass;
            }
            if i.key_pressed(egui::Key::OpenBracket) {
                self.prev_preset();
            }
            if i.key_pressed(egui::Key::CloseBracket) {
                self.next_preset();
            }
        });
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(target_path) = &self.screenshot_path else {
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
            return;
        };

        ctx.request_repaint();
        ctx.input(|i| {
            for event in &i.raw.events {
                if let egui::Event::Screenshot { image, .. } = event {
                    if !self.screenshot_taken {
                        self.screenshot_taken = true;
                        let w = image.width() as u32;
                        let h = image.height() as u32;
                        if let Err(err) = image::save_buffer(
                            target_path,
                            image.as_raw(),
                            w,
                            h,
                            image::ColorType::Rgba8,
                        ) {
                            eprintln!("Failed to save screenshot: {err}");
                        }
                        std::process::exit(0);
                    }
                }
            }
        });

        if self.frame_count >= 50 && !self.screenshot_taken {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
    }

    fn handle_tray_events(&mut self, ctx: &egui::Context) {
        let actions = self
            .tray
            .as_ref()
            .map(TrayController::drain_actions)
            .unwrap_or_default();

        for action in actions {
            match action {
                TrayAction::ToggleWindow => {
                    if let Some(tray) = &mut self.tray {
                        if tray.is_window_visible() {
                            tray.hide_to_tray(ctx);
                        } else {
                            tray.show_window(ctx);
                        }
                    }
                }
                TrayAction::TogglePower => {
                    self.dsp.power = !self.dsp.power;
                }
                TrayAction::ToggleBypass => {
                    self.dsp.ab_bypass = !self.dsp.ab_bypass;
                }
                TrayAction::SelectPreset(idx) => {
                    if idx < self.presets.len() {
                        self.current_preset_idx = idx;
                    }
                }
                TrayAction::Exit => {
                    self.should_exit = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested {
            if self.close_to_tray && !self.should_exit && self.tray.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                if let Some(tray) = &mut self.tray {
                    tray.hide_to_tray(ctx);
                }
            } else if let Some(tray) = &self.tray {
                tray.shutdown();
            }
        }
    }

    fn render_desktop_toolbar(&mut self, ctx: &egui::Context) {
        let resp = egui::TopBottomPanel::top("desktop_toolbar")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(BG_TOOLBAR)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Pure white cropped SD monogram from SoundDrive.png + wordmark
                    ui.add(
                        egui::Image::new(&self.brand_logo)
                            .fit_to_exact_size(self.brand_logo_size),
                    );

                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("SoundDrive")
                            .size(15.5)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    egui::Frame::new()
                        .fill(BG_ELEVATED)
                        .stroke(stroke(1.0, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                                    .size(9.5)
                                    .monospace()
                                    .color(TEXT_SECONDARY),
                            );
                        });

                    ui.add_space(14.0);

                    let device = &OUTPUT_DEVICES[self.current_device_idx];
                    let (dev_rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                    paint_icon(
                        ui.painter(),
                        dev_rect,
                        device.kind,
                        if self.dsp.power {
                            ACCENT_PRIMARY
                        } else {
                            TEXT_MUTED
                        },
                    );

                    egui::ComboBox::from_id_salt("output_device_combo")
                        .width(250.0)
                        .selected_text(
                            egui::RichText::new(device.name)
                                .size(12.0)
                                .color(TEXT_PRIMARY),
                        )
                        .show_ui(ui, |ui| {
                            for (idx, dev) in OUTPUT_DEVICES.iter().enumerate() {
                                let selected = idx == self.current_device_idx;
                                if ui.selectable_label(selected, dev.name).clicked() {
                                    self.current_device_idx = idx;
                                }
                            }
                        });

                    if icon_button(
                        ui,
                        IconKind::SwitchArrows,
                        24.0,
                        false,
                        Some(TEXT_PRIMARY),
                        "Cycle output playback device",
                    )
                    .clicked()
                    {
                        self.current_device_idx =
                            (self.current_device_idx + 1) % OUTPUT_DEVICES.len();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        if self.tray.is_some()
                            && pill_button(ui, "Tray", false, ACCENT_PRIMARY)
                                .on_hover_text("Hide SoundDrive to Windows System Tray")
                                .clicked()
                        {
                            if let Some(tray) = &mut self.tray {
                                tray.hide_to_tray(ctx);
                            }
                        }

                        if pill_button(
                            ui,
                            "Settings",
                            self.active_modal == ActiveModal::Settings,
                            ACCENT_PRIMARY,
                        )
                        .clicked()
                        {
                            self.active_modal = if self.active_modal == ActiveModal::Settings {
                                ActiveModal::None
                            } else {
                                ActiveModal::Settings
                            };
                        }

                        if pill_button(
                            ui,
                            "Manage Presets",
                            self.active_modal == ActiveModal::Presets,
                            ACCENT_PRIMARY,
                        )
                        .clicked()
                        {
                            self.preset_modal.status_msg = None;
                            self.active_modal = if self.active_modal == ActiveModal::Presets {
                                ActiveModal::None
                            } else {
                                ActiveModal::Presets
                            };
                        }
                    });
                });
            });
        let r = resp.response.rect;
        ctx.layer_painter(egui::LayerId::background()).line_segment(
            [egui::pos2(r.left(), r.bottom()), egui::pos2(r.right(), r.bottom())],
            stroke(1.0, BORDER_SUBTLE),
        );
    }

    fn render_desktop_statusbar(&self, ctx: &egui::Context) {
        let resp = egui::TopBottomPanel::bottom("desktop_statusbar")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(BG_TOOLBAR)
                    .inner_margin(Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    if self.dsp.is_processing() {
                        ui.painter()
                            .circle_filled(dot_rect.center(), 3.5, ACCENT_PRIMARY);
                    } else {
                        ui.painter()
                            .circle_stroke(dot_rect.center(), 3.2, stroke(1.2, TEXT_MUTED));
                    }

                    let status_lbl = if !self.dsp.power {
                        "Engine Off"
                    } else if self.dsp.ab_bypass {
                        "A/B Dry Bypass"
                    } else {
                        "Processing Active"
                    };
                    ui.label(egui::RichText::new(status_lbl).size(10.5).color(TEXT_SECONDARY));
                    ui.label(egui::RichText::new("•").size(10.5).color(TEXT_MUTED));

                    let current = &self.presets[self.current_preset_idx];
                    let kind = if current.is_factory { "Factory" } else { "User" };
                    let mod_suffix = if self.is_current_modified() {
                        " (Modified)"
                    } else {
                        ""
                    };
                    ui.label(
                        egui::RichText::new(format!("Preset: {} [{kind}]{mod_suffix}", current.name))
                            .size(10.5)
                            .color(if self.is_current_modified() {
                                ACCENT_PRIMARY
                            } else {
                                TEXT_SECONDARY
                            }),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(
                                "Space: Power  •  B: Bypass  •  [ / ]: Preset  •  Double-click slider: Reset",
                            )
                            .size(10.0)
                            .color(TEXT_MUTED),
                        );
                    });
                });
            });
        let r = resp.response.rect;
        ctx.layer_painter(egui::LayerId::background()).line_segment(
            [egui::pos2(r.left(), r.top()), egui::pos2(r.right(), r.top())],
            stroke(1.0, BORDER_SUBTLE),
        );
    }

    fn render_preset_deck(&mut self, ui: &mut egui::Ui) {
        let is_modified = self.is_current_modified();
        card_frame(Margin::symmetric(10, 7)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let avail_w = ui.available_width();
            let right_controls_w = if is_modified { 76.0 } else { 50.0 };
            let prev_w = 24.0;
            let combo_w = (avail_w - prev_w - right_controls_w - 18.0).max(100.0);

            ui.horizontal(|ui| {
                if icon_button(
                    ui,
                    IconKind::ChevronLeft,
                    prev_w,
                    false,
                    Some(TEXT_PRIMARY),
                    "Previous preset ([)",
                )
                .clicked()
                {
                    self.prev_preset();
                }

                let current = &self.presets[self.current_preset_idx];
                let display_name = if is_modified {
                    format!("{}  *", current.name)
                } else {
                    current.name.clone()
                };

                egui::ComboBox::from_id_salt("preset_deck_combo")
                    .width(combo_w)
                    .selected_text(
                        egui::RichText::new(display_name)
                            .size(12.0)
                            .strong()
                            .color(if is_modified { ACCENT_PRIMARY } else { TEXT_PRIMARY }),
                    )
                    .show_ui(ui, |ui| {
                        for (idx, p) in self.presets.iter().enumerate() {
                            let selected = idx == self.current_preset_idx;
                            let tag = if p.is_factory { "" } else { "  [User]" };
                            let label = format!("{}{}", p.name, tag);
                            if ui.selectable_label(selected, label).clicked() {
                                self.current_preset_idx = idx;
                            }
                        }
                    });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if icon_button(
                        ui,
                        IconKind::Save,
                        24.0,
                        self.active_modal == ActiveModal::Presets,
                        Some(TEXT_PRIMARY),
                        "Save or share preset",
                    )
                    .clicked()
                    {
                        self.preset_modal.status_msg = None;
                        self.active_modal = ActiveModal::Presets;
                    }

                    if is_modified
                        && icon_button(
                            ui,
                            IconKind::Reset,
                            24.0,
                            false,
                            Some(ACCENT_MID),
                            "Revert unsaved changes to this preset",
                        )
                        .clicked()
                    {
                        if let Some(base) = self.baseline_presets.get(self.current_preset_idx) {
                            self.presets[self.current_preset_idx] = base.clone();
                        }
                    }

                    if icon_button(
                        ui,
                        IconKind::ChevronRight,
                        24.0,
                        false,
                        Some(TEXT_PRIMARY),
                        "Next preset (])",
                    )
                    .clicked()
                    {
                        self.next_preset();
                    }
                });
            });
        });
    }
}

impl eframe::App for SoundDriveApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame_count += 1;
        self.handle_screenshot(ctx);
        self.handle_tray_events(ctx);
        self.handle_shortcuts(ctx);

        let now = ctx.input(|i| i.time);
        let dt = match self.last_frame_time {
            Some(prev) => ((now - prev) as f32).clamp(0.005, 0.1),
            None => 0.033,
        };
        self.last_frame_time = Some(now);

        let current_snapshot = self.presets[self.current_preset_idx].clone();
        self.dsp.update_animation(dt, &current_snapshot);

        self.render_desktop_toolbar(ctx);
        self.render_desktop_statusbar(ctx);

        egui::SidePanel::left("desktop_control_rack")
            .exact_width(LEFT_RACK_WIDTH)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(BG_CHASSIS)
                    .inner_margin(Margin {
                        left: 14,
                        right: 6,
                        top: 10,
                        bottom: 10,
                    }),
            )
            .show(ctx, |ui| {
                render_power_hero(ui, &mut self.dsp);
                ui.add_space(8.0);
                self.render_preset_deck(ui);
                ui.add_space(8.0);
                render_effects_rack(
                    ui,
                    &mut self.presets[self.current_preset_idx],
                    self.dsp.is_processing(),
                );
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_CHASSIS)
                    .inner_margin(Margin {
                        left: 6,
                        right: 14,
                        top: 10,
                        bottom: 10,
                    }),
            )
            .show(ctx, |ui| {
                render_equalizer_card(
                    ui,
                    &self.dsp,
                    &mut self.presets[self.current_preset_idx].bands,
                    &mut self.analyzer_mode,
                );
            });

        let outcome = render_modal_overlay(
            ctx,
            &mut self.active_modal,
            &mut self.dsp,
            &mut self.close_to_tray,
            &mut self.presets,
            &mut self.current_preset_idx,
            &mut self.preset_modal,
        );

        if outcome.restore_defaults {
            let factory = default_factory_presets();
            for p in &mut self.presets {
                if p.is_factory {
                    if let Some(orig) = factory.iter().find(|f| f.name == p.name) {
                        *p = orig.clone();
                    }
                }
            }
            self.baseline_presets = self.presets.clone();
            self.dsp.reset_audio_settings();
        }

        if outcome.save_presets {
            self.baseline_presets = self.presets.clone();
            if let Err(err) = save_user_presets(&self.presets) {
                self.preset_modal.status_msg = Some((err, false));
            }
        }

        if let Some(tray) = &mut self.tray {
            tray.sync_state(
                self.dsp.power,
                self.dsp.ab_bypass,
                &self.presets,
                self.current_preset_idx,
            );
        }
    }
}

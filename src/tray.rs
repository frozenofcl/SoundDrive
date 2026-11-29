use crate::presets::Preset;
use crate::ui::icons::build_brand_badge_rgba;
use eframe::egui;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

const ID_TOGGLE_WINDOW: &str = "tray_toggle_window";
const ID_TOGGLE_POWER: &str = "tray_toggle_power";
const ID_TOGGLE_BYPASS: &str = "tray_toggle_bypass";
const ID_EXIT: &str = "tray_exit";
const ID_PRESET_PREFIX: &str = "tray_preset_";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayAction {
    ToggleWindow,
    TogglePower,
    ToggleBypass,
    SelectPreset(usize),
    Exit,
}

#[derive(Clone)]
struct TrayBridge {
    egui_ctx: egui::Context,
    hwnd: Option<isize>,
    actions: Arc<Mutex<Vec<TrayAction>>>,
}

struct TrayRuntime {
    tray_icon: TrayIcon,
    toggle_window_item: MenuItem,
    power_item: CheckMenuItem,
    bypass_item: CheckMenuItem,
    preset_submenu: Submenu,
    preset_items: Vec<CheckMenuItem>,
    preset_names: Vec<String>,
    power: bool,
    ab_bypass: bool,
    current_preset_idx: usize,
    window_visible: bool,
    last_tooltip: String,
    last_preset_count: usize,
}

thread_local! {
    static TRAY_RUNTIME: RefCell<Option<TrayRuntime>> = const { RefCell::new(None) };
}

/// Manages the Windows System Tray icon, context menu, and window show/hide lifecycle.
pub struct TrayController {
    bridge: TrayBridge,
    hwnd: Option<isize>,
    window_visible: bool,
}

impl TrayController {
    /// Creates and registers the Windows system tray icon and native context menu.
    pub fn new(
        ctx: &egui::Context,
        hwnd: Option<isize>,
        presets: &[Preset],
        current_preset_idx: usize,
        power: bool,
        ab_bypass: bool,
    ) -> Result<Self, String> {
        let icon_size = 64u32;
        let rgba = build_brand_badge_rgba(icon_size);
        let tray_img = Icon::from_rgba(rgba, icon_size, icon_size)
            .map_err(|e| format!("Failed to create tray icon: {e}"))?;

        let menu = Menu::new();
        let toggle_window_item = MenuItem::with_id(ID_TOGGLE_WINDOW, "Hide to Tray", true, None);
        let power_item = CheckMenuItem::with_id(ID_TOGGLE_POWER, "Power: Active", true, power, None);
        let bypass_item =
            CheckMenuItem::with_id(ID_TOGGLE_BYPASS, "A/B Dry Bypass", true, ab_bypass, None);
        let preset_submenu = Submenu::new("Presets", true);
        let mut preset_items = Vec::with_capacity(presets.len());
        let mut preset_names = Vec::with_capacity(presets.len());

        for (idx, preset) in presets.iter().enumerate() {
            let item = CheckMenuItem::with_id(
                format!("{ID_PRESET_PREFIX}{idx}"),
                &preset.name,
                true,
                idx == current_preset_idx,
                None,
            );
            let _ = preset_submenu.append(&item);
            preset_items.push(item);
            preset_names.push(preset.name.clone());
        }

        let exit_item = MenuItem::with_id(ID_EXIT, "Exit SoundDrive", true, None);

        let _ = menu.append(&toggle_window_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&power_item);
        let _ = menu.append(&bypass_item);
        let _ = menu.append(&preset_submenu);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&exit_item);

        let tooltip = format_tooltip(power, ab_bypass, presets.get(current_preset_idx).map(|p| p.name.as_str()));

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(&tooltip)
            .with_icon(tray_img)
            .build()
            .map_err(|e| format!("Failed to register tray icon: {e}"))?;

        TRAY_RUNTIME.with(|cell| {
            *cell.borrow_mut() = Some(TrayRuntime {
                tray_icon,
                toggle_window_item,
                power_item,
                bypass_item,
                preset_submenu,
                preset_items,
                preset_names,
                power,
                ab_bypass,
                current_preset_idx,
                window_visible: true,
                last_tooltip: tooltip,
                last_preset_count: presets.len(),
            });
        });

        let bridge = TrayBridge {
            egui_ctx: ctx.clone(),
            hwnd,
            actions: Arc::new(Mutex::new(Vec::new())),
        };

        let click_bridge = bridge.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            handle_tray_icon_event(&click_bridge, event);
        }));

        let menu_bridge = bridge.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            handle_menu_event(&menu_bridge, event.id);
        }));

        Ok(Self {
            bridge,
            hwnd,
            window_visible: true,
        })
    }

    pub fn is_window_visible(&self) -> bool {
        self.window_visible
    }

    /// Hides the main window into the Windows system tray.
    pub fn hide_to_tray(&mut self, ctx: &egui::Context) {
        self.window_visible = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        win32_hide_window(self.hwnd);
        TRAY_RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow_mut().as_mut() {
                rt.window_visible = false;
                rt.toggle_window_item.set_text("Show SoundDrive");
            }
        });
    }

    /// Restores and focuses the main window from the system tray.
    pub fn show_window(&mut self, ctx: &egui::Context) {
        self.window_visible = true;
        win32_show_and_focus(self.hwnd);
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        TRAY_RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow_mut().as_mut() {
                rt.window_visible = true;
                rt.toggle_window_item.set_text("Hide to Tray");
            }
        });
    }

    /// Drains queued tray icon / menu actions initiated by the user.
    pub fn drain_actions(&self) -> Vec<TrayAction> {
        let mut guard = self.bridge.actions.lock().unwrap();
        std::mem::take(&mut *guard)
    }

    /// Synchronizes tray checkmarks, preset submenu items, and tooltip with live app state.
    pub fn sync_state(
        &mut self,
        power: bool,
        ab_bypass: bool,
        presets: &[Preset],
        current_preset_idx: usize,
    ) {
        TRAY_RUNTIME.with(|cell| {
            let mut borrow = cell.borrow_mut();
            let Some(rt) = borrow.as_mut() else {
                return;
            };

            if rt.power != power {
                rt.power = power;
                rt.power_item.set_checked(power);
            }
            if rt.ab_bypass != ab_bypass {
                rt.ab_bypass = ab_bypass;
                rt.bypass_item.set_checked(ab_bypass);
            }

            if rt.last_preset_count != presets.len()
                || rt
                    .preset_names
                    .iter()
                    .zip(presets.iter())
                    .any(|(a, b)| a != &b.name)
            {
                rebuild_preset_submenu(rt, presets, current_preset_idx);
            } else if rt.current_preset_idx != current_preset_idx {
                if let Some(prev) = rt.preset_items.get(rt.current_preset_idx) {
                    prev.set_checked(false);
                }
                if let Some(next) = rt.preset_items.get(current_preset_idx) {
                    next.set_checked(true);
                }
                rt.current_preset_idx = current_preset_idx;
            }

            let visible_now = win32_is_visible(self.hwnd).unwrap_or(self.window_visible);
            self.window_visible = visible_now;
            if rt.window_visible != visible_now {
                rt.window_visible = visible_now;
                rt.toggle_window_item.set_text(if visible_now {
                    "Hide to Tray"
                } else {
                    "Show SoundDrive"
                });
            }

            let preset_name = presets.get(current_preset_idx).map(|p| p.name.as_str());
            let tip = format_tooltip(power, ab_bypass, preset_name);
            if tip != rt.last_tooltip {
                let _ = rt.tray_icon.set_tooltip(Some(&tip));
                rt.last_tooltip = tip;
            }
        });
    }

    /// Unregisters the tray icon cleanly before exiting the process.
    pub fn shutdown(&self) {
        TRAY_RUNTIME.with(|cell| {
            *cell.borrow_mut() = None;
        });
    }
}

impl Drop for TrayController {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn rebuild_preset_submenu(rt: &mut TrayRuntime, presets: &[Preset], current_preset_idx: usize) {
    while let Some(item) = rt.preset_submenu.remove_at(0) {
        drop(item);
    }
    rt.preset_items.clear();
    rt.preset_names.clear();
    for (idx, preset) in presets.iter().enumerate() {
        let item = CheckMenuItem::with_id(
            format!("{ID_PRESET_PREFIX}{idx}"),
            &preset.name,
            true,
            idx == current_preset_idx,
            None,
        );
        let _ = rt.preset_submenu.append(&item);
        rt.preset_items.push(item);
        rt.preset_names.push(preset.name.clone());
    }
    rt.last_preset_count = presets.len();
    rt.current_preset_idx = current_preset_idx;
}

fn handle_tray_icon_event(bridge: &TrayBridge, event: TrayIconEvent) {
    let should_toggle = matches!(
        event,
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } | TrayIconEvent::DoubleClick {
            button: MouseButton::Left,
            ..
        }
    );
    if !should_toggle {
        return;
    }

    // Wake hidden/minimized/unfocused window directly on Windows so WM_PAINT runs immediately.
    let visible = win32_is_visible(bridge.hwnd).unwrap_or(true);
    let minimized = win32_is_minimized(bridge.hwnd);
    let foreground = win32_is_foreground(bridge.hwnd);

    if !visible || minimized || !foreground {
        win32_show_and_focus(bridge.hwnd);
        TRAY_RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow_mut().as_mut() {
                rt.window_visible = true;
                rt.toggle_window_item.set_text("Hide to Tray");
            }
        });
    } else {
        push_action(bridge, TrayAction::ToggleWindow);
    }
    bridge.egui_ctx.request_repaint();
}

fn handle_menu_event(bridge: &TrayBridge, id: MenuId) {
    let raw = id.as_ref();
    if raw == ID_TOGGLE_WINDOW {
        let visible = win32_is_visible(bridge.hwnd).unwrap_or(true);
        if !visible || win32_is_minimized(bridge.hwnd) {
            win32_show_and_focus(bridge.hwnd);
            TRAY_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    rt.window_visible = true;
                    rt.toggle_window_item.set_text("Hide to Tray");
                }
            });
        } else {
            push_action(bridge, TrayAction::ToggleWindow);
        }
        bridge.egui_ctx.request_repaint();
    } else if raw == ID_TOGGLE_POWER {
        TRAY_RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow_mut().as_mut() {
                rt.power = !rt.power;
                rt.power_item.set_checked(rt.power);
                let name = rt.preset_names.get(rt.current_preset_idx).map(|s| s.as_str());
                let tip = format_tooltip(rt.power, rt.ab_bypass, name);
                let _ = rt.tray_icon.set_tooltip(Some(&tip));
                rt.last_tooltip = tip;
            }
        });
        push_action(bridge, TrayAction::TogglePower);
        bridge.egui_ctx.request_repaint();
    } else if raw == ID_TOGGLE_BYPASS {
        TRAY_RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow_mut().as_mut() {
                rt.ab_bypass = !rt.ab_bypass;
                rt.bypass_item.set_checked(rt.ab_bypass);
                let name = rt.preset_names.get(rt.current_preset_idx).map(|s| s.as_str());
                let tip = format_tooltip(rt.power, rt.ab_bypass, name);
                let _ = rt.tray_icon.set_tooltip(Some(&tip));
                rt.last_tooltip = tip;
            }
        });
        push_action(bridge, TrayAction::ToggleBypass);
        bridge.egui_ctx.request_repaint();
    } else if let Some(idx_str) = raw.strip_prefix(ID_PRESET_PREFIX) {
        if let Ok(idx) = idx_str.parse::<usize>() {
            TRAY_RUNTIME.with(|cell| {
                if let Some(rt) = cell.borrow_mut().as_mut() {
                    if let Some(prev) = rt.preset_items.get(rt.current_preset_idx) {
                        prev.set_checked(false);
                    }
                    if let Some(next) = rt.preset_items.get(idx) {
                        next.set_checked(true);
                    }
                    rt.current_preset_idx = idx;
                    let name = rt.preset_names.get(idx).map(|s| s.as_str());
                    let tip = format_tooltip(rt.power, rt.ab_bypass, name);
                    let _ = rt.tray_icon.set_tooltip(Some(&tip));
                    rt.last_tooltip = tip;
                }
            });
            push_action(bridge, TrayAction::SelectPreset(idx));
            bridge.egui_ctx.request_repaint();
        }
    } else if raw == ID_EXIT {
        let visible = win32_is_visible(bridge.hwnd).unwrap_or(true);
        if !visible {
            // Drop tray icon immediately before exiting when hidden so no ghost icon lingers.
            TRAY_RUNTIME.with(|cell| {
                *cell.borrow_mut() = None;
            });
            std::process::exit(0);
        } else {
            push_action(bridge, TrayAction::Exit);
            bridge.egui_ctx.request_repaint();
        }
    }
}

fn push_action(bridge: &TrayBridge, action: TrayAction) {
    if let Ok(mut guard) = bridge.actions.lock() {
        guard.push(action);
    }
}

pub fn format_tooltip(power: bool, ab_bypass: bool, preset_name: Option<&str>) -> String {
    let preset = preset_name.unwrap_or("General");
    if !power {
        format!("SoundDrive — Off ({preset})")
    } else if ab_bypass {
        format!("SoundDrive — A/B Bypassed ({preset})")
    } else {
        format!("SoundDrive — Active ({preset})")
    }
}

#[cfg(target_os = "windows")]
pub fn extract_hwnd(cc: &eframe::CreationContext<'_>) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    cc.window_handle().ok().and_then(|handle| match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
        _ => None,
    })
}

#[cfg(not(target_os = "windows"))]
pub fn extract_hwnd(_cc: &eframe::CreationContext<'_>) -> Option<isize> {
    None
}

#[cfg(target_os = "windows")]
fn win32_is_visible(hwnd: Option<isize>) -> Option<bool> {
    use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;
    hwnd.map(|h| unsafe { IsWindowVisible(h as _) != 0 })
}

#[cfg(not(target_os = "windows"))]
fn win32_is_visible(_hwnd: Option<isize>) -> Option<bool> {
    None
}

#[cfg(target_os = "windows")]
fn win32_is_minimized(hwnd: Option<isize>) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::IsIconic;
    hwnd.is_some_and(|h| unsafe { IsIconic(h as _) != 0 })
}

#[cfg(not(target_os = "windows"))]
fn win32_is_minimized(_hwnd: Option<isize>) -> bool {
    false
}

#[cfg(target_os = "windows")]
fn win32_is_foreground(hwnd: Option<isize>) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    hwnd.is_some_and(|h| unsafe { GetForegroundWindow() == h as _ })
}

#[cfg(not(target_os = "windows"))]
fn win32_is_foreground(_hwnd: Option<isize>) -> bool {
    false
}

#[cfg(target_os = "windows")]
fn win32_show_and_focus(hwnd: Option<isize>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    if let Some(h) = hwnd {
        unsafe {
            ShowWindow(h as _, SW_SHOW);
            ShowWindow(h as _, SW_RESTORE);
            SetForegroundWindow(h as _);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn win32_show_and_focus(_hwnd: Option<isize>) {}

#[cfg(target_os = "windows")]
fn win32_hide_window(hwnd: Option<isize>) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    if let Some(h) = hwnd {
        unsafe {
            ShowWindow(h as _, SW_HIDE);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn win32_hide_window(_hwnd: Option<isize>) {}

#[cfg(test)]
mod tests {
    use super::format_tooltip;

    #[test]
    fn tooltip_reflects_power_bypass_and_preset() {
        assert_eq!(
            format_tooltip(true, false, Some("Music")),
            "SoundDrive — Active (Music)"
        );
        assert_eq!(
            format_tooltip(true, true, Some("General")),
            "SoundDrive — A/B Bypassed (General)"
        );
        assert_eq!(
            format_tooltip(false, false, Some("Voice")),
            "SoundDrive — Off (Voice)"
        );
    }
}

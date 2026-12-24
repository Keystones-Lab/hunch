//! The search bar's window: where it opens, in which mode, and how tall it is.

use crate::platform::paste;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Emitter, Manager};

/// What the search bar is for: finding and opening a file, or finding
/// something to paste into the app the user is typing in.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum SpotlightMode {
    /// Ctrl+Win+Space: Enter opens the result.
    Search,
    /// Ctrl+Shift+Space: opens at the text box, and Enter pastes the result there.
    Paste,
}

#[derive(Serialize, Clone)]
struct SpotlightShown {
    /// The app a result pastes into, or none when Spotlight opened over Hunch.
    target: Option<String>,
    mode: SpotlightMode,
}

static SPOTLIGHT_MODE: Mutex<SpotlightMode> = Mutex::new(SpotlightMode::Search);

/// Set when the paste bar opened above the text box: the bar's bottom edge, in
/// screen pixels, so its results grow upward instead of covering the text box.
static SPOTLIGHT_BOTTOM: Mutex<Option<i32>> = Mutex::new(None);

/// Logical width of the search bar. Its height follows its content.
const SPOTLIGHT_WIDTH: f64 = 640.0;

/// A shortcut opens the search bar in its mode, and closes it when it is
/// already open in that mode.
pub fn toggle(app: &tauri::AppHandle, mode: SpotlightMode) {
    let open = app
        .get_webview_window("spotlight")
        .is_some_and(|win| win.is_visible().unwrap_or(false));
    let same = SPOTLIGHT_MODE.lock().is_ok_and(|m| *m == mode);
    if open && same {
        hide(app);
    } else {
        show(app, mode);
    }
}

pub fn show(app: &tauri::AppHandle, mode: SpotlightMode) {
    // Wispr-style: only the overlay window — do NOT raise the main dashboard.
    if let Some(win) = app.get_webview_window("spotlight") {
        let already_open = win.is_visible().unwrap_or(false);
        // The app the user was typing in, so a result can be pasted back into
        // it. When switching modes the bar is in front, so keep the one we had.
        let target = if already_open {
            paste::target_app()
        } else {
            paste::remember_target()
        };
        if let Ok(mut current) = SPOTLIGHT_MODE.lock() {
            *current = mode;
        }
        if mode == SpotlightMode::Search || !place_spotlight_at_typing(app, &win) {
            place_spotlight(app, &win);
        }
        let _ = win.show();
        let _ = win.set_focus();
        let _ = win.emit("spotlight-shown", SpotlightShown { target, mode });
    }
}

pub fn hide(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("spotlight") {
        let _ = win.hide();
    }
}

/// Fits the search bar's window to its content.
pub fn resize(app: &tauri::AppHandle, height: f64) {
    if let Some(win) = app.get_webview_window("spotlight") {
        let height = height.clamp(48.0, 520.0);
        let _ = win.set_size(tauri::LogicalSize::new(SPOTLIGHT_WIDTH, height));
        // Opened above a text box: keep the bottom edge still, so results grow
        // upward instead of covering what the user is typing.
        let bottom = SPOTLIGHT_BOTTOM.lock().ok().and_then(|b| *b);
        if let (Some(bottom), Ok(position), Ok(scale)) =
            (bottom, win.outer_position(), win.scale_factor())
        {
            let top = bottom - (height * scale).round() as i32;
            let _ = win.set_position(tauri::PhysicalPosition::new(position.x, top));
        }
    }
}

fn anchor_bottom(bottom: Option<i32>) {
    if let Ok(mut slot) = SPOTLIGHT_BOTTOM.lock() {
        *slot = bottom;
    }
}

/// Centres the search bar near the top of the screen the pointer is on.
fn place_spotlight(app: &tauri::AppHandle, win: &tauri::WebviewWindow) {
    anchor_bottom(None);
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| win.primary_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let (origin, size) = (monitor.position(), monitor.size());
        let width = SPOTLIGHT_WIDTH * monitor.scale_factor();
        let _ = win.set_position(tauri::PhysicalPosition::new(
            origin.x + ((size.width as f64 - width) / 2.0) as i32,
            origin.y + (size.height as f64 * 0.2) as i32,
        ));
    }
}

/// Puts the paste bar where the user is typing: just under the text box, or
/// just above it when it sits low on the screen, as chat boxes do. Returns
/// false when that place is not known.
fn place_spotlight_at_typing(app: &tauri::AppHandle, win: &tauri::WebviewWindow) -> bool {
    let Some(spot) = paste::typing_spot() else {
        return false;
    };
    let (cx, cy) = ((spot.left + spot.right) / 2, (spot.top + spot.bottom) / 2);
    let Some(monitor) = app.monitor_from_point(cx as f64, cy as f64).ok().flatten() else {
        return false;
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let (left, top) = (area.position.x, area.position.y);
    let (right, bottom) = (left + area.size.width as i32, top + area.size.height as i32);
    let px = |logical: f64| (logical * scale).round() as i32;
    let (width, gap) = (px(SPOTLIGHT_WIDTH), px(6.0));

    let x = if spot.precise {
        spot.left
    } else {
        (spot.left + spot.right - width) / 2
    };
    let x = x.clamp(left + gap, (right - width - gap).max(left + gap));
    if !spot.precise {
        // Only the window is known: open over it, near its top.
        anchor_bottom(None);
        let y = spot.top + (spot.bottom - spot.top) / 5;
        let _ = win.set_position(tauri::PhysicalPosition::new(x, y.max(top)));
        return true;
    }
    // Room for the bar with a few results under the text box?
    if spot.bottom + gap + px(320.0) <= bottom {
        anchor_bottom(None);
        let _ = win.set_position(tauri::PhysicalPosition::new(x, spot.bottom + gap));
    } else {
        let anchor = (spot.top - gap).max(top + px(56.0));
        anchor_bottom(Some(anchor));
        let height = win
            .outer_size()
            .map(|s| s.height as i32)
            .unwrap_or(px(56.0));
        let _ = win.set_position(tauri::PhysicalPosition::new(x, anchor - height));
    }
    true
}

//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Crosshair overlay: a small transparent window that never takes focus or the mouse, kept in the
//! exact centre of the monitor you are playing on and put back on top of everything several times
//! a second. It is an ordinary window drawn by Windows over the game: nothing is injected into the
//! game, so it works with any game shown in windowed or borderless full screen. Exclusive full
//! screen hands the whole screen to the game, and no window can be drawn over it.

use crate::native;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "crosshair";
/// The overlay window is a fixed square of physical pixels; the largest crosshair fits inside.
const BOX: i32 = 200;

static HWND: AtomicIsize = AtomicIsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);
static FULLSCREEN_ONLY: AtomicBool = AtomicBool::new(false);
static OFFSET: Mutex<(i32, i32)> = Mutex::new((0, 0));
static STARTED: AtomicBool = AtomicBool::new(false);

/// The crosshair settings the overlay page draws.
pub fn config(prefs: &Value) -> Value {
    json!({
        "on": prefs["crosshair"], "style": prefs["crosshairStyle"], "color": prefs["crosshairColor"],
        "size": prefs["crosshairSize"], "thickness": prefs["crosshairThickness"], "gap": prefs["crosshairGap"],
        "opacity": prefs["crosshairOpacity"], "outline": prefs["crosshairOutline"],
    })
}

fn window(handle: &AppHandle) -> Option<tauri::WebviewWindow> {
    if let Some(w) = handle.get_webview_window(LABEL) {
        return Some(w);
    }
    let w = WebviewWindowBuilder::new(handle, LABEL, WebviewUrl::App("crosshair.html".into()))
        .title("Bear Performance Crosshair")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .inner_size(BOX as f64, BOX as f64)
        .build()
        .ok()?;
    let _ = w.set_ignore_cursor_events(true);
    if let Ok(hwnd) = w.hwnd() {
        let hwnd = hwnd.0 as isize;
        native::make_overlay(hwnd);
        HWND.store(hwnd, Ordering::SeqCst);
    }
    Some(w)
}

/// Applies the saved settings: creates, redraws, shows or hides the overlay.
pub fn sync(handle: &AppHandle, prefs: &Value) {
    let on = prefs["crosshair"] == true;
    FULLSCREEN_ONLY.store(prefs["crosshairFullscreenOnly"] == true, Ordering::SeqCst);
    *OFFSET.lock().unwrap() = (prefs["crosshairX"].as_i64().unwrap_or(0) as i32, prefs["crosshairY"].as_i64().unwrap_or(0) as i32);
    if on {
        if window(handle).is_some() {
            let _ = handle.emit_to(LABEL, "crosshair", config(prefs));
        }
        start_keeper();
    } else {
        let hwnd = HWND.load(Ordering::SeqCst);
        if hwnd != 0 {
            native::hide_window(hwnd);
        }
    }
    ON.store(on, Ordering::SeqCst);
}

/// Every 250 ms: centre on the monitor in use and stay above everything (games, taskbar, other
/// "always on top" windows). Hidden over the desktop when only full screen is wanted.
fn start_keeper() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let own = std::process::id();
        let mut shown = false;
        loop {
            std::thread::sleep(Duration::from_millis(250));
            let hwnd = HWND.load(Ordering::SeqCst);
            if hwnd == 0 || !ON.load(Ordering::SeqCst) {
                shown = false;
                continue;
            }
            let front = native::foreground();
            let playing = front.as_ref().is_some_and(|f| f.fullscreen && !f.shell && f.pid != own);
            if FULLSCREEN_ONLY.load(Ordering::SeqCst) && !playing {
                if shown {
                    native::hide_window(hwnd);
                    shown = false;
                }
                continue;
            }
            // The monitor of the window in front; our own window or the desktop keep the main one.
            let monitor = front.filter(|f| !f.shell && f.pid != own).map(|f| f.monitor).or_else(native::primary_monitor);
            let Some(m) = monitor else { continue };
            let (dx, dy) = *OFFSET.lock().unwrap();
            let x = m.left + (m.right - m.left) / 2 - BOX / 2 + dx;
            let y = m.top + (m.bottom - m.top) / 2 - BOX / 2 + dy;
            native::place_topmost(hwnd, x, y, BOX, BOX);
            shown = true;
        }
    });
}

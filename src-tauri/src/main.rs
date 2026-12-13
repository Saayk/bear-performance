// Bear Performance — by Bear Client · developed by Saayk · MIT License
// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    bear_performance::run()
}

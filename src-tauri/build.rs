// Bear Performance — by Bear Client · developed by Saayk · MIT License
// The program always starts as the current user (`asInvoker`) so it opens even when UAC is off, the
// account is not an administrator or the prompt is declined. In release builds the app asks Windows
// for administrator rights itself right after it starts (see lib.rs) and falls back to a limited mode
// with an "Restart as administrator" button when it does not get them.
fn main() {
    let level = "asInvoker";
    let manifest = include_str!("app.manifest").replace("{{LEVEL}}", level);
    let windows = tauri_build::WindowsAttributes::new().app_manifest(manifest);
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("tauri build");
}

// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Release builds ask Windows for administrator rights (every system tweak needs them). Debug builds
// run as the current user so `npm run dev` works from a normal terminal: the UI then shows the
// "not administrator" warning and system changes fail cleanly.
fn main() {
    let level = if std::env::var("PROFILE").as_deref() == Ok("release") { "requireAdministrator" } else { "asInvoker" };
    let manifest = include_str!("app.manifest").replace("{{LEVEL}}", level);
    let windows = tauri_build::WindowsAttributes::new().app_manifest(manifest);
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("tauri build");
}

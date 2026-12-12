//! Bear Performance: Windows optimization for gaming. Tauri app shell: commands the UI calls,
//! native confirmations, tray, start with Windows and background tasks.

mod boost;
mod catalog;
mod cleaner;
mod engine;
mod games;
mod monitor;
mod native;
mod network;
mod startup;
mod store;
mod sys;
mod updates;

use boost::{Boost, Options};
use cleaner::Cleaner;
use engine::Engine;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use store::Db;
use sys::Res;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_notification::NotificationExt;

const TASK: &str = "Bear Performance";
const OLD_TASKS: &[&str] = &["RealOptimizer"];

#[derive(Clone)]
struct App {
    db: Db,
    engine: Engine,
    cleaner: Arc<Cleaner>,
    boost: Arc<Boost>,
    admin: bool,
    startup: Arc<AtomicBool>,
    handle: AppHandle,
}

impl App {
    fn prefs(&self) -> Value {
        store::preferences(&self.db)
    }

    fn english(&self) -> bool {
        self.prefs()["language"] == "en"
    }

    fn t<'a>(&self, es: &'a str, en: &'a str) -> &'a str {
        if self.english() {
            en
        } else {
            es
        }
    }

    fn notify(&self, es: &str, en: &str) {
        if self.prefs()["notifications"] != true {
            return;
        }
        let _ = self.handle.notification().builder().title("Bear Performance").body(self.t(es, en)).show();
    }

    /// A native confirmation the page cannot skip. Blocks: call from a worker thread only.
    fn confirm(&self, es: &str, en: &str) -> bool {
        let english = self.english();
        let mut dialog = self
            .handle
            .dialog()
            .message(if english { en } else { es })
            .title("Bear Performance")
            .kind(MessageDialogKind::Info)
            .buttons(MessageDialogButtons::OkCancelCustom(
                (if english { "Confirm" } else { "Confirmar" }).into(),
                (if english { "Cancel" } else { "Cancelar" }).into(),
            ));
        if let Some(window) = self.handle.get_webview_window("main") {
            dialog = dialog.parent(&window);
        }
        dialog.blocking_show()
    }

    fn sync_boost(&self) {
        let p = self.prefs();
        if p["boost"] == true {
            if !self.boost.running() {
                let games = store::games(&self.db).into_iter().map(|g| g.path.rsplit('\\').next().unwrap_or(&g.path).to_string()).collect();
                self.boost.start(Options {
                    games,
                    priority: p["boostPriority"] != false,
                    lower_background: p["boostBackground"] != false,
                    timer: p["boostTimer"] != false,
                    standby: p["boostStandby"] != false,
                    plan: p["boostPlan"] != false,
                });
            }
        } else if self.boost.running() {
            self.boost.stop();
        }
    }

    fn restart_boost(&self) {
        if self.boost.running() {
            self.boost.stop();
            self.sync_boost();
        }
    }

    fn preferences_view(&self) -> Value {
        let mut p = self.prefs();
        p["version"] = json!(env!("CARGO_PKG_VERSION"));
        p["admin"] = json!(self.admin);
        p["startup"] = json!(self.startup.load(Ordering::SeqCst));
        p
    }

    fn games_view(&self) -> Value {
        let applied: Vec<String> = self.engine.changes().into_iter().map(|c| c.id).collect();
        let games: Vec<Value> = store::games(&self.db)
            .into_iter()
            .map(|g| json!({ "path": g.path, "name": g.name, "added": g.added, "optimized": applied.contains(&format!("game:{}", g.path)) }))
            .collect();
        json!({ "games": games, "boost": self.boost.view() })
    }
}

/// Runs blocking work (registry, powercfg, PowerShell, dialogs) off the async runtime.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Res<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())?
}

// --- start with Windows (Task Scheduler: the only way an elevated app starts at sign-in without UAC) --

fn schtasks() -> std::path::PathBuf {
    sys::system32().join("schtasks.exe")
}

fn task_exists(name: &str) -> bool {
    sys::exec(&schtasks(), &["/Query", "/TN", name], Duration::from_secs(15)).code == 0
}

fn set_task(on: bool) -> Res<()> {
    if on {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let command = format!("\"{}\" --hidden", exe.display());
        sys::run(&schtasks(), &["/Create", "/TN", TASK, "/TR", &command, "/SC", "ONLOGON", "/RL", "HIGHEST", "/F"], Duration::from_secs(15))?;
    } else {
        sys::exec(&schtasks(), &["/Delete", "/TN", TASK, "/F"], Duration::from_secs(15));
    }
    Ok(())
}

/// A "start with Windows" task left by the Electron versions becomes ours.
fn migrate_tasks() -> bool {
    let mut had = false;
    for old in OLD_TASKS {
        if task_exists(old) {
            sys::exec(&schtasks(), &["/Delete", "/TN", old, "/F"], Duration::from_secs(15));
            had = true;
        }
    }
    had && set_task(true).is_ok()
}

fn restore_point() -> &'static str {
    match sys::ps("Checkpoint-Computer -Description 'Bear Performance' -RestorePointType 'MODIFY_SETTINGS'; ConvertTo-Json $true", 120) {
        Ok(_) => "created",
        Err(_) => "unavailable",
    }
}

// --- commands -------------------------------------------------------------------------------------

type S<'a> = tauri::State<'a, App>;

#[tauri::command]
fn preferences(app: S) -> Value {
    app.preferences_view()
}

#[tauri::command]
async fn save_preferences(app: S<'_>, settings: Value) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        store::save_preferences(&a.db, &settings)?;
        if let Some(on) = settings["startup"].as_bool() {
            if on != a.startup.load(Ordering::SeqCst) && !cfg!(debug_assertions) {
                set_task(on)?;
                a.startup.store(task_exists(TASK), Ordering::SeqCst);
            }
        }
        update_tray(&a.handle, &a.prefs());
        a.sync_boost();
        Ok(a.preferences_view())
    })
    .await
}

#[tauri::command]
fn snapshot() -> Value {
    monitor::live()
}

#[tauri::command]
async fn hardware() -> Res<Value> {
    blocking(|| Ok(monitor::hardware())).await
}

#[tauri::command]
async fn processes() -> Res<Value> {
    blocking(monitor::processes).await
}

#[tauri::command]
async fn drivers() -> Res<Value> {
    blocking(|| monitor::read("drivers")).await
}

#[tauri::command]
async fn device_issues() -> Res<Value> {
    blocking(|| monitor::read("deviceIssues")).await
}

#[tauri::command]
async fn export_report(app: S<'_>) -> Res<bool> {
    let a = app.inner().clone();
    blocking(move || {
        let Some(path) = a.handle.dialog().file().add_filter("JSON", &["json"]).set_file_name("Bear-Performance-hardware.json").blocking_save_file() else { return Ok(false) };
        let path = path.into_path().map_err(|e| e.to_string())?;
        let mut report = monitor::hardware();
        report["drivers"] = monitor::read("drivers").unwrap_or(Value::Null);
        report["deviceIssues"] = monitor::read("deviceIssues").unwrap_or(Value::Null);
        std::fs::write(path, serde_json::to_string_pretty(&report).unwrap()).map_err(|e| e.to_string())?;
        Ok(true)
    })
    .await
}

#[tauri::command]
async fn tweaks(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || Ok(a.engine.status())).await
}

#[tauri::command]
async fn apply_tweaks(app: S<'_>, ids: Vec<String>) -> Res<Value> {
    if ids.is_empty() || ids.len() > 64 {
        return Err("invalid-selection".into());
    }
    let a = app.inner().clone();
    blocking(move || {
        let english = a.english();
        let names: Vec<String> = catalog::tweaks().iter().filter(|t| ids.iter().any(|i| i == t.id)).map(|t| format!("• {}", if english { t.en[0] } else { t.es[0] })).collect();
        let point = a.prefs()["restorePoint"] == true;
        let note_es = if point { "\n\nAntes se creará un punto de restauración de Windows." } else { "" };
        let note_en = if point { "\n\nA Windows restore point will be created first." } else { "" };
        if !a.confirm(
            &format!("Se aplicarán estas optimizaciones. Bear Performance guarda cada valor anterior para poder restaurarlo:\n\n{}{note_es}", names.join("\n")),
            &format!("These optimizations will be applied. Bear Performance saves every previous value so it can restore it:\n\n{}{note_en}", names.join("\n")),
        ) {
            return Ok(Value::Bool(false));
        }
        let restore = if point { restore_point() } else { "skipped" };
        let mut report = a.engine.apply(&ids);
        report["restorePoint"] = json!(restore);
        Ok(report)
    })
    .await
}

#[tauri::command]
async fn restore_tweak(app: S<'_>, id: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        if !a.confirm("¿Restaurar los valores que había antes de esta optimización?", "Restore the values from before this optimization?") {
            return Ok(Value::Bool(false));
        }
        a.engine.restore(&id).map(Value::Bool)
    })
    .await
}

#[tauri::command]
async fn restore_all(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        if !a.confirm("¿Deshacer todas las optimizaciones de Bear Performance?", "Undo every Bear Performance optimization?") {
            return Ok(Value::Bool(false));
        }
        Ok(a.engine.restore_all())
    })
    .await
}

#[tauri::command]
async fn clean_scan(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || Ok(a.cleaner.scan())).await
}

#[tauri::command]
async fn clean(app: S<'_>, ids: Vec<String>) -> Res<Value> {
    if ids.is_empty() || ids.iter().any(|i| !Cleaner::is_place(i)) {
        return Err("invalid-selection".into());
    }
    let a = app.inner().clone();
    blocking(move || {
        if !a.confirm("¿Limpiar las categorías elegidas? Los archivos borrados no van a la papelera.", "Clean the selected categories? Deleted files do not go to the Recycle Bin.") {
            return Ok(Value::Bool(false));
        }
        Ok(a.cleaner.clean(&ids, false))
    })
    .await
}

#[tauri::command]
async fn startup_list() -> Res<Value> {
    blocking(|| Ok(Value::Array(startup::list()))).await
}

#[tauri::command]
async fn startup_toggle(id: String, enabled: bool) -> Res<Value> {
    blocking(move || startup::toggle(&id, enabled).map(Value::Array)).await
}

#[tauri::command]
async fn gateway() -> Res<Value> {
    blocking(network::probe_gateway).await
}

#[tauri::command]
async fn dns_benchmark() -> Res<Value> {
    blocking(network::benchmark_dns).await
}

#[tauri::command]
async fn dns_apply(app: S<'_>, id: String) -> Res<Value> {
    let resolver = network::RESOLVERS.iter().find(|r| r.id == id).ok_or("invalid-resolver")?;
    let a = app.inner().clone();
    blocking(move || {
        let servers = resolver.servers.join(", ");
        if !a.confirm(
            &format!("¿Usar los DNS de {} ({servers})? Se pueden restaurar desde Restauración.", resolver.name),
            &format!("Use {} DNS ({servers})? You can restore it from Restore.", resolver.name),
        ) {
            return Ok(Value::Bool(false));
        }
        let _ = a.engine.restore("dns");
        let ops = network::dns_ops(&resolver.servers)?;
        a.engine.apply_custom("dns", &ops, "none").map(Value::Bool)
    })
    .await
}

#[tauri::command]
fn memory() -> Value {
    match native::memory_lists() {
        Some([free, standby, modified]) => json!({ "free": free, "standby": standby, "modified": modified, "total": native::memory().0 }),
        None => Value::Null,
    }
}

#[tauri::command]
async fn check_update() -> Res<Value> {
    blocking(|| updates::check(env!("CARGO_PKG_VERSION"))).await
}

/// Downloads and starts the new installer, then closes Bear Performance so it can be replaced.
#[tauri::command]
async fn install_update(app: S<'_>) -> Res<()> {
    blocking(|| updates::install(env!("CARGO_PKG_VERSION"))).await?;
    let handle = app.handle.clone();
    app.boost.stop();
    handle.exit(0);
    Ok(())
}

#[tauri::command]
async fn purge_standby() -> Res<Value> {
    blocking(|| {
        let before = native::memory_lists();
        let status = native::purge_standby();
        std::thread::sleep(Duration::from_millis(300));
        let after = native::memory_lists();
        let freed = match (before, after) {
            (Some(b), Some(a)) => a[0].saturating_sub(b[0]),
            _ => 0,
        };
        Ok(json!({ "status": status, "freed": freed, "after": after }))
    })
    .await
}

#[tauri::command]
fn games_list(app: S) -> Value {
    app.games_view()
}

#[tauri::command]
async fn add_game(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let picked = a.handle.dialog().file().set_title(a.t("Elige el ejecutable del juego", "Choose the game executable")).add_filter(a.t("Programas", "Programs"), &["exe"]).blocking_pick_file();
        if let Some(path) = picked.and_then(|p| p.into_path().ok()) {
            let text = path.to_string_lossy().into_owned();
            if text.to_lowercase().ends_with(".exe") {
                let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if store::add_game(&a.db, &text, &name) {
                    a.restart_boost();
                }
            }
        }
        Ok(a.games_view())
    })
    .await
}

#[tauri::command]
async fn detect_games(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let found = games::detect();
        let added = found.iter().filter(|g| store::add_game(&a.db, &g.path, &g.name)).count();
        if added > 0 {
            a.restart_boost();
        }
        let mut view = a.games_view();
        view["found"] = json!(found.len());
        view["added"] = json!(added);
        Ok(view)
    })
    .await
}

#[tauri::command]
async fn optimize_game(app: S<'_>, path: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        if !store::games(&a.db).iter().any(|g| g.path == path) {
            return Err("unknown-game".into());
        }
        a.engine.apply_custom(&format!("game:{path}"), &catalog::game_ops(&path), "none")?;
        Ok(a.games_view())
    })
    .await
}

#[tauri::command]
async fn optimize_all_games(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let failed: Vec<String> = store::games(&a.db)
            .into_iter()
            .filter(|g| a.engine.apply_custom(&format!("game:{}", g.path), &catalog::game_ops(&g.path), "none").is_err())
            .map(|g| g.name)
            .collect();
        let mut view = a.games_view();
        view["failed"] = json!(failed);
        Ok(view)
    })
    .await
}

#[tauri::command]
async fn restore_game(app: S<'_>, path: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        a.engine.restore(&format!("game:{path}"))?;
        Ok(a.games_view())
    })
    .await
}

#[tauri::command]
async fn remove_game(app: S<'_>, path: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let _ = a.engine.restore(&format!("game:{path}"));
        store::remove_game(&a.db, &path);
        a.restart_boost();
        Ok(a.games_view())
    })
    .await
}

// --- window, tray, lifecycle ----------------------------------------------------------------------

fn show_main(handle: &AppHandle) {
    if let Some(w) = handle.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn tray_menu(handle: &AppHandle, english: bool) -> tauri::Result<Menu<tauri::Wry>> {
    let open = MenuItem::with_id(handle, "open", if english { "Open Bear Performance" } else { "Abrir Bear Performance" }, true, None::<&str>)?;
    let quit = MenuItem::with_id(handle, "quit", if english { "Exit" } else { "Salir" }, true, None::<&str>)?;
    Menu::with_items(handle, &[&open, &quit])
}

fn update_tray(handle: &AppHandle, prefs: &Value) {
    if let Some(tray) = handle.tray_by_id("main") {
        let _ = tray.set_visible(prefs["tray"] == true);
        if let Ok(menu) = tray_menu(handle, prefs["language"] == "en") {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn build_tray(handle: &AppHandle, prefs: &Value) -> tauri::Result<TrayIcon> {
    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("Bear Performance")
        .menu(&tray_menu(handle, prefs["language"] == "en")?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = handle.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let tray = builder.build(handle)?;
    tray.set_visible(prefs["tray"] == true)?;
    Ok(tray)
}

/// Startup work that may take a while: never blocks the window.
fn background_start(a: App) {
    std::thread::spawn(move || {
        if !cfg!(debug_assertions) {
            let exists = task_exists(TASK) || migrate_tasks();
            a.startup.store(exists, Ordering::SeqCst);
        }
        a.boost.recover();
        a.sync_boost();
        let p = a.prefs();
        let last = a.cleaner.last_automatic().and_then(|t| store::parse_iso(&t));
        let now = store::parse_iso(&store::now_iso()).unwrap_or(0);
        if p["autoClean"] == true && last.is_none_or(|l| now - l > 7 * 86_400_000) {
            let ids: Vec<String> = ["user-temp", "windows-temp", "crash-dumps", "update-cache"].iter().map(|s| s.to_string()).collect();
            let result = a.cleaner.clean(&ids, true);
            let freed = result["freed"].as_u64().unwrap_or(0);
            if freed > 50 * 1024 * 1024 {
                let gb = format!("{:.2}", freed as f64 / 1024f64.powi(3));
                a.notify(&format!("Limpieza automática: {gb} GB liberados"), &format!("Automatic cleanup: {gb} GB freed"));
            }
        }
    });
}

pub fn run() {
    let hidden = std::env::args().any(|a| a == "--hidden");
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| {
            let handle = app.handle().clone();
            let dir = handle.path().app_data_dir()?;
            let db = store::open(&dir);
            let engine = Engine::new(db.clone());
            let notify_handle = handle.clone();
            let notify_db = db.clone();
            let boost = Arc::new(Boost::new(
                engine.clone(),
                Arc::new(move |game: Option<String>| {
                    let Some(game) = game else { return };
                    let p = store::preferences(&notify_db);
                    if p["notifications"] == true {
                        let body = if p["language"] == "en" { format!("Game Boost on: {game}") } else { format!("Game Boost activo: {game}") };
                        let _ = notify_handle.notification().builder().title("Bear Performance").body(body).show();
                    }
                }),
            ));
            let state = App {
                cleaner: Arc::new(Cleaner::new(db.clone())),
                db,
                engine,
                boost,
                admin: native::is_admin(),
                startup: Arc::new(AtomicBool::new(false)),
                handle: handle.clone(),
            };
            let prefs = state.prefs();
            build_tray(&handle, &prefs)?;
            app.manage(state.clone());
            background_start(state);
            if !(hidden && prefs["tray"] == true) {
                show_main(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // With the tray on, closing keeps Bear Performance running for Game Boost and automatic tasks.
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle().state::<App>();
                if app.prefs()["tray"] == true {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            preferences, save_preferences, snapshot, hardware, processes, drivers, device_issues, export_report,
            tweaks, apply_tweaks, restore_tweak, restore_all, clean_scan, clean, startup_list, startup_toggle,
            gateway, dns_benchmark, dns_apply, memory, purge_standby, games_list, add_game, detect_games,
            optimize_game, optimize_all_games, restore_game, remove_game, check_update, install_update
        ])
        .build(tauri::generate_context!())
        .expect("Bear Performance failed to start")
        .run(|handle, event| {
            if let RunEvent::Exit = event {
                if let Some(app) = handle.try_state::<App>() {
                    app.boost.stop();
                }
            }
        });
}

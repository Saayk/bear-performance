//! Bear Performance — Windows optimization for gaming.
//! by Bear Client · developed by Saayk · MIT License · github.com/Saayk/bear-performance
//!
//! Tauri app shell: commands the UI calls, native confirmations, tray, start with Windows,
//! automatic updates and background tasks.

mod boost;
mod catalog;
mod cleaner;
mod crosshair;
mod engine;
mod fps;
mod games;
mod monitor;
mod native;
mod network;
mod spot;
mod startup;
mod store;
mod sys;
mod updates;

use boost::{Boost, Options};
use cleaner::Cleaner;
use engine::Engine;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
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
const LINKS: &[(&str, &str)] = &[
    ("discord", "https://discord.gg/bearclient"),
    ("github", "https://github.com/Saayk/bear-performance"),
    ("releases", "https://github.com/Saayk/bear-performance/releases"),
    ("bearclient", "https://bearclient.com/descargar"),
];

#[derive(Clone)]
struct App {
    db: Db,
    engine: Engine,
    cleaner: Arc<Cleaner>,
    boost: Arc<Boost>,
    admin: bool,
    startup: Arc<AtomicBool>,
    handle: AppHandle,
    /// A downloaded and checked update waiting to be installed: (version, installer path).
    update: Arc<Mutex<Option<(String, String)>>>,
    updating: Arc<AtomicBool>,
    /// Whether the window got the Mica backdrop (Windows 11), so the page can be translucent.
    effects: Arc<AtomicBool>,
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

    fn boost_options(&self, extra: Option<String>) -> Options {
        let p = self.prefs();
        let mut games: Vec<String> = store::games(&self.db).into_iter().map(|g| g.path.rsplit('\\').next().unwrap_or(&g.path).to_string()).collect();
        games.extend(extra);
        Options {
            games,
            priority: p["boostPriority"] != false,
            lower_background: p["boostBackground"] != false,
            timer: p["boostTimer"] != false,
            standby: p["boostStandby"] != false,
            plan: p["boostPlan"] != false,
            timer_res: p["boostTimerMs"].as_u64().unwrap_or(5000) as u32,
            free_mb: p["boostFreeMb"].as_u64().unwrap_or(1024),
            services: p["boostServices"] != false,
        }
    }

    fn sync_boost(&self) {
        let p = self.prefs();
        if p["boost"] == true {
            if !self.boost.running() {
                self.boost.start(self.boost_options(None));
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
        p["effects"] = json!(self.effects.load(Ordering::SeqCst));
        p
    }

    /// Starts the silent installer helper and closes the app (once).
    fn install_pending(&self) -> bool {
        let Some((_, path)) = self.update.lock().unwrap().clone() else { return false };
        if self.updating.swap(true, Ordering::SeqCst) {
            return true;
        }
        if updates::apply(&path).is_err() {
            self.updating.store(false, Ordering::SeqCst);
            return false;
        }
        self.boost.stop();
        fps::stop();
        self.handle.exit(0);
        true
    }

    fn games_view(&self) -> Value {
        let applied: Vec<String> = self.engine.changes().into_iter().map(|c| c.id).collect();
        let games: Vec<Value> = store::games(&self.db)
            .into_iter()
            .map(|g| {
                let launcher = match g.launch.as_deref() {
                    Some(l) if l.starts_with("steam://") => "steam",
                    Some(l) if l.starts_with("com.epicgames") => "epic",
                    Some(l) if l.starts_with("riot:") => "riot",
                    _ => "exe",
                };
                json!({ "path": g.path, "name": g.name, "added": g.added, "optimized": applied.contains(&format!("game:{}", g.path)), "launcher": launcher, "plays": g.plays, "played": g.played })
            })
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
        let before = a.prefs();
        store::save_preferences(&a.db, &settings)?;
        // Changed Game Boost options apply right away, not at the next start.
        let after = a.prefs();
        let tuned = ["boostPriority", "boostBackground", "boostTimer", "boostStandby", "boostPlan", "boostServices", "boostTimerMs", "boostFreeMb"].iter().any(|k| before[*k] != after[*k]);
        if tuned {
            a.restart_boost();
        }
        if let Some(on) = settings["startup"].as_bool() {
            if on != a.startup.load(Ordering::SeqCst) && !cfg!(debug_assertions) {
                set_task(on)?;
                a.startup.store(task_exists(TASK), Ordering::SeqCst);
            }
        }
        update_tray(&a.handle, &a.prefs());
        a.sync_boost();
        crosshair::sync(&a.handle, &a.prefs());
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
async fn check_update(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let mut info = updates::check(env!("CARGO_PKG_VERSION"))?;
        info["ready"] = json!(a.update.lock().unwrap().as_ref().map(|u| u.0.clone()));
        Ok(info)
    })
    .await
}

#[tauri::command]
fn update_status(app: S) -> Value {
    json!({ "ready": app.update.lock().unwrap().as_ref().map(|u| u.0.clone()), "current": env!("CARGO_PKG_VERSION") })
}

/// Downloads (unless already done) and installs the new version silently; the app reopens itself.
#[tauri::command]
async fn install_update(app: S<'_>) -> Res<()> {
    let a = app.inner().clone();
    blocking(move || {
        if a.update.lock().unwrap().is_none() {
            let ready = updates::download(env!("CARGO_PKG_VERSION"))?;
            *a.update.lock().unwrap() = Some(ready);
        }
        if a.install_pending() {
            Ok(())
        } else {
            Err("update-run".into())
        }
    })
    .await
}

#[tauri::command]
fn open_link(id: String) -> Res<()> {
    let (_, url) = LINKS.iter().find(|(k, _)| *k == id).ok_or("invalid-link")?;
    if native::open_url(url) {
        Ok(())
    } else {
        Err("open-failed".into())
    }
}

// --- FPS --------------------------------------------------------------------------------------------

#[tauri::command]
async fn fps_live() -> Res<Value> {
    blocking(|| {
        fps::start()?;
        Ok(fps::live())
    })
    .await
}

fn process_name(pid: u32) -> Res<String> {
    native::processes().into_iter().find(|(p, _)| *p == pid).map(|(_, exe)| exe).ok_or_else(|| "fps-game-closed".to_string())
}

fn game_label(exe: &str) -> String {
    exe.trim_end_matches(".exe").trim_end_matches(".EXE").to_string()
}

/// Measures one game for `seconds` as it is right now and saves the result.
#[tauri::command]
async fn fps_measure(app: S<'_>, pid: u32, seconds: u64) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let exe = process_name(pid)?;
        let stats = fps::record(pid, seconds.clamp(10, 120))?;
        let id = store::add_fps_run(&a.db, &game_label(&exe), "manual", &stats);
        Ok(json!({ "id": id, "game": game_label(&exe), "stats": stats }))
    })
    .await
}

/// A/B test: the same game measured with Game Boost off, then on. Everything Game Boost changes is
/// put back between both halves; afterwards Game Boost returns to what the settings say.
#[tauri::command]
async fn fps_compare(app: S<'_>, pid: u32, seconds: u64) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let exe = process_name(pid)?;
        let seconds = seconds.clamp(10, 120);
        a.boost.stop();
        std::thread::sleep(Duration::from_secs(2));
        let off = fps::record(pid, seconds);
        let on = off.as_ref().ok().map(|_| {
            a.boost.start(a.boost_options(Some(exe.clone())));
            // The watcher looks every 3 s; give it time to boost the game before measuring.
            std::thread::sleep(Duration::from_secs(5));
            fps::record(pid, seconds)
        });
        a.boost.stop();
        a.sync_boost();
        let off = off?;
        let on = on.ok_or("fps-no-frames")??;
        let game = game_label(&exe);
        store::add_fps_run(&a.db, &game, "off", &off);
        store::add_fps_run(&a.db, &game, "on", &on);
        Ok(json!({ "game": game, "off": off, "on": on }))
    })
    .await
}

#[tauri::command]
fn fps_history(app: S) -> Value {
    Value::Array(store::fps_runs(&app.db))
}

#[tauri::command]
fn fps_clear(app: S) -> Value {
    store::clear_fps_runs(&app.db);
    Value::Array(Vec::new())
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
                if store::add_game(&a.db, &text, &name, None) {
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
        let added = found.iter().filter(|g| store::add_game(&a.db, &g.path, &g.name, g.launch.as_deref())).count();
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

/// Quick start: "extreme" mode and everything for this game, then the game opens.
/// 1. Every Windows optimization not applied yet (the Extreme profile), after one native
///    confirmation that lists them; each one stays restorable from Restore.
/// 2. This game's own optimizations (GPU, fullscreen optimizations, priority, DSCP 46).
/// 3. Game Boost on with every option, so it takes over the moment the game appears.
/// 4. Standby memory purged, then the game starts through its launcher as the signed-in user.
#[tauri::command]
async fn quick_play(app: S<'_>, path: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let game = store::games(&a.db).into_iter().find(|g| g.path == path).ok_or("unknown-game")?;
        let english = a.english();
        let pending: Vec<(String, String)> = a.engine.status()["tweaks"]
            .as_array()
            .map(|rows| {
                rows.iter()
                    .filter(|r| r["state"] == "off")
                    .map(|r| (r["id"].as_str().unwrap_or("").to_string(), r[if english { "en" } else { "es" }][0].as_str().unwrap_or("").to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let mut report = json!({ "applied": [], "failed": [], "reboot": "none" });
        if !pending.is_empty() {
            let names: Vec<String> = pending.iter().map(|(_, n)| format!("• {n}")).collect();
            if !a.confirm(
                &format!("Inicio rápido activa el modo extremo antes de abrir {}. Se aplicarán estas optimizaciones (todas se pueden deshacer desde Restaurar):\n\n{}\n\nDespués: optimización del juego, Game Boost con todo activado y RAM liberada.", game.name, names.join("\n")),
                &format!("Quick start turns on extreme mode before opening {}. These optimizations will be applied (each can be undone from Restore):\n\n{}\n\nThen: the game's own optimizations, Game Boost with everything on and RAM freed.", game.name, names.join("\n")),
            ) {
                return Ok(Value::Bool(false));
            }
            if a.prefs()["restorePoint"] == true {
                restore_point();
            }
            let ids: Vec<String> = pending.into_iter().map(|(id, _)| id).collect();
            report = a.engine.apply(&ids);
        }
        let id = format!("game:{}", game.path);
        if !a.engine.is_applied(&id) {
            let _ = a.engine.apply_custom(&id, &catalog::game_ops(&game.path), "none");
        }
        // preferences_view carries "startup" (read from the scheduled task, never stored), which validation needs.
        let mut p = a.preferences_view();
        for key in ["boost", "boostPriority", "boostBackground", "boostTimer", "boostStandby", "boostPlan", "boostServices"] {
            p[key] = json!(true);
        }
        p["boostTimerMs"] = json!(5000);
        store::save_preferences(&a.db, &p)?;
        a.boost.stop();
        a.sync_boost();
        native::purge_standby();
        let launched = match games::launch_command(&game.path, game.launch.as_deref()) {
            Some((target, None)) => native::open_as_user(&target),
            Some((client, Some(args))) => native::open_with(&client, &args),
            None => false,
        };
        if launched && a.prefs()["autoDetect"] != true {
            store::record_play(&a.db, &game.path);
        }
        let mut view = a.games_view();
        view["launched"] = json!(launched);
        view["report"] = report;
        view["prefs"] = a.preferences_view();
        Ok(view)
    })
    .await
}

#[tauri::command]
fn crosshair_config(app: S) -> Value {
    crosshair::config(&app.prefs())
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

/// Automatic updates: checks a minute after start and every 6 hours. A checked installer is
/// installed when the window is closed to the tray and no game is running; otherwise the page
/// shows it and it goes in at the next exit.
fn update_loop(a: App) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(60));
        let mut last_check: Option<std::time::Instant> = None;
        loop {
            if a.prefs()["autoUpdate"] == true {
                let due = last_check.is_none_or(|t| t.elapsed() >= Duration::from_secs(6 * 3600));
                if due && a.update.lock().unwrap().is_none() {
                    last_check = Some(std::time::Instant::now());
                    if let Ok((version, path)) = updates::download(env!("CARGO_PKG_VERSION")) {
                        a.notify(&format!("Bear Performance {version} listo para instalar."), &format!("Bear Performance {version} is ready to install."));
                        *a.update.lock().unwrap() = Some((version, path));
                    }
                }
                let hidden = a.handle.get_webview_window("main").is_none_or(|w| !w.is_visible().unwrap_or(false));
                let playing = a.boost.view()["session"].is_object();
                if hidden && !playing && a.update.lock().unwrap().is_some() {
                    a.install_pending();
                }
            }
            std::thread::sleep(Duration::from_secs(600));
        }
    });
}

/// Every 5 s: notices the games you open (see spot.rs), adds new ones to the list so Game Boost
/// and quick start cover them, and counts plays for the "most played" order.
fn spot_loop(a: App) {
    std::thread::spawn(move || {
        let mut spotter = spot::Spotter::default();
        loop {
            std::thread::sleep(Duration::from_secs(5));
            if a.prefs()["autoDetect"] != true || !a.admin || fps::start().is_err() {
                continue;
            }
            let listed: Vec<String> = store::games(&a.db).into_iter().map(|g| g.path).collect();
            match spotter.look(&listed) {
                Some(spot::Spot::New { path, name }) => {
                    if store::add_game(&a.db, &path, &name, None) {
                        store::record_play(&a.db, &path);
                        a.restart_boost();
                        a.notify(&format!("Juego detectado: {name}. Añadido a Juegos con Game Boost."), &format!("Game spotted: {name}. Added to Games with Game Boost."));
                    }
                }
                Some(spot::Spot::Played { path }) => store::record_play(&a.db, &path),
                None => {}
            }
        }
    });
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
            // Mica backdrop behind the translucent page (Windows 11; older Windows stays opaque).
            let effects = handle.get_webview_window("main").is_some_and(|w| {
                w.set_effects(tauri::window::EffectsBuilder::new().effect(tauri::window::Effect::Mica).build()).is_ok()
            });
            let state = App {
                cleaner: Arc::new(Cleaner::new(db.clone())),
                db,
                engine,
                boost,
                admin: native::is_admin(),
                startup: Arc::new(AtomicBool::new(false)),
                handle: handle.clone(),
                update: Arc::new(Mutex::new(None)),
                updating: Arc::new(AtomicBool::new(false)),
                effects: Arc::new(AtomicBool::new(effects && native::windows_build() >= 22000)),
            };
            let prefs = state.prefs();
            build_tray(&handle, &prefs)?;
            app.manage(state.clone());
            background_start(state.clone());
            spot_loop(state.clone());
            crosshair::sync(&handle, &prefs);
            if !cfg!(debug_assertions) {
                update_loop(state);
            }
            if !(hidden && prefs["tray"] == true) {
                show_main(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // With the tray on, closing keeps Bear Performance running for Game Boost and automatic tasks.
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle().state::<App>();
                if window.label() != "main" {
                    api.prevent_close();
                } else if app.prefs()["tray"] == true {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    // The crosshair overlay is a window too: closing the main one ends the app.
                    window.app_handle().exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            preferences, save_preferences, snapshot, hardware, processes, drivers, device_issues, export_report,
            tweaks, apply_tweaks, restore_tweak, restore_all, clean_scan, clean, startup_list, startup_toggle,
            gateway, dns_benchmark, dns_apply, memory, purge_standby, games_list, add_game, detect_games,
            optimize_game, optimize_all_games, quick_play, crosshair_config, restore_game, remove_game, check_update, install_update,
            update_status, open_link, fps_live, fps_measure, fps_compare, fps_history, fps_clear
        ])
        .build(tauri::generate_context!())
        .expect("Bear Performance failed to start")
        .run(|handle, event| {
            if let RunEvent::Exit = event {
                if let Some(app) = handle.try_state::<App>() {
                    app.boost.stop();
                    fps::stop();
                    // A downloaded update goes in when the user quits.
                    if app.prefs()["autoUpdate"] == true && !app.updating.load(Ordering::SeqCst) {
                        if let Some((_, path)) = app.update.lock().unwrap().clone() {
                            let _ = updates::apply(&path);
                        }
                    }
                }
            }
        });
}

//! Bear Performance — Windows optimization for gaming.
//! by Bear Client · developed by Saayk · MIT License · github.com/Saayk/bear-performance
//!
//! Tauri app shell: commands the UI calls, native confirmations, tray, start with Windows,
//! automatic updates and background tasks.

mod advisor;
mod bios;
mod boost;
mod bottleneck;
mod catalog;
mod cleaner;
mod codes;
mod commands;
mod community;
mod cpu;
mod crosshair;
mod debloat;
mod engine;
mod explain;
mod fixes;
mod fps;
mod galactic;
mod gameconfig;
mod games;
mod gpu;
mod monitor;
mod native;
mod network;
mod nvidia;
mod profiles;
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

    /// Per-game registry changes for this PC's settings (QoS marks are opt-in).
    fn game_ops(&self, path: &str) -> Vec<Value> {
        catalog::game_ops(path, self.prefs()["gameDscp"] == true)
    }

    /// Nothing that changes Windows runs without administrator rights: half of it would fail silently.
    fn need_admin(&self) -> Res<()> {
        if self.admin || cfg!(debug_assertions) {
            Ok(())
        } else {
            Err("admin-required".into())
        }
    }

    /// Undoes every saved change, the graphics card included.
    fn undo_everything(&self) -> Value {
        gpu::factory(&self.engine);
        let report = self.engine.restore_all();
        if report["failed"].as_array().is_some_and(|f| f.is_empty()) {
            commands::forget_marks(&self.engine);
        }
        report
    }

    /// Is the user playing (with or without Game Boost)?
    fn playing(&self) -> bool {
        self.boost.view()["session"].is_object() || native::fullscreen_app_in_front()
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
            standby: p["boostStandby"] == true,
            plan: p["boostPlan"] != false && !catalog::needs_balanced_plan(&monitor::cpu_model().unwrap_or_default()),
            timer_res: p["boostTimerMs"].as_u64().unwrap_or(5000) as u32,
            free_mb: p["boostFreeMb"].as_u64().unwrap_or(1024),
            services: p["boostServices"] != false,
            close: p["boostClose"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect(),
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
        // Development builds run without it so the pages can be worked on.
        p["adminRequired"] = json!(!cfg!(debug_assertions));
        p["startup"] = json!(self.startup.load(Ordering::SeqCst));
        p["effects"] = json!(self.effects.load(Ordering::SeqCst));
        p
    }

    /// Starts the silent installer helper and closes the app (once).
    fn install_pending(&self, relaunch: bool) -> bool {
        let Some((version, path)) = self.update.lock().unwrap().clone() else { return false };
        if self.updating.swap(true, Ordering::SeqCst) {
            return true;
        }
        if updates::apply(&path, &version, relaunch).is_err() {
            self.updating.store(false, Ordering::SeqCst);
            return false;
        }
        quit(&self.handle);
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
        fix_task();
    } else {
        sys::exec(&schtasks(), &["/Delete", "/TN", TASK, "/F"], Duration::from_secs(15));
    }
    Ok(())
}

/// Windows' defaults for a new task do not start it on battery, end it when the charger is unplugged and
/// kill it after three days: the app "closed by itself" on laptops.
fn fix_task() {
    let script = format!("Set-ScheduledTask -TaskName {} -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)) | Out-Null; ConvertTo-Json $true", sys::quote(TASK));
    let _ = sys::ps(&script, 30);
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
        let tuned = ["boostPriority", "boostBackground", "boostTimer", "boostStandby", "boostPlan", "boostServices", "boostTimerMs", "boostFreeMb", "boostClose"].iter().any(|k| before[*k] != after[*k]);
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
        a.need_admin()?;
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
        Ok(a.undo_everything())
    })
    .await
}

/// Undoes what older versions applied and this one no longer recommends. Games are set up again with the
/// current, harmless settings.
#[tauri::command]
async fn fix_old_changes(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let ids = a.engine.to_review();
        if !a.confirm(
            "Se devolverán a su valor anterior los ajustes de versiones antiguas que pueden empeorar tu internet, tus FPS o tu seguridad. Lo demás se queda como está.",
            "Settings from older versions that can worsen your internet, FPS or security will go back to their previous values. Everything else stays.",
        ) {
            return Ok(Value::Bool(false));
        }
        let mut failed = Vec::new();
        for id in &ids {
            if let Err(error) = a.engine.restore(id) {
                failed.push(json!({ "id": id, "error": error }));
            } else if let Some(path) = id.strip_prefix("game:") {
                let _ = a.engine.apply_custom(id, &a.game_ops(path), "none");
            }
        }
        if failed.is_empty() {
            a.engine.remember("reviewed", Some("1"));
        }
        Ok(json!({ "restored": ids.len() - failed.len(), "failed": failed }))
    })
    .await
}

/// "Keep them": the user chose those settings on purpose.
#[tauri::command]
fn keep_old_changes(app: S) {
    app.engine.remember("reviewed", Some("1"));
}

/// Puts every network setting back as it was before Bear Performance (optimizations, DNS and per-game
/// priority marks) and clears the DNS cache.
#[tauri::command]
async fn repair_network(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        if !a.confirm(
            "Se desharán todos los cambios de red de Bear Performance (ajustes, DNS y prioridad por juego) y se vaciará la caché de DNS.",
            "Every network change Bear Performance made (settings, DNS and per-game priority) will be undone and the DNS cache cleared.",
        ) {
            return Ok(Value::Bool(false));
        }
        let network: Vec<&str> = catalog::tweaks().iter().filter(|t| t.group == "network").map(|t| t.id).collect();
        let mut p = a.preferences_view();
        if p["gameDscp"] == true {
            p["gameDscp"] = json!(false);
            store::save_preferences(&a.db, &p)?;
        }
        let (mut restored, mut failed) = (0, Vec::new());
        for change in a.engine.changes() {
            let marked = change.id.starts_with("game:") && change.ops.iter().any(|o| o["op"]["key"].as_str().unwrap_or("").contains("\\QoS\\"));
            if !(marked || change.id == "dns" || network.contains(&change.id.as_str())) {
                continue;
            }
            match a.engine.restore(&change.id) {
                Ok(_) => {
                    restored += 1;
                    if let Some(path) = change.id.strip_prefix("game:") {
                        let _ = a.engine.apply_custom(&change.id, &a.game_ops(path), "none");
                    }
                }
                Err(error) => failed.push(json!({ "id": change.id, "error": error })),
            }
        }
        sys::exec(&sys::system32().join("ipconfig.exe"), &["/flushdns"], Duration::from_secs(15));
        Ok(json!({ "restored": restored, "failed": failed, "prefs": a.preferences_view() }))
    })
    .await
}

/// Analyzes this PC, saves the result as the app's memory of it and says whether the hardware
/// changed since the last analysis.
#[tauri::command]
async fn analyze_pc(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let specs = advisor::gather();
        let analysis = advisor::advise(&specs);
        let mut out = advisor::analysis_json(&specs, &analysis);
        let previous: Option<Value> = a.engine.recall("pc_profile").and_then(|t| serde_json::from_str(&t).ok());
        out["changed"] = json!(previous.as_ref().is_some_and(|p| p["fingerprint"] != out["fingerprint"]));
        out["first"] = json!(previous.is_none());
        out["analyzedAt"] = json!(store::now_iso());
        a.engine.remember("pc_profile", Some(&out.to_string()));
        Ok(out)
    })
    .await
}

/// The saved analysis of this PC, or null when it was never analyzed.
#[tauri::command]
async fn pc_profile(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || Ok(a.engine.recall("pc_profile").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null))).await
}

fn profile_row(a: &App, p: &profiles::Profile, suggested: &str) -> Value {
    let games: Vec<Value> = store::games(&a.db).into_iter().filter(|g| profiles::matches_game(p, &g.path)).map(|g| json!({ "path": g.path, "name": g.name })).collect();
    let applied: Option<Value> = a.engine.recall(&format!("profile:{}", p.id)).and_then(|t| serde_json::from_str(&t).ok());
    let all: Vec<&str> = p.tweaks.to_vec();
    json!({
        "id": p.id, "kind": p.kind, "name": p.name, "es": p.es, "en": p.en,
        "tweaks": p.tweaks, "optional": p.optional, "effects": profiles::effects_of(&all),
        "advice": p.advice.iter().map(|x| json!({ "es": x.es, "en": x.en, "source": x.source })).collect::<Vec<_>>(),
        "games": games, "antiCheat": p.exes.iter().any(|e| catalog::anti_cheat(e)),
        "applied": applied.is_some(), "appliedIds": applied.map(|v| v["tweaks"].clone()).unwrap_or(Value::Null),
        "suggested": p.id == suggested,
    })
}

#[tauri::command]
async fn profiles_list(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let suggested = a.engine.recall("pc_profile").and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["profile"].as_str().map(str::to_string)).unwrap_or_default();
        Ok(Value::Array(profiles::PROFILES.iter().map(|p| profile_row(&a, p, &suggested)).collect()))
    })
    .await
}

/// Applies a profile: its optimizations (plus the optional ones the user ticked) and, for a game
/// profile, the per-game settings of the library games that match. Everything is saved to be undone.
#[tauri::command]
async fn apply_profile(app: S<'_>, id: String, extra: Vec<String>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        a.need_admin()?;
        let profile = profiles::find(&id).ok_or("unknown-profile")?;
        if extra.iter().any(|e| !profile.optional.contains(&e.as_str())) {
            return Err("invalid-selection".into());
        }
        let english = a.english();
        let mut ids: Vec<String> = profile.tweaks.iter().map(|t| t.to_string()).collect();
        ids.extend(extra);
        let names: Vec<String> = catalog::tweaks().iter().filter(|t| ids.iter().any(|i| i == t.id)).map(|t| format!("• {}", if english { t.en[0] } else { t.es[0] })).collect();
        let games: Vec<store::Game> = store::games(&a.db).into_iter().filter(|g| profiles::matches_game(profile, &g.path)).collect();
        let game_note_es = if games.is_empty() { String::new() } else { format!("\n\nTambién se ajustarán estos juegos de tu biblioteca: {}.", games.iter().map(|g| g.name.clone()).collect::<Vec<_>>().join(", ")) };
        let game_note_en = if games.is_empty() { String::new() } else { format!("\n\nThese games in your library will also be tuned: {}.", games.iter().map(|g| g.name.clone()).collect::<Vec<_>>().join(", ")) };
        if !a.confirm(
            &format!("Perfil «{}»: se aplicarán estas optimizaciones (todas se pueden restaurar):\n\n{}{game_note_es}", profile.name, names.join("\n")),
            &format!("Profile \"{}\": these optimizations will be applied (all can be restored):\n\n{}{game_note_en}", profile.name, names.join("\n")),
        ) {
            return Ok(Value::Bool(false));
        }
        let restore = if a.prefs()["restorePoint"] == true { restore_point() } else { "skipped" };
        let before: Vec<String> = a.engine.changes().into_iter().map(|c| c.id).collect();
        let mut report = a.engine.apply(&ids);
        // Only what this profile newly applied is undone with it; earlier choices stay.
        let mine: Vec<&str> = ids.iter().map(String::as_str).filter(|i| !before.iter().any(|b| b == i) && a.engine.is_applied(i)).collect();
        let mut game_ids = Vec::new();
        for game in &games {
            let game_id = format!("game:{}", game.path);
            if a.engine.apply_custom(&game_id, &a.game_ops(&game.path), "none").unwrap_or(false) {
                game_ids.push(game_id);
            }
        }
        a.engine.remember(&format!("profile:{id}"), Some(&json!({ "tweaks": mine, "games": game_ids, "at": store::now_iso() }).to_string()));
        report["restorePoint"] = json!(restore);
        Ok(report)
    })
    .await
}

/// Undoes what a profile applied.
#[tauri::command]
async fn restore_profile(app: S<'_>, id: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let saved: Value = a.engine.recall(&format!("profile:{id}")).and_then(|t| serde_json::from_str(&t).ok()).ok_or("profile-not-applied")?;
        if !a.confirm("¿Deshacer lo que aplicó este perfil?", "Undo what this profile applied?") {
            return Ok(Value::Bool(false));
        }
        let mut failed = Vec::new();
        for key in ["tweaks", "games"] {
            for item in saved[key].as_array().cloned().unwrap_or_default() {
                let Some(name) = item.as_str() else { continue };
                if let Err(error) = a.engine.restore(name) {
                    failed.push(json!({ "id": name, "error": error }));
                }
            }
        }
        if failed.is_empty() {
            a.engine.remember(&format!("profile:{id}"), None);
        }
        Ok(json!({ "failed": failed }))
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
        if !network::answers(resolver.servers[0]) {
            return Err("dns-unreachable".into());
        }
        a.engine.restore("dns")?;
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
        if a.install_pending(true) {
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

/// Opens the guide a profile's advice comes from. Only the addresses listed in the profiles open.
#[tauri::command]
fn open_source(url: String) -> Res<()> {
    if !profiles::PROFILES.iter().any(|p| p.advice.iter().any(|a| a.source == url)) {
        return Err("invalid-link".into());
    }
    if native::open_url(&url) {
        Ok(())
    } else {
        Err("open-failed".into())
    }
}

/// Starts again with administrator rights (the banner button) and closes this copy.
#[tauri::command]
fn relaunch_admin(app: S) -> Res<()> {
    if app.admin {
        return Err("already-admin".into());
    }
    if native::relaunch_elevated(std::process::id()) {
        quit(&app.handle);
        Ok(())
    } else {
        Err("elevation-declined".into())
    }
}

/// Exits completely (Game Boost, the crosshair and the FPS session end with it).
#[tauri::command]
fn quit_app(app: S) {
    quit(&app.handle);
}

/// "Turn off and exit": Game Boost, the crosshair, the FPS session and start-with-Windows go off and
/// the app closes. With `restore`, every saved optimization is undone as well.
#[tauri::command]
async fn shutdown_app(app: S<'_>, restore: bool) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let (es, en) = if restore {
            ("Se apagará todo (Game Boost, mira, medidor y inicio con Windows), se deshará cada optimización guardada y Bear Performance se cerrará.", "Everything will be turned off (Game Boost, crosshair, FPS meter and start with Windows), every saved optimization will be undone and Bear Performance will close.")
        } else {
            ("Se apagará todo (Game Boost, mira, medidor y inicio con Windows) y Bear Performance se cerrará. Tus optimizaciones de Windows se quedan; puedes deshacerlas desde Restauración cuando quieras.", "Everything will be turned off (Game Boost, crosshair, FPS meter and start with Windows) and Bear Performance will close. Your Windows optimizations stay; undo them from Restore any time.")
        };
        if !a.confirm(es, en) {
            return Ok(Value::Bool(false));
        }
        let mut p = a.preferences_view();
        for key in ["boost", "crosshair", "startup"] {
            p[key] = json!(false);
        }
        let _ = store::save_preferences(&a.db, &p);
        a.boost.stop();
        if !cfg!(debug_assertions) {
            let _ = set_task(false);
        }
        if restore {
            let failed = a.undo_everything()["failed"].as_array().map_or(0, Vec::len);
            if failed > 0 {
                // Never close pretending everything went back.
                return Ok(json!({ "failed": failed }));
            }
        }
        quit(&a.handle);
        Ok(Value::Bool(true))
    })
    .await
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
        let watch = bottleneck::Watch::start();
        let mut stats = fps::record(pid, seconds.clamp(10, 120))?;
        stats["limits"] = watch.finish();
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

/// Adds one game by path: an .exe, a shortcut (.lnk) to one, or a game folder (its main program).
/// Returns a status the page turns into a message: added, duplicate, not-exe or missing.
fn add_path(a: &App, raw: &str) -> Value {
    let mut path = raw.trim().trim_matches('"').replace('/', "\\");
    if path.to_lowercase().ends_with(".lnk") {
        match games::resolve_lnk(&path) {
            Some(target) => path = target,
            None => return json!({ "status": "missing", "path": raw }),
        }
    }
    let as_path = std::path::Path::new(&path);
    if as_path.is_dir() {
        match games::main_exe(as_path) {
            Some(exe) => path = exe.to_string_lossy().into_owned(),
            None => return json!({ "status": "no-exe-in-folder", "path": path }),
        }
    }
    if !path.to_lowercase().ends_with(".exe") {
        return json!({ "status": "not-exe", "path": path });
    }
    let file = std::path::Path::new(&path);
    if !file.is_file() {
        return json!({ "status": "missing", "path": path });
    }
    let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let launch = games::infer_launch(&path);
    if store::add_game(&a.db, &path, &name, launch.as_deref()) {
        a.restart_boost();
        json!({ "status": "added", "path": path, "name": name })
    } else {
        json!({ "status": "duplicate", "path": path, "name": name })
    }
}

fn add_report(a: &App, result: Value) -> Value {
    let mut view = a.games_view();
    view["result"] = result;
    view
}

fn pick_parent(a: &App, dialog: tauri_plugin_dialog::FileDialogBuilder<tauri::Wry>) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    // Without a parent the dialog could open behind the app window (elevated apps especially) and
    // look like the button did nothing.
    match a.handle.get_webview_window("main") {
        Some(window) => dialog.set_parent(&window),
        None => dialog,
    }
}

#[tauri::command]
async fn add_game(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let dialog = pick_parent(&a, a.handle.dialog().file().set_title(a.t("Elige el juego (.exe o acceso directo)", "Choose the game (.exe or shortcut)")).add_filter(a.t("Juegos y accesos directos", "Games and shortcuts"), &["exe", "lnk"]));
        let result = match dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) {
            Some(path) => add_path(&a, &path.to_string_lossy()),
            None => json!({ "status": "cancelled" }),
        };
        Ok(add_report(&a, result))
    })
    .await
}

#[tauri::command]
async fn add_game_folder(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let dialog = pick_parent(&a, a.handle.dialog().file().set_title(a.t("Elige la carpeta del juego", "Choose the game folder")));
        let result = match dialog.blocking_pick_folder().and_then(|p| p.into_path().ok()) {
            Some(path) => add_path(&a, &path.to_string_lossy()),
            None => json!({ "status": "cancelled" }),
        };
        Ok(add_report(&a, result))
    })
    .await
}

/// Files dropped on the Games page.
#[tauri::command]
async fn add_game_paths(app: S<'_>, paths: Vec<String>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let results: Vec<Value> = paths.iter().take(20).map(|p| add_path(&a, p)).collect();
        let added = results.iter().filter(|r| r["status"] == "added").count();
        let mut view = a.games_view();
        view["result"] = results.into_iter().next().unwrap_or(json!({ "status": "cancelled" }));
        view["addedCount"] = json!(added);
        Ok(view)
    })
    .await
}

/// Programs open right now that could be games (the "pick an open app" list).
#[tauri::command]
async fn running_apps(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let listed: Vec<String> = store::games(&a.db).into_iter().map(|g| g.path.to_lowercase()).collect();
        let own = std::process::id();
        let mut seen = std::collections::HashSet::new();
        let rows: Vec<Value> = native::app_windows()
            .into_iter()
            .filter(|(pid, _)| *pid != own)
            .filter_map(|(pid, title)| {
                let path = native::process_path(pid)?;
                if spot::never_a_game(&path) || !seen.insert(path.to_lowercase()) {
                    return None;
                }
                let name = path.rsplit('\\').next().unwrap_or(&path).trim_end_matches(".exe").trim_end_matches(".EXE").to_string();
                Some(json!({ "pid": pid, "name": name, "title": title.chars().take(60).collect::<String>(), "path": path, "listed": listed.contains(&path.to_lowercase()) }))
            })
            .collect();
        Ok(Value::Array(rows))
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

/// Quick start: this game's own settings (dedicated GPU), Game Boost on, and the game opens through its
/// launcher as the signed-in user. Windows' own settings are only changed from the main button: up to
/// 0.5.3 this applied the whole catalog, risky settings included, to everybody.
#[tauri::command]
async fn quick_play(app: S<'_>, path: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let game = store::games(&a.db).into_iter().find(|g| g.path == path).ok_or("unknown-game")?;
        let id = format!("game:{}", game.path);
        if !a.engine.is_applied(&id) {
            let _ = a.engine.apply_custom(&id, &a.game_ops(&game.path), "none");
        }
        // preferences_view carries "startup" (read from the scheduled task, never stored), which validation needs.
        let mut p = a.preferences_view();
        if p["boost"] != true {
            p["boost"] = json!(true);
            store::save_preferences(&a.db, &p)?;
        }
        a.sync_boost();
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
        a.engine.apply_custom(&format!("game:{path}"), &a.game_ops(&path), "none")?;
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
            .filter(|g| a.engine.apply_custom(&format!("game:{}", g.path), &a.game_ops(&g.path), "none").is_err())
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

/// Set once the app is closing; a copy opened meanwhile asks for REOPEN instead of getting nothing.
static CLOSING: AtomicBool = AtomicBool::new(false);
static REOPEN: AtomicBool = AtomicBool::new(false);

/// The only way out: the windows go at once and the process always ends. Putting Game Boost back takes a
/// moment; if Windows does not answer (a stuck service, a dialog), the process ends anyway after 8 s and
/// `Boost::recover` finishes the job at the next start.
fn quit(handle: &AppHandle) {
    if CLOSING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(8));
        end_process();
    });
    for (_, window) in handle.webview_windows() {
        let _ = window.hide();
    }
    handle.exit(0);
}

fn end_process() -> ! {
    if REOPEN.swap(false, Ordering::SeqCst) {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).args(["--wait-pid", &std::process::id().to_string()]).spawn();
        }
    }
    std::process::exit(0)
}

/// The app was opened while a copy is already running.
fn opened_again(handle: &AppHandle) {
    if CLOSING.load(Ordering::SeqCst) {
        REOPEN.store(true, Ordering::SeqCst);
    } else {
        show_main(handle);
    }
}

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
    let builder = TrayIconBuilder::with_id("main")
        .tooltip("Bear Performance")
        // Drawn for small sizes: the window icon (256px) turns to mush when Windows shrinks it to 16px.
        .icon(tauri::include_image!("icons/32x32.png"))
        .menu(&tray_menu(handle, prefs["language"] == "en")?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main(tray.app_handle());
            }
        });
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
                let playing = a.playing();
                // Never download while playing: it takes the bandwidth away from the game.
                if due && !playing && a.update.lock().unwrap().is_none() {
                    last_check = Some(std::time::Instant::now());
                    if let Ok((version, path)) = updates::download(env!("CARGO_PKG_VERSION")) {
                        a.notify(&format!("Bear Performance {version} listo para instalar."), &format!("Bear Performance {version} is ready to install."));
                        *a.update.lock().unwrap() = Some((version, path));
                    }
                }
                let hidden = a.handle.get_webview_window("main").is_none_or(|w| !w.is_visible().unwrap_or(false));
                if hidden && !playing && a.update.lock().unwrap().is_some() {
                    a.install_pending(true);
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
            // The FPS session (a stream of DirectX events) only runs while something needs it, and
            // closes a minute after the last use.
            fps::stop_if_idle(60);
            if a.prefs()["autoDetect"] != true || !a.admin {
                continue;
            }
            let listed: Vec<String> = store::games(&a.db).into_iter().map(|g| g.path).collect();
            match spotter.look(&listed, || fps::start().is_ok()) {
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
            if exists && a.admin && a.engine.recall("task-fixed").is_none() {
                fix_task();
                a.engine.remember("task-fixed", Some("1"));
            }
        }
        a.boost.recover();
        a.sync_boost();
        if gpu::at_start(&a.engine) {
            a.notify("Tu gráfica volvió a la velocidad de fábrica: Windows se cerró mal con el ajuste anterior.", "Your graphics card is back to factory speed: Windows crashed with the previous setting.");
        }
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

/// Headless clean-up used by the uninstaller: puts a crashed Game Boost session back, removes the
/// start-with-Windows task and, when asked, undoes every saved optimization.
fn cleanup(restore: bool) {
    let dir = std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("com.bearclient.performance");
    let engine = Engine::new(store::open(&dir));
    Boost::new(engine.clone(), Arc::new(|_| {})).recover();
    if restore {
        gpu::factory(&engine);
        let _ = engine.restore_all();
    }
    let _ = set_task(false);
    for old in OLD_TASKS {
        sys::exec(&schtasks(), &["/Delete", "/TN", old, "/F"], Duration::from_secs(15));
    }
}

static TRAY_HINT: AtomicBool = AtomicBool::new(false);

static STARTED: AtomicBool = AtomicBool::new(false);

/// Writes every crash to a file and, when the app dies before its window exists, says so: without this it
/// just did not open and nobody could tell why.
fn report_crashes() {
    std::panic::set_hook(Box::new(|info| {
        let dir = std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("com.bearclient.performance");
        let file = dir.join("crash.log");
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(&file) {
            use std::io::Write;
            let _ = writeln!(log, "{} v{} {info}", store::now_iso(), env!("CARGO_PKG_VERSION"));
        }
        if !STARTED.swap(true, Ordering::SeqCst) {
            native::message_box(&format!("Bear Performance no pudo abrirse. Suele arreglarse instalando «Microsoft Edge WebView2 Runtime» desde la web de Microsoft.\nBear Performance could not start. Installing \"Microsoft Edge WebView2 Runtime\" from Microsoft usually fixes it.\n\nDetalles / Details: {}", file.display()));
        }
    }));
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--cleanup") {
        cleanup(has("--restore"));
        return;
    }
    // Always opens as the normal user; administrator rights are requested once, right here. An
    // elevated copy (--wait-pid) first waits for the old one to leave. If the request is declined or
    // impossible (standard account, UAC off) the app goes on in limited mode with a button to retry.
    let waiting = args.iter().position(|a| a == "--wait-pid").and_then(|i| args.get(i + 1)).and_then(|p| p.parse::<u32>().ok());
    if let Some(pid) = waiting {
        native::wait_for_exit(pid, 10_000);
    } else if !cfg!(debug_assertions) && !native::is_admin() && !has("--no-elevate") && native::relaunch_elevated(std::process::id()) {
        return;
    }
    let hidden = has("--hidden");
    report_crashes();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| opened_again(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| {
            let handle = app.handle().clone();
            let dir = handle.path().app_data_dir()?;
            gameconfig::set_backup_dir(dir.join("backups"));
            let db = store::open(&dir);
            let engine = Engine::new(db.clone());
            if engine.recall("standby-retired").is_none() {
                store::retire_standby_purge(&db);
                engine.remember("standby-retired", Some("1"));
            }
            if engine.changes().is_empty() {
                // Nothing from older versions: whatever is applied from now on is the user's own choice.
                engine.remember("reviewed", Some("1"));
            }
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
            // No tray icon (Explorer restarting, for one) is no reason not to open.
            let tray = build_tray(&handle, &prefs).is_ok();
            app.manage(state.clone());
            background_start(state.clone());
            spot_loop(state.clone());
            crosshair::sync(&handle, &prefs);
            if !cfg!(debug_assertions) {
                update_loop(state);
            }
            if !hidden {
                show_main(&handle);
            } else if !(tray && prefs["tray"] == true) {
                // Started with Windows and no tray to live in: minimized on the taskbar, not in your face.
                if let Some(w) = handle.get_webview_window("main") {
                    // Minimizing alone leaves a hidden window hidden: no taskbar button and no way to close it.
                    let _ = w.minimize();
                    let _ = w.show();
                }
            }
            STARTED.store(true, Ordering::SeqCst);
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
                    if !TRAY_HINT.swap(true, Ordering::SeqCst) {
                        app.notify("Bear Performance sigue abierto en la bandeja (junto al reloj). Ábrelo desde allí o ciérralo con «Salir».", "Bear Performance is still running in the tray (next to the clock). Open it from there or close it with \"Exit\".");
                    }
                } else {
                    // The crosshair overlay is a window too: closing the main one ends the app.
                    quit(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            preferences, save_preferences, snapshot, hardware, processes, drivers, device_issues, export_report,
            tweaks, apply_tweaks, restore_tweak, restore_all, clean_scan, clean, startup_list, startup_toggle,
            gateway, dns_benchmark, dns_apply, memory, purge_standby, games_list, add_game, detect_games,
            optimize_game, optimize_all_games, quick_play, crosshair_config, restore_game, remove_game, check_update, install_update,
            update_status, open_link, fps_live, fps_measure, fps_compare, fps_history, fps_clear, relaunch_admin, quit_app, shutdown_app, add_game_folder, add_game_paths, running_apps, analyze_pc, pc_profile, profiles_list, apply_profile, restore_profile, open_source,
            fix_old_changes, keep_old_changes, repair_network,
            commands::game_settings, commands::game_plan, commands::apply_game_settings, commands::restore_game_settings,
            commands::gpu_status, commands::gpu_try, commands::gpu_keep, commands::gpu_cancel, commands::gpu_factory,
            commands::cpu_status, commands::cpu_apply, commands::cpu_restore, commands::bios_status, commands::bios_restart,
            commands::galactic_status, commands::galactic_plan, commands::galactic_apply, commands::galactic_undo,
            commands::code_export, commands::code_read, commands::code_apply, commands::code_active, commands::code_undo,
            commands::community, commands::community_publish, commands::community_open,
            commands::builtin_apps, commands::remove_apps, commands::bring_back_app, commands::fixes_list, commands::run_fix, commands::closable_apps
        ])
        .build(tauri::generate_context!())
        .expect("Bear Performance failed to start")
        .run(|handle, event| {
            if let RunEvent::Exit = event {
                if let Some(app) = handle.try_state::<App>() {
                    fps::stop();
                    app.boost.stop();
                    // A downloaded update goes in when the user quits.
                    if app.prefs()["autoUpdate"] == true && !app.updating.load(Ordering::SeqCst) {
                        if let Some((version, path)) = app.update.lock().unwrap().clone() {
                            let _ = updates::apply(&path, &version, false);
                        }
                    }
                }
                end_process();
            }
        });
}

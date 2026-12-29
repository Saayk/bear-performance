//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Commands behind the 2.0 pages: game settings, graphics card, processor, BIOS, Galactic Mode,
//! configuration codes, community, built-in apps and repairs. Everything that changes the PC asks
//! first with a native dialog and goes through the engine, so it can be undone.

use super::*;
use crate::gameconfig::{level_index, LEVELS};

/// "• a\n• b", with the rest counted when the list is long.
fn bullets(names: &[String], english: bool) -> String {
    let mut out: Vec<String> = names.iter().take(14).map(|n| format!("• {n}")).collect();
    if names.len() > 14 {
        out.push(if english { format!("…and {} more", names.len() - 14) } else { format!("…y {} más", names.len() - 14) });
    }
    out.join("\n")
}

// --- games' own settings ----------------------------------------------------------------------------

fn cfg(id: &str) -> String {
    format!("cfg:{id}")
}

/// Values the game had before we touched its file (null when we have not).
fn originals(engine: &Engine, id: &str) -> Value {
    engine.changes().into_iter().find(|c| c.id == cfg(id)).and_then(|c| c.ops.first().map(|o| o["prior"].clone())).unwrap_or(Value::Null)
}

fn applied_level(engine: &Engine, id: &str) -> Option<String> {
    engine.is_applied(&cfg(id)).then(|| engine.recall(&format!("cfg-level:{id}")).unwrap_or_default())
}

#[tauri::command]
pub async fn game_settings(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        Ok(Value::Array(
            gameconfig::games()
                .into_iter()
                .map(|g| json!({ "id": g.id, "name": g.name, "path": g.path.to_string_lossy(), "exes": g.exes, "level": applied_level(&a.engine, &g.id) }))
                .collect(),
        ))
    })
    .await
}

#[tauri::command]
pub async fn game_plan(app: S<'_>, id: String, level: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let game = gameconfig::find(&id).ok_or("config-missing")?;
        gameconfig::plan_from(&game, level_index(&level).ok_or("invalid-selection")?, &originals(&a.engine, &id)).map(Value::Array)
    })
    .await
}

/// Replaces whatever level the game had with this one.
fn set_level(engine: &Engine, game: &gameconfig::Game, level: usize) -> Res<()> {
    engine.restore(&cfg(&game.id))?;
    let plan = gameconfig::plan(game, level)?;
    if plan.is_empty() {
        engine.remember(&format!("cfg-level:{}", game.id), None);
        return Err("nothing-to-change".into());
    }
    engine.apply_custom(&cfg(&game.id), &[gameconfig::op(game, &plan)], "none")?;
    engine.remember(&format!("cfg-level:{}", game.id), Some(LEVELS[level]));
    Ok(())
}

#[tauri::command]
pub async fn apply_game_settings(app: S<'_>, id: String, level: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let game = gameconfig::find(&id).ok_or("config-missing")?;
        let level = level_index(&level).ok_or("invalid-selection")?;
        if !a.confirm(
            &format!("Se bajarán los gráficos de {} en su propio archivo de ajustes. Antes se guarda una copia y puedes volver atrás cuando quieras.\n\nEl juego tiene que estar cerrado.", game.name),
            &format!("The graphics of {} will be lowered in its own settings file. A copy is saved first and you can go back any time.\n\nThe game must be closed.", game.name),
        ) {
            return Ok(Value::Bool(false));
        }
        set_level(&a.engine, &game, level).map(|_| Value::Bool(true))
    })
    .await
}

#[tauri::command]
pub async fn restore_game_settings(app: S<'_>, id: String) -> Res<bool> {
    let a = app.inner().clone();
    blocking(move || a.engine.restore(&cfg(&id))).await
}

// --- graphics card ----------------------------------------------------------------------------------

#[tauri::command]
pub async fn gpu_status(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let mut v = gpu::status(&a.engine);
        v["cards"] = json!(monitor::hardware()["gpus"].as_array().into_iter().flatten().filter_map(|g| g["Name"].as_str().map(str::to_string)).collect::<Vec<_>>());
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn gpu_try(app: S<'_>, core: i32, vram: i32, power: u32) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        a.need_admin()?;
        if core > 0 || vram > 0 {
            let once = a.engine.recall("gpu-warned").is_some();
            if !once && !a.confirm(
                "Vas a subir la velocidad de tu gráfica. Si es demasiado, el juego o el driver pueden cerrarse; al reiniciar vuelve a la velocidad de fábrica.\n\nTendrás 20 segundos para confirmar que todo se ve bien. Si no lo haces, se deshace solo.",
                "You are about to raise your graphics card's speed. If it is too much, the game or the driver may close; restarting brings the factory speed back.\n\nYou will have 20 seconds to confirm everything looks fine. If you do not, it undoes itself.",
            ) {
                return Ok(Value::Bool(false));
            }
            a.engine.remember("gpu-warned", Some("1"));
        }
        gpu::attempt(&a.engine, core, vram, power)
    })
    .await
}

#[tauri::command]
pub async fn gpu_keep(app: S<'_>, start: bool) -> Res<()> {
    let a = app.inner().clone();
    blocking(move || gpu::keep(&a.engine, start)).await
}

#[tauri::command]
pub async fn gpu_cancel(app: S<'_>) -> Res<()> {
    let a = app.inner().clone();
    blocking(move || {
        gpu::cancel(&a.engine);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn gpu_factory(app: S<'_>) -> Res<()> {
    let a = app.inner().clone();
    blocking(move || {
        gpu::factory(&a.engine);
        Ok(())
    })
    .await
}

// --- processor --------------------------------------------------------------------------------------

#[tauri::command]
pub async fn cpu_status(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || Ok(cpu::status(&a.engine))).await
}

/// One of the ready modes, or "propio" with the sliders' values.
#[tauri::command]
pub async fn cpu_apply(app: S<'_>, mode: String, tune: Option<Value>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        a.need_admin()?;
        let values = match (cpu::mode(&mode), tune) {
            (Some(t), _) => t,
            (None, Some(v)) if mode == "propio" => {
                let get = |key: &str| v[key].as_u64().ok_or("invalid-selection");
                cpu::Tune { boost: get("boost")?, saving: get("saving")?, cooling: get("cooling")?, top: get("top")? }
            }
            _ => return Err("invalid-selection".into()),
        };
        cpu::apply(&a.engine, &mode, values)?;
        Ok(cpu::status(&a.engine))
    })
    .await
}

#[tauri::command]
pub async fn cpu_restore(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        cpu::restore(&a.engine)?;
        Ok(cpu::status(&a.engine))
    })
    .await
}

// --- BIOS -------------------------------------------------------------------------------------------

#[tauri::command]
pub async fn bios_status(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let mut d = bios::read()?;
        if let Some(before) = a.engine.recall("bios-visit").and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            d["improved"] = json!(bios::improved(&before, &bios::footprint(&d)));
        }
        Ok(d)
    })
    .await
}

#[tauri::command]
pub async fn bios_restart(app: S<'_>) -> Res<bool> {
    let a = app.inner().clone();
    blocking(move || {
        a.need_admin()?;
        if !a.confirm(
            "El PC se reiniciará y entrará en la BIOS. Guarda lo que tengas abierto y ten a mano los pasos (puedes hacerles una foto).",
            "The PC will restart and enter the BIOS. Save your work and keep the steps at hand (you can take a photo of them).",
        ) {
            return Ok(false);
        }
        if let Ok(d) = bios::read() {
            a.engine.remember("bios-visit", Some(&bios::footprint(&d).to_string()));
        }
        bios::restart_into().map(|_| true)
    })
    .await
}

// --- a whole configuration at once (Galactic Mode and codes) ----------------------------------------

struct Bundle {
    game: Option<gameconfig::Game>,
    level: usize,
    cpu: Option<String>,
    tweaks: Vec<String>,
    boost: bool,
}

/// Applies the parts and remembers under `key` exactly what this call changed.
fn apply_bundle(a: &App, key: &str, b: Bundle) -> Value {
    let previous = recall(a, key);
    let before: Vec<String> = a.engine.changes().into_iter().map(|c| c.id).collect();
    // The power plan goes first: processor settings belong to the plan that is active.
    let mut report = a.engine.apply(&b.tweaks);
    let mut failed: Vec<Value> = report["failed"].as_array().cloned().unwrap_or_default();
    // Something this PC does not have is not a failure.
    failed.retain(|f| f["error"] != "not-applicable");
    let mut mine: Vec<String> = b.tweaks.iter().filter(|i| !before.contains(i) && a.engine.is_applied(i)).cloned().collect();
    let mut cpu_done = false;
    if let Some((name, tune)) = b.cpu.as_deref().and_then(|m| cpu::mode(m).map(|t| (m, t))) {
        match cpu::apply(&a.engine, name, tune) {
            Ok(()) => cpu_done = true,
            Err(error) => failed.push(json!({ "id": cpu::CHANGE, "error": error })),
        }
    }
    let mut game_done = Value::Null;
    if let Some(game) = &b.game {
        match set_level(&a.engine, game, b.level) {
            Ok(()) => game_done = json!(game.id),
            // Already as low as this level goes.
            Err(error) if error == "nothing-to-change" => {}
            Err(error) => failed.push(json!({ "id": cfg(&game.id), "error": error })),
        }
    }
    let mut boost_was = Value::Null;
    if b.boost {
        let mut p = a.preferences_view();
        if p["boost"] != true {
            p["boost"] = json!(true);
            if store::save_preferences(&a.db, &p).is_ok() {
                boost_was = json!(false);
                a.sync_boost();
            }
        }
    }
    let mut at = json!(store::now_iso());
    if let Some(old) = previous {
        // Changing the level keeps what the first one did, so undoing takes everything back.
        mine.extend(old["tweaks"].as_array().into_iter().flatten().filter_map(|t| t.as_str().map(str::to_string)).filter(|t| a.engine.is_applied(t)));
        mine.sort();
        mine.dedup();
        at = old["at"].clone();
        if boost_was.is_null() {
            boost_was = old["boostWas"].clone();
        }
    }
    a.engine.remember(
        key,
        Some(&json!({ "at": at, "game": b.game.as_ref().map(|g| g.id.clone()), "gameName": b.game.as_ref().map(|g| g.name.clone()), "exes": b.game.as_ref().map(|g| g.exes.clone()).unwrap_or_default(), "level": LEVELS[b.level], "tweaks": mine, "cpu": cpu_done, "config": game_done, "boostWas": boost_was }).to_string()),
    );
    report["failed"] = json!(failed);
    report
}

fn recall(a: &App, key: &str) -> Option<Value> {
    a.engine.recall(key).and_then(|t| serde_json::from_str(&t).ok())
}

/// Undoes what `apply_bundle` did under `key`, in the opposite order. Returns what could not go back.
fn undo_bundle(a: &App, key: &str) -> Vec<Value> {
    let Some(saved) = recall(a, key) else { return Vec::new() };
    let mut failed = Vec::new();
    let mut back = |id: &str| {
        if let Err(error) = a.engine.restore(id) {
            failed.push(json!({ "id": id, "error": error }));
        }
    };
    if let Some(id) = saved["config"].as_str() {
        back(&cfg(id));
    }
    if saved["cpu"] == true {
        back(cpu::CHANGE);
    }
    let ids: Vec<&str> = saved["tweaks"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    // The catalog starts with the power plan: undone last, once nothing else is stored in it.
    for t in catalog::tweaks().iter().rev().filter(|t| ids.contains(&t.id)) {
        back(t.id);
    }
    if saved["boostWas"] == false {
        let mut p = a.preferences_view();
        p["boost"] = json!(false);
        let _ = store::save_preferences(&a.db, &p);
        a.sync_boost();
    }
    if failed.is_empty() {
        a.engine.remember(key, None);
    }
    failed
}

/// Forgets every "this is on" mark: used after everything was undone.
pub fn forget_marks(engine: &Engine) {
    for key in [galactic::MEMORY, CODE_MARK, "cpu-mode"] {
        engine.remember(key, None);
    }
}

fn chosen_game(id: &Option<String>) -> Res<Option<gameconfig::Game>> {
    match id {
        Some(id) => gameconfig::find(id).map(Some).ok_or_else(|| "config-missing".into()),
        None => Ok(None),
    }
}

// --- Galactic Mode ----------------------------------------------------------------------------------

#[tauri::command]
pub async fn galactic_status(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let runs = store::fps_runs(&a.db);
        let active = recall(&a, galactic::MEMORY);
        let (before, after) = match &active {
            Some(v) => {
                let exes: Vec<String> = v["exes"].as_array().into_iter().flatten().filter_map(|e| e.as_str().map(str::to_string)).collect();
                galactic::before_after(&runs, v["at"].as_str().unwrap_or(""), &exes)
            }
            None => (runs.iter().find(|r| r["label"] != "on").cloned().unwrap_or(Value::Null), Value::Null),
        };
        // What limits the PC, as seen in the last measurement that recorded it.
        let limits = runs.iter().find(|r| r["stats"]["limits"].is_object()).map(|r| json!({ "game": r["game"], "limits": r["stats"]["limits"] }));
        let tier = recall(&a, "pc_profile").map(|v| v["tier"].clone()).unwrap_or(Value::Null);
        Ok(json!({ "active": active, "before": before, "after": after, "limits": limits, "tier": tier, "changes": a.engine.changes().len() }))
    })
    .await
}

#[tauri::command]
pub async fn galactic_plan(app: S<'_>, game: Option<String>, level: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let level = level_index(&level).ok_or("invalid-selection")?;
        let game = chosen_game(&game)?;
        let prior = game.as_ref().map(|g| originals(&a.engine, &g.id)).unwrap_or(Value::Null);
        let states: std::collections::HashMap<String, String> = a.engine.status()["tweaks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| Some((t["id"].as_str()?.to_string(), t["state"].as_str()?.to_string())))
            .collect();
        let model = monitor::cpu_model().unwrap_or_default();
        Ok(Value::Array(galactic::groups(game.as_ref(), level, native::has_battery(), &model, &prior, |id| states.get(id).cloned().unwrap_or_default())))
    })
    .await
}

#[tauri::command]
pub async fn galactic_apply(app: S<'_>, game: Option<String>, level: String, skip: Vec<String>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        a.need_admin()?;
        let level = level_index(&level).ok_or("invalid-selection")?;
        let game = chosen_game(&game)?;
        if game.as_ref().is_some_and(gameconfig::is_running) {
            return Err("game-running".into());
        }
        let laptop = native::has_battery();
        let model = monitor::cpu_model().unwrap_or_default();
        let keep = |id: &str| !skip.iter().any(|s| s == id);
        let tweaks: Vec<String> = galactic::windows(level, laptop, &model).into_iter().filter(|id| keep(id)).map(String::from).collect();
        let point = a.prefs()["restorePoint"] == true;
        let note = |es: &str, en: &str| if point { (es.to_string(), en.to_string()) } else { Default::default() };
        let (note_es, note_en) = note("\n\nAntes se creará un punto de restauración de Windows (puede tardar un minuto).", "\n\nA Windows restore point will be created first (it may take a minute).");
        let name = game.as_ref().filter(|_| keep("game")).map(|g| g.name.clone());
        let (what_es, what_en) = match &name {
            Some(n) => (format!("los gráficos de {n}, la gráfica, el procesador y Windows"), format!("the graphics of {n}, the graphics card, the processor and Windows")),
            None => ("la gráfica, el procesador y Windows".to_string(), "the graphics card, the processor and Windows".to_string()),
        };
        if !a.confirm(
            &format!("Modo Galáctico va a ajustar {what_es}. Se guarda cada valor anterior y puedes desactivarlo todo con un botón.{note_es}"),
            &format!("Galactic Mode will tune {what_en}. Every previous value is saved and one button turns it all off.{note_en}"),
        ) {
            return Ok(Value::Bool(false));
        }
        let restore = if point { restore_point() } else { "skipped" };
        let cpu = keep("cpu").then(|| galactic::processor(level, laptop).to_string());
        let mut report = apply_bundle(&a, galactic::MEMORY, Bundle { game: game.filter(|_| keep("game")), level, cpu, tweaks, boost: keep("play") });
        report["restorePoint"] = json!(restore);
        Ok(report)
    })
    .await
}

#[tauri::command]
pub async fn galactic_undo(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        if !a.confirm("¿Desactivar el Modo Galáctico y dejar todo como estaba?", "Turn Galactic Mode off and leave everything as it was?") {
            return Ok(Value::Bool(false));
        }
        Ok(json!({ "failed": undo_bundle(&a, galactic::MEMORY) }))
    })
    .await
}

// --- codes and community ----------------------------------------------------------------------------

const CODE_MARK: &str = "code-applied";

/// The code of what is applied on this PC, with the graphics of one game if the user wants.
#[tauri::command]
pub async fn code_export(app: S<'_>, game: Option<String>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        let applied: Vec<String> = a.engine.changes().into_iter().map(|c| c.id).collect();
        let level = game.as_ref().and_then(|g| applied_level(&a.engine, g)).and_then(|l| level_index(&l));
        let config = codes::Config {
            game: game.filter(|_| level.is_some()),
            level,
            cpu: a.engine.is_applied(cpu::CHANGE).then(|| a.engine.recall("cpu-mode")).flatten(),
            tweaks: codes::ORDER.iter().filter(|id| applied.iter().any(|x| x == *id) && codes::allowed(id)).map(|s| s.to_string()).collect(),
            newer: false,
        };
        Ok(codes::preview(&config))
    })
    .await
}

/// What a code would do on this PC. Changes nothing.
#[tauri::command]
pub async fn code_read(text: String) -> Res<Value> {
    blocking(move || {
        let config = codes::decode(&text)?;
        let mut v = codes::preview(&config);
        v["gameHere"] = json!(config.game.as_deref().is_some_and(|g| gameconfig::find(g).is_some()));
        Ok(v)
    })
    .await
}

#[tauri::command]
pub async fn code_apply(app: S<'_>, text: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        a.need_admin()?;
        let config = codes::decode(&text)?;
        let game = config.game.as_deref().and_then(gameconfig::find).filter(|_| config.level.is_some());
        if game.as_ref().is_some_and(gameconfig::is_running) {
            return Err("game-running".into());
        }
        let tweaks: Vec<String> = config.tweaks.iter().filter(|t| codes::allowed(t)).cloned().collect();
        let english = a.english();
        let mut names: Vec<String> = Vec::new();
        if let Some(g) = &game {
            names.push(if english { format!("Graphics of {}", g.name) } else { format!("Gráficos de {}", g.name) });
        }
        if config.cpu.is_some() {
            names.push(a.t("Modo del procesador", "Processor mode").to_string());
        }
        names.extend(catalog::tweaks().iter().filter(|t| tweaks.iter().any(|i| i == t.id)).map(|t| if english { t.en[0] } else { t.es[0] }.to_string()));
        if names.is_empty() {
            return Err("nothing-to-change".into());
        }
        let list = bullets(&names, english);
        if !a.confirm(&format!("Este código aplicará lo siguiente. Todo se puede deshacer:\n\n{list}"), &format!("This code will apply the following. All of it can be undone:\n\n{list}")) {
            return Ok(Value::Bool(false));
        }
        let restore = if a.prefs()["restorePoint"] == true { restore_point() } else { "skipped" };
        let mut report = apply_bundle(&a, CODE_MARK, Bundle { game, level: config.level.unwrap_or(0), cpu: config.cpu, tweaks, boost: false });
        report["restorePoint"] = json!(restore);
        Ok(report)
    })
    .await
}

#[tauri::command]
pub fn code_active(app: S) -> bool {
    app.engine.recall(CODE_MARK).is_some()
}

#[tauri::command]
pub async fn code_undo(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        if !a.confirm("¿Deshacer lo que aplicó el último código?", "Undo what the last code applied?") {
            return Ok(Value::Bool(false));
        }
        Ok(json!({ "failed": undo_bundle(&a, CODE_MARK) }))
    })
    .await
}

#[tauri::command]
pub async fn community(again: bool) -> Res<Value> {
    blocking(move || {
        let (shared, error) = match community::fetch(again) {
            Ok(list) => (list, None),
            Err(e) => (Vec::new(), Some(e)),
        };
        Ok(json!({ "starters": community::starters(), "shared": shared, "error": error }))
    })
    .await
}

/// Opens GitHub with the post written. Nothing is sent from here.
#[tauri::command]
pub fn community_publish(app: S, title: String, pc: String, code: String) -> Res<()> {
    let url = community::publish_url(&title, &pc, &code, app.english())?;
    native::open_url(&url).then_some(()).ok_or_else(|| "open-failed".into())
}

#[tauri::command]
pub fn community_open(number: u64) -> Res<()> {
    native::open_url(&community::post_url(number)).then_some(()).ok_or_else(|| "open-failed".into())
}

// --- built-in apps ----------------------------------------------------------------------------------

fn removed_apps(a: &App) -> Vec<String> {
    a.engine.recall("apps-removed").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

#[tauri::command]
pub async fn builtin_apps(app: S<'_>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || debloat::list(&removed_apps(&a))).await
}

#[tauri::command]
pub async fn remove_apps(app: S<'_>, ids: Vec<String>) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        a.need_admin()?;
        if ids.is_empty() || ids.len() > 40 {
            return Err("invalid-selection".into());
        }
        let list = debloat::list(&[])?;
        let english = a.english();
        let names: Vec<String> = list["installed"].as_array().into_iter().flatten().filter(|x| ids.iter().any(|i| x["id"] == i.as_str())).filter_map(|x| x["name"][english as usize].as_str().map(str::to_string)).collect();
        if names.is_empty() {
            return Err("invalid-selection".into());
        }
        let list = bullets(&names, english);
        if !a.confirm(
            &format!("Se quitarán estas apps de tu usuario. Se borra también lo que tengas guardado solo dentro de ellas:\n\n{list}\n\nPuedes volver a instalarlas desde aquí o desde la Microsoft Store."),
            &format!("These apps will be removed from your user. Anything saved only inside them is deleted too:\n\n{list}\n\nYou can install them again from here or from the Microsoft Store."),
        ) {
            return Ok(Value::Bool(false));
        }
        let (mut removed, mut failed) = (removed_apps(&a), Vec::new());
        for id in &ids {
            match debloat::remove(id) {
                Ok(()) => removed.push(id.clone()),
                Err(error) => failed.push(json!({ "id": id, "error": error })),
            }
        }
        removed.sort();
        removed.dedup();
        a.engine.remember("apps-removed", Some(&json!(removed).to_string()));
        let mut view = debloat::list(&removed)?;
        view["failed"] = json!(failed);
        Ok(view)
    })
    .await
}

/// True when the app is back; false when the Store was opened to download it.
#[tauri::command]
pub async fn bring_back_app(app: S<'_>, id: String) -> Res<bool> {
    let a = app.inner().clone();
    blocking(move || {
        if debloat::bring_back(&id)? {
            let left: Vec<String> = removed_apps(&a).into_iter().filter(|x| *x != id).collect();
            a.engine.remember("apps-removed", Some(&json!(left).to_string()));
            return Ok(true);
        }
        native::open_as_user(&debloat::store_link(&id)?).then_some(false).ok_or_else(|| "open-failed".into())
    })
    .await
}

// --- repairs ----------------------------------------------------------------------------------------

#[tauri::command]
pub fn fixes_list() -> Value {
    fixes::list()
}

/// "done", "opened" or false when the user said no.
#[tauri::command]
pub async fn run_fix(app: S<'_>, id: String) -> Res<Value> {
    let a = app.inner().clone();
    blocking(move || {
        a.need_admin()?;
        let (es, en) = fixes::question(&id)?;
        if !a.confirm(&es, &en) {
            return Ok(Value::Bool(false));
        }
        fixes::run(&id, a.english()).map(|r| json!(r))
    })
    .await
}

/// Programs Game Boost can close while playing, and which of them are open.
#[tauri::command]
pub async fn closable_apps() -> Res<Value> {
    blocking(|| Ok(boost::closable())).await
}

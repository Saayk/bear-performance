//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! SQLite state (same schema as the Electron version) and the preferences.

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub type Db = Arc<Mutex<Connection>>;

pub const BOOLEAN_SETTINGS: &[&str] = &[
    "motion", "tray", "notifications", "startup", "boost", "boostPriority", "boostBackground", "boostTimer", "boostStandby", "boostPlan", "autoClean", "restorePoint",
    "transparency", "autoUpdate", "boostServices", "onboarded", "autoDetect", "gameDscp", "crosshair", "crosshairOutline", "crosshairFullscreenOnly",
];

/// Whole-number settings and the range each one accepts.
const NUMBER_SETTINGS: &[(&str, i64, i64)] = &[
    ("crosshairSize", 6, 128), ("crosshairThickness", 1, 8), ("crosshairGap", 0, 24), ("crosshairOpacity", 20, 100),
    ("crosshairX", -60, 60), ("crosshairY", -60, 60),
];

pub fn defaults() -> Value {
    json!({
        "language": "es", "interval": 1500, "motion": true, "tray": false, "notifications": true,
        "boost": false, "boostPriority": true, "boostBackground": true, "boostTimer": true, "boostStandby": false, "boostPlan": true,
        "autoClean": false, "restorePoint": true,
        "transparency": true, "autoUpdate": true, "boostServices": true, "boostTimerMs": 5000, "boostFreeMb": 1024, "onboarded": false,
        "autoDetect": true, "gameDscp": false, "boostClose": [],
        "crosshair": false, "crosshairStyle": "cross-gap", "crosshairColor": "#00ff66", "crosshairSize": 28, "crosshairThickness": 2,
        "crosshairGap": 4, "crosshairOpacity": 100, "crosshairOutline": true, "crosshairFullscreenOnly": false, "crosshairX": 0, "crosshairY": 0
    })
}

/// ISO 8601 UTC timestamp ("2026-12-12T16:30:00.000Z"), the format the Electron version stored.
pub fn now_iso() -> String {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let (secs, millis) = (ms.div_euclid(1000), ms.rem_euclid(1000));
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{millis:03}Z", rem / 3600, rem / 60 % 60, rem % 60)
}

/// Milliseconds since the epoch of a timestamp written by now_iso (or Date.toISOString).
pub fn parse_iso(text: &str) -> Option<i64> {
    let n = |a: usize, b: usize| text.get(a..b)?.parse::<i64>().ok();
    let (y, m, d, hh, mm, ss) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 86400) + hh * 3600 + mm * 60 + ss) * 1000)
}

/// Copies the Electron database the first time (never moves it), so every saved "before" value
/// stays restorable after the switch to Rust.
fn migrate(target: &Path) {
    if target.exists() {
        return;
    }
    let Ok(appdata) = std::env::var("APPDATA") else { return };
    let candidates = [
        PathBuf::from(&appdata).join("bearperformance").join("bearperformance.sqlite"),
        PathBuf::from(&appdata).join("realoptimizer").join("realoptimizer.sqlite"),
    ];
    let Some(old) = candidates.iter().find(|p| p.exists()) else { return };
    // Through SQLite's own backup so a WAL file next to the old database is folded in.
    let copy = || -> rusqlite::Result<()> {
        let source = Connection::open(old)?;
        source.backup(rusqlite::MAIN_DB, target, None::<fn(rusqlite::backup::Progress)>)
    };
    if copy().is_err() {
        let _ = std::fs::remove_file(target);
    }
}

pub fn open(dir: &Path) -> Db {
    let _ = std::fs::create_dir_all(dir);
    let file = dir.join("bearperformance.sqlite");
    migrate(&file);
    // A damaged or locked file must never keep the app from opening: it is set aside (not deleted) and a
    // new one is started; if even that fails, this run works from memory.
    let c = connect(&file).unwrap_or_else(|_| {
        for suffix in ["", "-wal", "-shm"] {
            let name = format!("bearperformance.sqlite{suffix}");
            let _ = std::fs::rename(dir.join(&name), dir.join(format!("damaged-{}-{name}", now_iso().replace(':', "-"))));
        }
        connect(&file).or_else(|_| prepare(Connection::open_in_memory()?)).expect("database in memory")
    });
    Arc::new(Mutex::new(c))
}

fn connect(file: &Path) -> rusqlite::Result<Connection> {
    prepare(Connection::open(file)?)
}

fn prepare(c: Connection) -> rusqlite::Result<Connection> {
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute_batch(
        "PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;
         CREATE TABLE IF NOT EXISTS preferences (id INTEGER PRIMARY KEY CHECK (id = 1), settings TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS games (path TEXT PRIMARY KEY, name TEXT NOT NULL, added TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS fps_runs (id INTEGER PRIMARY KEY AUTOINCREMENT, created TEXT NOT NULL, game TEXT NOT NULL, label TEXT NOT NULL, stats TEXT NOT NULL);",
    )?;
    // Added in 0.5.0: how to start each game and how often it is played (fails harmlessly once added).
    for column in ["launch TEXT", "plays INTEGER NOT NULL DEFAULT 0", "played TEXT"] {
        let _ = c.execute(&format!("ALTER TABLE games ADD COLUMN {column}"), []);
    }
    Ok(c)
}

/// Once per PC: older versions (and quick start) turned standby purging on for everybody. "Free" memory is
/// almost always under the limit on a healthy Windows, so it emptied the file cache every 45 s while
/// playing and the game had to read the disk again: stutter.
pub fn retire_standby_purge(db: &Db) {
    let mut p = preferences(db);
    if p["boostStandby"] == true {
        p["boostStandby"] = json!(false);
        p["startup"] = json!(false); // only needed to pass validation, never stored
        let _ = save_preferences(db, &p);
    }
}

/// Saved preferences over the defaults.
pub fn preferences(db: &Db) -> Value {
    let row: Option<String> = db.lock().unwrap().query_row("SELECT settings FROM preferences WHERE id = 1", [], |r| r.get(0)).optional().ok().flatten();
    let mut out = defaults();
    if let Some(Value::Object(saved)) = row.and_then(|r| serde_json::from_str(&r).ok()) {
        for (k, v) in saved {
            out[k] = v;
        }
    }
    out
}

/// Validates and stores the preferences (only known keys are kept).
pub fn save_preferences(db: &Db, settings: &Value) -> Result<(), String> {
    let ok = matches!(settings["language"].as_str(), Some("es" | "en"))
        && matches!(settings["interval"].as_u64(), Some(1000 | 1500 | 3000 | 5000))
        && matches!(settings["boostTimerMs"].as_u64(), Some(5000 | 10000))
        && matches!(settings["boostFreeMb"].as_u64(), Some(512 | 1024 | 2048 | 4096))
        && BOOLEAN_SETTINGS.iter().all(|k| settings[*k].is_boolean())
        && NUMBER_SETTINGS.iter().all(|(k, lo, hi)| settings[*k].as_i64().is_some_and(|n| (*lo..=*hi).contains(&n)))
        && settings["boostClose"].as_array().is_some_and(|a| a.len() <= 40 && a.iter().all(|x| x.as_str().is_some_and(|s| s.len() <= 40)))
        && settings["crosshairStyle"].as_str().is_some_and(|s| (1..=24).contains(&s.len()) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
        && settings["crosshairColor"].as_str().is_some_and(|c| c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit()));
    if !ok {
        return Err("invalid-preferences".into());
    }
    let mut keep = Map::new();
    if let Value::Object(d) = defaults() {
        for k in d.keys() {
            keep.insert(k.clone(), settings[k].clone());
        }
    }
    db.lock()
        .unwrap()
        .execute("INSERT OR REPLACE INTO preferences VALUES (1, ?1)", params![Value::Object(keep).to_string()])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub struct Game {
    pub path: String,
    pub name: String,
    pub added: String,
    /// steam://, com.epicgames.launcher:// or riot:<product>; None starts the .exe itself.
    pub launch: Option<String>,
    pub plays: i64,
    pub played: Option<String>,
}

/// The games, most recently played first.
pub fn games(db: &Db) -> Vec<Game> {
    let c = db.lock().unwrap();
    let mut stmt = c.prepare("SELECT path, name, added, launch, plays, played FROM games ORDER BY COALESCE(played, '') DESC, added").unwrap();
    stmt.query_map([], |r| Ok(Game { path: r.get(0)?, name: r.get(1)?, added: r.get(2)?, launch: r.get(3)?, plays: r.get(4)?, played: r.get(5)? }))
        .unwrap()
        .flatten()
        .collect()
}

/// Adds a game; true if it was new. A known way to launch it is filled in for games already listed.
pub fn add_game(db: &Db, path: &str, name: &str, launch: Option<&str>) -> bool {
    let c = db.lock().unwrap();
    let added = c.execute("INSERT OR IGNORE INTO games (path, name, added, launch) VALUES (?1, ?2, ?3, ?4)", params![path, name, now_iso(), launch]).map(|n| n > 0).unwrap_or(false);
    if !added && launch.is_some() {
        let _ = c.execute("UPDATE games SET launch = ?2 WHERE path = ?1 AND launch IS NULL", params![path, launch]);
    }
    added
}

/// Counts one more game session.
pub fn record_play(db: &Db, path: &str) {
    let _ = db.lock().unwrap().execute("UPDATE games SET plays = plays + 1, played = ?2 WHERE path = ?1", params![path, now_iso()]);
}

pub fn remove_game(db: &Db, path: &str) {
    let _ = db.lock().unwrap().execute("DELETE FROM games WHERE path = ?1", params![path]);
}

/// Saves an FPS measurement (label: "off", "on" or "manual") and returns its id.
pub fn add_fps_run(db: &Db, game: &str, label: &str, stats: &Value) -> i64 {
    let c = db.lock().unwrap();
    let _ = c.execute("INSERT INTO fps_runs (created, game, label, stats) VALUES (?1, ?2, ?3, ?4)", params![now_iso(), game, label, stats.to_string()]);
    c.last_insert_rowid()
}

pub fn fps_runs(db: &Db) -> Vec<Value> {
    let c = db.lock().unwrap();
    let mut stmt = c.prepare("SELECT id, created, game, label, stats FROM fps_runs ORDER BY id DESC LIMIT 40").unwrap();
    stmt.query_map([], |r| {
        let stats: String = r.get(4)?;
        Ok(json!({ "id": r.get::<_, i64>(0)?, "created": r.get::<_, String>(1)?, "game": r.get::<_, String>(2)?, "label": r.get::<_, String>(3)?, "stats": serde_json::from_str::<Value>(&stats).unwrap_or(Value::Null) }))
    })
    .unwrap()
    .flatten()
    .collect()
}

pub fn clear_fps_runs(db: &Db) {
    let _ = db.lock().unwrap().execute("DELETE FROM fps_runs", []);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_round_trip() {
        let now = now_iso();
        assert_eq!(now.len(), 24);
        assert_eq!(parse_iso("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(parse_iso("2026-12-12T00:00:00.000Z"), Some(1_797_033_600_000));
        let ms = parse_iso(&now).unwrap();
        assert!(ms > 1_700_000_000_000);
    }

    #[test]
    fn a_damaged_database_is_set_aside_and_the_app_still_opens() {
        let dir = std::env::temp_dir().join(format!("bp-store-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("bearperformance.sqlite"), vec![7u8; 8192]).unwrap();
        let db = open(&dir);
        assert_eq!(preferences(&db)["language"], "es");
        assert!(std::fs::read_dir(&dir).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("damaged-")));
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn standby_purge_is_turned_off_once() {
        let db: Db = Arc::new(Mutex::new(prepare(Connection::open_in_memory().unwrap()).unwrap()));
        let mut p = preferences(&db);
        p["startup"] = json!(false);
        p["boostStandby"] = json!(true);
        save_preferences(&db, &p).unwrap();
        retire_standby_purge(&db);
        assert_eq!(preferences(&db)["boostStandby"], false);
    }

    /// Saved preferences never hold "startup" (it comes from the scheduled task), so a save built from
    /// them alone is refused: the cause of "invalid preferences" on Play in 0.5.0.
    /// Closing the window ends the app unless the user asks for the tray (it was "always on" before 0.5.2).
    #[test]
    fn tray_defaults_off() {
        assert_eq!(defaults()["tray"], false);
    }

    #[test]
    fn startup_is_needed_to_save() {
        let db: Db = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
        db.lock().unwrap().execute_batch("CREATE TABLE preferences (id INTEGER PRIMARY KEY, settings TEXT NOT NULL);").unwrap();
        let mut p = preferences(&db);
        assert!(save_preferences(&db, &p).is_err());
        p["startup"] = json!(false);
        assert!(save_preferences(&db, &p).is_ok());
    }
}

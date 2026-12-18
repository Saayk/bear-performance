//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Finds installed Steam, Epic and Riot games (port of games.cjs).

use crate::sys::reg;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Found {
    pub name: String,
    pub path: String,
    /// How its launcher starts it (see `launch_command`).
    pub launch: Option<String>,
    /// The folder the game is installed in (any game executable inside it belongs to this entry).
    pub root: String,
}

/// Steam app id -> name and executable(s) relative to steamapps\common\<installdir>. First found wins.
const STEAM: &[(u32, &str, &[&str])] = &[
    (730, "Counter-Strike 2", &["game\\bin\\win64\\cs2.exe"]),
    (1172470, "Apex Legends", &["r5apex_dx12.exe", "r5apex.exe"]),
    (570, "Dota 2", &["game\\bin\\win64\\dota2.exe"]),
    (252490, "Rust", &["RustClient.exe"]),
    (578080, "PUBG: BATTLEGROUNDS", &["TslGame\\Binaries\\Win64\\TslGame.exe"]),
    (2357570, "Overwatch 2", &["Overwatch.exe"]),
    (359550, "Rainbow Six Siege", &["RainbowSix.exe", "RainbowSix_Vulkan.exe"]),
    (271590, "Grand Theft Auto V", &["GTA5.exe"]),
    (3240220, "Grand Theft Auto V Enhanced", &["GTA5_Enhanced.exe"]),
    (2073850, "THE FINALS", &["Discovery.exe"]),
    (2767030, "Marvel Rivals", &["MarvelGame\\Marvel\\Binaries\\Win64\\Marvel-Win64-Shipping.exe"]),
    (252950, "Rocket League", &["Binaries\\Win64\\RocketLeague.exe"]),
    (291550, "Brawlhalla", &["Brawlhalla.exe"]),
    (1245620, "ELDEN RING", &["Game\\eldenring.exe"]),
    (1091500, "Cyberpunk 2077", &["bin\\x64\\Cyberpunk2077.exe"]),
    (1086940, "Baldur's Gate 3", &["bin\\bg3.exe"]),
    (381210, "Dead by Daylight", &["DeadByDaylight\\Binaries\\Win64\\DeadByDaylight-Win64-Shipping.exe"]),
    (553850, "HELLDIVERS 2", &["bin\\helldivers2.exe"]),
    (1623730, "Palworld", &["Pal\\Binaries\\Win64\\Palworld-Win64-Shipping.exe"]),
];

/// Steam entries that are not games (Steamworks redistributables, Proton, runtimes).
const STEAM_TOOLS: &[u32] = &[228980, 1070560, 1391110, 1628350, 1493710, 2180100, 1826330];

/// Executables in a game folder that are never the game itself.
fn helper_exe(name: &str) -> bool {
    ["unins", "crash", "report", "redist", "setup", "install", "prereq", "dxweb", "vc_", "vcredist", "dotnet", "easyanticheat", "battleye", "be_service", "updater", "cefprocess", "helper", "unitycrashhandler"]
        .iter()
        .any(|w| name.contains(w))
}

/// The biggest executable in a game folder or one level below (bin\\, Binaries\\…): the game.
pub fn main_exe(root: &Path) -> Option<PathBuf> {
    let mut best: Option<(u64, PathBuf)> = None;
    let mut look = |dir: &Path| {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_lowercase();
            if !name.ends_with(".exe") || helper_exe(&name) {
                continue;
            }
            let size = e.metadata().map(|m| m.len()).unwrap_or(0);
            if best.as_ref().is_none_or(|(b, _)| size > *b) {
                best = Some((size, p));
            }
        }
    };
    look(root);
    for e in fs::read_dir(root).into_iter().flatten().flatten() {
        if e.path().is_dir() {
            look(&e.path());
        }
    }
    best.map(|(_, p)| p)
}

/// Epic AppName whose LaunchExecutable is only a launcher: the real game process instead.
const EPIC_REAL: &[(&str, &str, &str)] = &[("Fortnite", "Fortnite", "FortniteGame\\Binaries\\Win64\\FortniteClient-Win64-Shipping.exe")];

const RIOT: &[(&str, &str, &str, &str)] = &[
    ("valorant", "VALORANT", "C:\\Riot Games\\VALORANT\\live", "ShooterGame\\Binaries\\Win64\\VALORANT-Win64-Shipping.exe"),
    ("league_of_legends", "League of Legends", "C:\\Riot Games\\League of Legends", "Game\\League of Legends.exe"),
];

/// Every quoted value that follows `"key"` in a Valve KeyValues file, unescaped.
fn vdf_values(text: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(&needle) {
        rest = &rest[at + needle.len()..];
        let trimmed = rest.trim_start();
        let Some(body) = trimmed.strip_prefix('"') else { continue };
        let mut value = String::new();
        let mut chars = body.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => value.push(chars.next().unwrap_or('\\')),
                '"' => break,
                _ => value.push(c),
            }
        }
        out.push(value);
    }
    out
}

fn steam() -> Vec<Found> {
    let mut found = Vec::new();
    let root = reg::get("HKCU\\Software\\Valve\\Steam", "SteamPath").unwrap_or_default();
    let Some(root) = root["value"].as_str() else { return found };
    let steam_root = root.replace('/', "\\");
    let mut libraries = vec![steam_root.clone()];
    if let Ok(vdf) = fs::read_to_string(Path::new(&steam_root).join("steamapps\\libraryfolders.vdf")) {
        for lib in vdf_values(&vdf, "path") {
            if !libraries.iter().any(|l| l.eq_ignore_ascii_case(&lib)) {
                libraries.push(lib);
            }
        }
    }
    for library in &libraries {
        let Ok(entries) = fs::read_dir(Path::new(library).join("steamapps")) else { continue };
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().to_lowercase();
            let Some(id) = file.strip_prefix("appmanifest_").and_then(|f| f.strip_suffix(".acf")).and_then(|f| f.parse::<u32>().ok()) else { continue };
            if STEAM_TOOLS.contains(&id) {
                continue;
            }
            let acf = fs::read_to_string(entry.path()).unwrap_or_default();
            let Some(dir) = vdf_values(&acf, "installdir").into_iter().next() else { continue };
            let root = Path::new(library).join("steamapps\\common").join(&dir);
            let launch = Some(format!("steam://rungameid/{id}"));
            // Known games: their real game process. Any other game: its main executable.
            let known = STEAM.iter().find(|(k, _, _)| *k == id);
            let path = match known {
                Some((_, _, exes)) => exes.iter().map(|e| root.join(e)).find(|p| p.is_file()),
                None => main_exe(&root),
            };
            let name = known.map(|k| k.1.to_string()).or_else(|| vdf_values(&acf, "name").into_iter().next()).unwrap_or_else(|| dir.clone());
            if let Some(path) = path {
                found.push(Found { name: name.chars().take(80).collect(), path: path.to_string_lossy().into_owned(), launch, root: root.to_string_lossy().into_owned() });
            }
        }
    }
    found
}

fn epic(program_data: &Path) -> Vec<Found> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(program_data.join("Epic\\EpicGamesLauncher\\Data\\Manifests")) else { return found };
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().to_lowercase().ends_with(".item") {
            continue;
        }
        let Ok(item) = fs::read_to_string(entry.path()).map(|t| serde_json::from_str::<serde_json::Value>(&t).unwrap_or_default()) else { continue };
        let Some(location) = item["InstallLocation"].as_str() else { continue };
        if item["bIsIncompleteInstall"].as_bool() == Some(true) {
            continue;
        }
        let category = item["AppCategories"].as_array().map(|c| c.iter().filter_map(|x| x.as_str()).any(|c| {
            let c = c.to_lowercase();
            c.contains("plugin") || c.contains("engine") || c.contains("addon")
        }));
        // Epic also installs apps (Discord, Spotify…): those list "applications" without "games".
        let game = item["AppCategories"].as_array().is_none_or(|c| c.iter().any(|x| x.as_str() == Some("games")));
        if category == Some(true) || !game {
            continue;
        }
        let app = item["AppName"].as_str().unwrap_or("");
        let real = EPIC_REAL.iter().find(|(a, _, _)| *a == app);
        let name = real.map(|r| r.1.to_string()).unwrap_or_else(|| item["DisplayName"].as_str().or(item["AppName"].as_str()).unwrap_or("Juego").chars().take(80).collect());
        let Some(rel) = real.map(|r| r.2).or(item["LaunchExecutable"].as_str()) else { continue };
        if !rel.to_lowercase().ends_with(".exe") {
            continue;
        }
        let path = PathBuf::from(location.replace('/', "\\")).join(rel.replace('/', "\\"));
        if path.is_file() {
            // Epic starts a game from namespace:item:app (URL-encoded colons), the link its own shortcuts use.
            let launch = match (item["CatalogNamespace"].as_str(), item["CatalogItemId"].as_str()) {
                (Some(ns), Some(id)) if [ns, id, app].iter().all(|p| p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))) => {
                    Some(format!("com.epicgames.launcher://apps/{ns}%3A{id}%3A{app}?action=launch&silent=true"))
                }
                _ => None,
            };
            found.push(Found { name, path: path.to_string_lossy().into_owned(), launch, root: location.replace('/', "\\") });
        }
    }
    found
}

fn riot(program_data: &Path) -> Vec<Found> {
    let mut found = Vec::new();
    for (product, name, fallback, exe) in RIOT {
        let yaml = fs::read_to_string(program_data.join(format!("Riot Games\\Metadata\\{product}.live\\{product}.live.product_settings.yaml"))).unwrap_or_default();
        let listed = yaml.lines().find_map(|l| l.trim().strip_prefix("product_install_full_path:")).map(|v| v.trim().trim_matches('"').replace('/', "\\"));
        for base in listed.into_iter().chain(Some(fallback.to_string())) {
            let path = Path::new(&base).join(exe);
            if path.is_file() {
                found.push(Found { name: name.to_string(), path: path.to_string_lossy().into_owned(), launch: Some(format!("riot:{product}")), root: base.clone() });
                break;
            }
        }
    }
    found
}

/// Every supported game installed on this PC, without duplicates.
pub fn detect() -> Vec<Found> {
    let program_data = PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into()));
    let mut seen = HashSet::new();
    steam().into_iter().chain(epic(&program_data)).chain(riot(&program_data)).filter(|g| seen.insert(g.path.to_lowercase())).collect()
}

/// The Riot Client that starts Riot games (its path is in RiotClientInstalls.json).
fn riot_client() -> Option<String> {
    let program_data = std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into());
    let text = fs::read_to_string(Path::new(&program_data).join("Riot Games\\RiotClientInstalls.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    ["rc_default", "rc_live"].iter().filter_map(|k| v[*k].as_str()).map(|p| p.replace('/', "\\")).find(|p| Path::new(p).is_file())
}

/// What to open to start a game: (program or link, arguments). Launcher links go through the
/// launcher so updates, anti-cheat and sign-in work as usual.
pub fn launch_command(path: &str, launch: Option<&str>) -> Option<(String, Option<String>)> {
    match launch {
        Some(l) if l.starts_with("steam://rungameid/") || l.starts_with("com.epicgames.launcher://apps/") => Some((l.to_string(), None)),
        Some(l) if l.starts_with("riot:") => {
            let product = &l[5..];
            if !product.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                return None;
            }
            riot_client().map(|client| (client, Some(format!("--launch-product={product} --launch-patchline=live"))))
        }
        _ => Path::new(path).is_file().then(|| (path.to_string(), None)),
    }
}

/// The Steam link of a game executable inside `<library>\steamapps\common\<dir>\…`: the library
/// folder is read from the path itself, so libraries on other drives work without any registry.
fn steam_launch_from_path(exe: &str) -> Option<String> {
    let lower = exe.to_lowercase();
    let marker = "\\steamapps\\common\\";
    let at = lower.find(marker)?;
    let library = &exe[..at];
    let dir = exe[at + marker.len()..].split('\\').next()?;
    for entry in fs::read_dir(Path::new(library).join("steamapps")).ok()?.flatten() {
        let file = entry.file_name().to_string_lossy().to_lowercase();
        let Some(id) = file.strip_prefix("appmanifest_").and_then(|f| f.strip_suffix(".acf")).and_then(|f| f.parse::<u32>().ok()) else { continue };
        let acf = fs::read_to_string(entry.path()).unwrap_or_default();
        if vdf_values(&acf, "installdir").iter().any(|d| d.eq_ignore_ascii_case(dir)) && !STEAM_TOOLS.contains(&id) {
            return Some(format!("steam://rungameid/{id}"));
        }
    }
    None
}

/// Which launcher link starts this game? A game added by hand from a Steam, Epic or Riot folder is
/// started through its launcher, like the detected ones (so updates, DRM and anti-cheat work).
pub fn infer_launch(exe: &str) -> Option<String> {
    if let Some(link) = steam_launch_from_path(exe) {
        return Some(link);
    }
    match_launch(&detect(), exe)
}

fn match_launch(found: &[Found], exe: &str) -> Option<String> {
    let lower = exe.to_lowercase();
    found
        .iter()
        .find(|g| {
            let root = g.root.to_lowercase();
            g.launch.is_some() && (g.path.to_lowercase() == lower || (!root.is_empty() && lower.starts_with(&format!("{}\\", root.trim_end_matches('\\')))))
        })
        .and_then(|g| g.launch.clone())
}

/// The target of a Windows shortcut (.lnk), or None when it cannot be read.
pub fn resolve_lnk(path: &str) -> Option<String> {
    let script = format!("ConvertTo-Json ((New-Object -ComObject WScript.Shell).CreateShortcut({}).TargetPath)", crate::sys::quote(path));
    crate::sys::ps(&script, 20).ok()?.as_str().map(str::to_string).filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infer_launch_matches_steam_root() {
        let base = std::env::temp_dir().join(format!("bp-steam-test-{}", std::process::id()));
        let steamapps = base.join("steamapps");
        let game = steamapps.join("common").join("My Game");
        fs::create_dir_all(&game).unwrap();
        fs::write(steamapps.join("appmanifest_42.acf"), "\"AppState\"\n{\n\t\"appid\"\t\"42\"\n\t\"installdir\"\t\t\"My Game\"\n}").unwrap();
        let exe = game.join("game.exe");
        assert_eq!(steam_launch_from_path(&exe.to_string_lossy()).as_deref(), Some("steam://rungameid/42"));
        assert_eq!(steam_launch_from_path("C:\\Other\\game.exe"), None);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn launcher_games_match_by_folder() {
        let found = vec![Found { name: "G".into(), path: "D:\\Epic\\G\\bin\\g.exe".into(), launch: Some("com.epicgames.launcher://apps/x".into()), root: "D:\\Epic\\G".into() }];
        assert!(match_launch(&found, "d:\\epic\\g\\other.exe").is_some());
        assert!(match_launch(&found, "D:\\Epic\\Gx\\g.exe").is_none());
    }

    /// Prints what this PC has installed: cargo test -- --ignored installed_games --nocapture
    #[test]
    #[ignore]
    fn installed_games() {
        for g in detect() {
            println!("{} | {:?} | {}", g.name, g.launch, g.path);
        }
    }

    #[test]
    fn reads_vdf_paths() {
        let vdf = "\"libraryfolders\" { \"0\" { \"path\" \"D:\\\\SteamLibrary\" } \"1\" { \"path\"\t\t\"E:\\\\Games\" } }";
        assert_eq!(vdf_values(vdf, "path"), vec!["D:\\SteamLibrary", "E:\\Games"]);
    }
}

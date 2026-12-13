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
        for (id, name, exes) in STEAM {
            let acf = fs::read_to_string(Path::new(library).join(format!("steamapps\\appmanifest_{id}.acf"))).unwrap_or_default();
            let Some(dir) = vdf_values(&acf, "installdir").into_iter().next() else { continue };
            for exe in *exes {
                let path = Path::new(library).join("steamapps\\common").join(&dir).join(exe);
                if path.is_file() {
                    found.push(Found { name: name.to_string(), path: path.to_string_lossy().into_owned() });
                    break;
                }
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
        if category == Some(true) {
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
            found.push(Found { name, path: path.to_string_lossy().into_owned() });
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
                found.push(Found { name: name.to_string(), path: path.to_string_lossy().into_owned() });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_vdf_paths() {
        let vdf = "\"libraryfolders\" { \"0\" { \"path\" \"D:\\\\SteamLibrary\" } \"1\" { \"path\"\t\t\"E:\\\\Games\" } }";
        assert_eq!(vdf_values(vdf, "path"), vec!["D:\\SteamLibrary", "E:\\Games"]);
    }
}

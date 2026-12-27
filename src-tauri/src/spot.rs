//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Spots the games you open, even ones no list knows: the program in front that keeps drawing
//! frames (DirectX Present events, from the FPS counter's ETW session) while filling its monitor
//! is a game. Games Game Boost already knows count as soon as they are in front. Browsers, video
//! players, chat, streaming and creative apps never count.

use crate::{boost, fps, native};
use std::collections::{HashMap, HashSet};

/// Programs that draw full screen without being games.
const NOT_GAMES: &[&str] = &[
    "explorer", "dwm", "applicationframehost", "searchhost", "startmenuexperiencehost", "shellexperiencehost", "textinputhost", "lockapp",
    "chrome", "msedge", "msedgewebview2", "firefox", "opera", "opera_gx", "brave", "vivaldi", "iexplore", "arc",
    "discord", "discordptb", "discordcanary", "slack", "teams", "ms-teams", "zoom", "skype", "whatsapp", "telegram", "signal",
    "spotify", "vlc", "mpc-hc64", "mpc-hc", "mpc-be64", "potplayermini64", "potplayermini", "wmplayer", "video.ui", "microsoft.media.player", "mpv", "kmplayer",
    "obs64", "obs32", "streamlabs obs", "streamlabs desktop", "xsplit.core", "nvidia share", "nvcontainer", "radeonsoftware", "amdrsserv", "gamebar", "gamebarftserver",
    "steam", "steamwebhelper", "epicgameslauncher", "riotclientux", "riotclientservices", "battle.net", "eadesktop", "origin", "ubisoftconnect", "upc", "galaxyclient", "bear client",
    "code", "devenv", "idea64", "pycharm64", "rider64", "unity", "unity hub", "unrealeditor", "godot", "blender", "photoshop", "illustrator", "afterfx", "adobe premiere pro",
    "resolve", "davinci resolve", "figma", "notion", "obsidian", "winword", "excel", "powerpnt", "outlook", "acrobat", "acrord32", "mspaint", "photos", "snippingtool",
    "bear-performance", "taskmgr", "mmc", "cmd", "powershell", "pwsh", "windowsterminal", "conhost",
];

/// How many 5 s looks in a row a program must draw full screen before it counts (about 15 s).
const LOOKS: u32 = 3;
const MIN_FPS: f64 = 20.0;

pub enum Spot {
    /// A game that was not in the list.
    New { path: String, name: String },
    /// A listed game was started (once per run of it).
    Played { path: String },
}

#[derive(Default)]
pub struct Spotter {
    streak: HashMap<u32, u32>,
    done: HashSet<u32>,
    /// Looks spent on a program that has not drawn like a game yet.
    tries: HashMap<u32, u32>,
}

/// Programs that are never games: ordinary apps, launchers and anything inside the Windows folder.
pub fn never_a_game(path: &str) -> bool {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase();
    NOT_GAMES.contains(&stem(path).as_str()) || path.to_lowercase().starts_with(&format!("{windir}\\"))
}

fn stem(path: &str) -> String {
    let file = path.rsplit('\\').next().unwrap_or(path).to_lowercase();
    file.strip_suffix(".exe").unwrap_or(&file).to_string()
}

/// A readable name: the window title when it looks like one, else the file name.
fn name_for(title: &str, path: &str) -> String {
    let title: String = title.trim().chars().filter(|c| !c.is_control()).take(60).collect();
    if title.chars().filter(|c| c.is_alphanumeric()).count() >= 2 {
        title
    } else {
        path.rsplit('\\').next().unwrap_or(path).trim_end_matches(".exe").trim_end_matches(".EXE").to_string()
    }
}

impl Spotter {
    /// One look (every ~5 s). `listed`: paths of the games already in the list. `need_fps` is called
    /// only when frame counts are really needed (an unlisted program that could be a game) and starts
    /// the FPS session; it returns false when that is not possible. Listed games and ordinary
    /// programs never cost an FPS session.
    pub fn look(&mut self, listed: &[String], mut need_fps: impl FnMut() -> bool) -> Option<Spot> {
        if self.done.len() > 400 {
            self.done.clear();
        }
        let front = native::foreground()?;
        let own = std::process::id();
        self.streak.retain(|pid, _| *pid == front.pid);
        if front.shell || front.pid == own || front.pid == 0 || self.done.contains(&front.pid) {
            return None;
        }
        let path = native::process_path(front.pid)?;
        let lower = path.to_lowercase();
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase();
        let file = stem(&path);
        if NOT_GAMES.contains(&file.as_str()) || lower.starts_with(&format!("{windir}\\")) {
            self.done.insert(front.pid);
            return None;
        }
        if listed.iter().any(|p| p.eq_ignore_ascii_case(&path)) {
            self.done.insert(front.pid);
            return Some(Spot::Played { path });
        }
        let known = boost::KNOWN_GAMES.contains(&file.as_str());
        // Ordinary windowed programs never start the frame counter, and one that does not turn out to be
        // a game is given up on after two minutes: the event stream is not free on slow PCs.
        if !(front.fullscreen || known) {
            return None;
        }
        self.tries.retain(|pid, _| *pid == front.pid);
        let tries = self.tries.entry(front.pid).or_insert(0);
        *tries += 1;
        if *tries > 24 {
            self.done.insert(front.pid);
            return None;
        }
        if !need_fps() {
            return None;
        }
        let drawing = fps::live()["apps"].as_array().is_some_and(|apps| apps.iter().any(|a| a["pid"] == front.pid && a["fps"].as_f64().unwrap_or(0.0) >= MIN_FPS));
        if !drawing {
            self.streak.remove(&front.pid);
            return None;
        }
        let streak = self.streak.entry(front.pid).or_insert(0);
        *streak += 1;
        if *streak < if known { 1 } else { LOOKS } {
            return None;
        }
        self.done.insert(front.pid);
        Some(Spot::New { name: name_for(&front.title, &path), path })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn names() {
        assert_eq!(super::name_for("Minecraft 1.21.4", "C:\\x\\javaw.exe"), "Minecraft 1.21.4");
        assert_eq!(super::name_for("  ", "C:\\Games\\Hollow.exe"), "Hollow");
        assert_eq!(super::stem("C:\\A\\Game.EXE"), "game");
    }
}

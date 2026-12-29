//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Game Boost (port of boost.cjs). The Electron version ran a PowerShell watcher; here it is a native
//! thread: every 3 s it looks at the program in front. When it is a known game: game at Above normal
//! priority (High starves audio, input and network threads on CPUs with few cores), known background
//! apps at Below normal, the 0.5 ms timer and the max performance power plan. Everything goes back when
//! the game closes or the boost stops.

use crate::engine::Engine;
use crate::native::{self, PRIORITY_BELOW_NORMAL, PRIORITY_ABOVE_NORMAL, PRIORITY_NORMAL};
use crate::sys::power;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub const KNOWN_GAMES: &[&str] = &[
    "cs2", "csgo", "valorant-win64-shipping", "fortniteclient-win64-shipping", "league of legends", "r5apex", "r5apex_dx12",
    "robloxplayerbeta", "gta5", "gta5_enhanced", "overwatch", "rainbowsix", "rainbowsix_vulkan", "cod", "blackops6", "modernwarfare",
    "eldenring", "dota2", "rocketleague", "pubg", "tslgame", "destiny2", "minecraft.windows", "javaw", "escapefromtarkov",
    "rust", "deadbydaylight-win64-shipping", "thefinals", "marvel-win64-shipping", "helldivers2", "cyberpunk2077", "bf2042",
    "warzone", "fallguys_client", "brawlhalla", "osu!", "paladins", "smite", "starrail", "genshinimpact", "zenlesszonezero",
    "wuthering waves", "client-win64-shipping", "forzahorizon5", "witcher3", "baldursgate3", "bg3", "bg3_dx11", "palworld-win64-shipping",
];

pub const BACKGROUND: &[&str] = &[
    "chrome", "msedge", "firefox", "opera", "opera_gx", "brave", "onedrive", "dropbox", "teams", "ms-teams", "epicgameslauncher",
    "steamwebhelper", "eadesktop", "widgets", "widgetservice", "phoneexperiencehost", "searchapp", "searchhost", "yourphone",
    "googledrivefs", "adobecollabsync", "ccxprocess", "creative cloud", "skype", "whatsapp", "telegram", "spotify",
];

/// Programs the user may choose to close while playing: they use memory and open again where they were.
pub const CLOSABLE: &[(&str, &str)] = &[
    ("chrome", "Google Chrome"), ("msedge", "Microsoft Edge"), ("firefox", "Firefox"), ("opera", "Opera"), ("brave", "Brave"), ("vivaldi", "Vivaldi"),
    ("onedrive", "OneDrive"), ("dropbox", "Dropbox"), ("googledrivefs", "Google Drive"), ("spotify", "Spotify"), ("discord", "Discord"),
    ("whatsapp", "WhatsApp"), ("telegram", "Telegram"), ("slack", "Slack"), ("zoom", "Zoom"), ("skype", "Skype"), ("ms-teams", "Microsoft Teams"),
    ("creative cloud", "Adobe Creative Cloud"), ("wallpaper32", "Wallpaper Engine"), ("wallpaper64", "Wallpaper Engine (64)"),
];

/// Where a program can be opened again from. Store apps cannot be started by path.
fn reopenable(path: &str) -> bool {
    !path.to_lowercase().contains("\\windowsapps\\")
}

/// The list for the page: name, whether it is open and how much memory it would free.
pub fn closable() -> Value {
    let procs = native::processes();
    json!(CLOSABLE
        .iter()
        .map(|(id, name)| {
            let pids: Vec<u32> = procs.iter().filter(|(_, f)| stem(f) == *id).map(|(p, _)| *p).collect();
            let store = pids.first().and_then(|p| native::process_path(*p)).is_some_and(|p| !reopenable(&p));
            json!({ "id": id, "name": name, "open": !pids.is_empty(), "store": store })
        })
        .collect::<Vec<_>>())
}

/// Closes the chosen programs and returns what to open again. One that still shows a window after a few
/// seconds is asking something (unsaved work): it is left alone.
fn close_apps(chosen: &[String], game: &str) -> Vec<String> {
    let mut found: Vec<(String, String, Vec<u32>)> = Vec::new();
    for (pid, file) in native::processes() {
        let id = stem(&file);
        if id == game || !chosen.contains(&id) || !CLOSABLE.iter().any(|c| c.0 == id) {
            continue;
        }
        if let Some(entry) = found.iter_mut().find(|f| f.0 == id) {
            entry.2.push(pid);
        } else if let Some(path) = native::process_path(pid).filter(|p| reopenable(p)) {
            found.push((id, path, vec![pid]));
        }
    }
    if found.is_empty() {
        return Vec::new();
    }
    native::close_windows(&found.iter().flat_map(|f| f.2.clone()).collect::<Vec<_>>());
    let until = Instant::now() + Duration::from_secs(5);
    let mut closed = Vec::new();
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let last = Instant::now() >= until;
        let procs = native::processes();
        let windows: HashSet<u32> = native::app_windows().into_iter().map(|w| w.0).collect();
        found.retain(|(id, path, _)| {
            let alive: Vec<u32> = procs.iter().filter(|(_, f)| stem(f) == *id).map(|(p, _)| *p).collect();
            if alive.is_empty() {
                closed.push(path.clone());
                return false;
            }
            if last && !alive.iter().any(|p| windows.contains(p)) {
                // Only its background part is left (next to the clock).
                if alive.iter().filter(|p| native::end_process(**p)).count() > 0 {
                    closed.push(path.clone());
                }
            }
            true
        });
        if last || found.is_empty() {
            return closed;
        }
    }
}

#[derive(Clone)]
pub struct Options {
    pub games: Vec<String>,
    pub priority: bool,
    pub lower_background: bool,
    pub timer: bool,
    pub standby: bool,
    pub plan: bool,
    /// Timer resolution in 100 ns units: 5000 = 0.5 ms, 10000 = 1 ms.
    pub timer_res: u32,
    /// Purge the standby list when free RAM drops under this many MB.
    pub free_mb: u64,
    /// Pause Windows Search, Windows Update, BITS and Delivery Optimization while playing.
    pub services: bool,
    /// Programs to close when a game starts and open again when it ends.
    pub close: Vec<String>,
}

/// Services that read the disk or the network in the background; paused during a game when allowed.
pub const PAUSABLE: &[&str] = &["WSearch", "wuauserv", "BITS", "DoSvc"];

fn sc(args: &[&str]) -> String {
    crate::sys::run(&crate::sys::system32().join("sc.exe"), args, Duration::from_secs(10)).unwrap_or_default()
}

/// Asks each running service of the list to stop and returns the ones that accepted, without waiting.
fn pause_services(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .filter(|name| sc(&["query", name]).contains("RUNNING"))
        .filter(|name| {
            let out = sc(&["stop", name]);
            out.contains("STOP_PENDING") || out.contains("STOPPED")
        })
        .map(|n| n.to_string())
        .collect()
}

/// Same, but waits (up to 10 s) until they have really stopped.
pub fn pause_listed(names: &[&str]) -> Vec<String> {
    let stopped = pause_services(names);
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until && stopped.iter().any(|n| !sc(&["query", n]).contains("STOPPED")) {
        std::thread::sleep(Duration::from_millis(250));
    }
    stopped
}

/// Starts the services again. One that is still stopping (a very short session) refuses to start, so it
/// is given a moment first.
pub fn resume_listed(names: &[String]) {
    let until = Instant::now() + Duration::from_secs(5);
    for name in names {
        while Instant::now() < until && sc(&["query", name]).contains("STOP_PENDING") {
            std::thread::sleep(Duration::from_millis(250));
        }
        sc(&["start", name]);
    }
}

#[derive(Default, Clone)]
struct State {
    running: bool,
    session: Option<Value>,
    purges: u32,
    last_game: Option<String>,
}

/// Called with Some(game name) when a session starts, None when it ends.
pub type Listener = Arc<dyn Fn(Option<String>) + Send + Sync>;

pub struct Boost {
    engine: Engine,
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
    worker: Mutex<Option<JoinHandle<()>>>,
    listener: Listener,
}

fn stem(file: &str) -> String {
    let lower = file.to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

impl Boost {
    pub fn new(engine: Engine, listener: Listener) -> Self {
        Boost { engine, state: Arc::default(), stop: Arc::new(AtomicBool::new(false)), worker: Mutex::new(None), listener }
    }

    pub fn view(&self) -> Value {
        let s = self.state.lock().unwrap();
        json!({ "running": s.running, "session": s.session, "purges": s.purges, "lastGame": s.last_game })
    }

    pub fn running(&self) -> bool {
        self.state.lock().unwrap().running
    }

    /// A plan switch left behind by a crash during a game goes back at the next start.
    pub fn recover(&self) {
        end_plan(&self.engine);
        if let Some(saved) = self.engine.recall("boost-services") {
            resume_listed(&serde_json::from_str::<Vec<String>>(&saved).unwrap_or_default());
            self.engine.remember("boost-services", None);
        }
    }

    pub fn start(&self, options: Options) {
        self.stop();
        self.stop.store(false, Ordering::SeqCst);
        self.state.lock().unwrap().running = true;
        let (engine, state, stop, listener) = (self.engine.clone(), self.state.clone(), self.stop.clone(), self.listener.clone());
        let handle = std::thread::spawn(move || watch(options, engine, state, stop, listener));
        *self.worker.lock().unwrap() = Some(handle);
    }

    /// Stops the watcher and waits until it has put everything back.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.worker.lock().unwrap().take() {
            let _ = handle.join();
        }
        let mut s = self.state.lock().unwrap();
        s.running = false;
        s.session = None;
    }
}

fn begin_plan(engine: &Engine) {
    let Ok(before) = power::active() else { return };
    if engine.is_performance_plan(&before) {
        return;
    }
    let Ok((id, created)) = engine.performance_plan() else { return };
    if let Some(c) = &created {
        engine.remember("performance-plan", Some(c));
    }
    if power::activate(&id).is_ok() {
        engine.remember("boost-plan", Some(&json!({ "before": before, "after": id }).to_string()));
    }
}

fn end_plan(engine: &Engine) {
    let Some(saved) = engine.recall("boost-plan") else { return };
    if let Ok(v) = serde_json::from_str::<Value>(&saved) {
        if power::active().ok().as_deref() == v["after"].as_str() {
            if let Some(before) = v["before"].as_str() {
                let _ = power::activate(before);
            }
        }
    }
    engine.remember("boost-plan", None);
}

/// The game to boost: the program in front, when it is one. Launchers and tools that share a game's
/// file name (every Java program is "javaw") only count while they are in front, and the real game takes
/// over as soon as it is.
fn game_in_front<'a>(procs: &'a [(u32, String)], games: &HashSet<String>, front: Option<u32>) -> Option<&'a (u32, String)> {
    procs.iter().find(|(pid, file)| Some(*pid) == front && games.contains(&stem(file)))
}

struct Session {
    pid: u32,
    /// Priority the game had before we raised it.
    priority: Option<u32>,
    timer: bool,
    last_purge: Option<Instant>,
    paused: Vec<String>,
    /// Programs to open again.
    closed: Vec<String>,
}

fn watch(options: Options, engine: Engine, state: Arc<Mutex<State>>, stop: Arc<AtomicBool>, listener: Listener) {
    let games: HashSet<String> = KNOWN_GAMES.iter().map(|g| g.to_string()).chain(options.games.iter().map(|g| stem(g))).collect();
    let background: HashSet<&str> = BACKGROUND.iter().copied().collect();
    // pid -> priority it had before we lowered it
    let mut lowered: HashMap<u32, u32> = HashMap::new();
    let mut session: Option<Session> = None;

    let lower = |procs: &[(u32, String)], lowered: &mut HashMap<u32, u32>| {
        for (pid, file) in procs {
            if lowered.contains_key(pid) || !background.contains(stem(file).as_str()) {
                continue;
            }
            if native::priority(*pid) == Some(PRIORITY_NORMAL) && native::set_priority(*pid, PRIORITY_BELOW_NORMAL) {
                lowered.insert(*pid, PRIORITY_NORMAL);
            }
        }
    };
    let end = |session: &mut Option<Session>, lowered: &mut HashMap<u32, u32>| {
        for (pid, before) in lowered.drain() {
            if native::priority(pid) == Some(PRIORITY_BELOW_NORMAL) {
                native::set_priority(pid, before);
            }
        }
        if let Some(s) = session.take() {
            if let Some(before) = s.priority {
                if native::priority(s.pid) == Some(PRIORITY_ABOVE_NORMAL) {
                    native::set_priority(s.pid, before);
                }
            }
            if s.timer {
                native::timer(options.timer_res, false);
            }
            resume_listed(&s.paused);
            for path in &s.closed {
                native::open_as_user(path);
            }
            if !s.paused.is_empty() {
                engine.remember("boost-services", None);
            }
            if options.plan {
                end_plan(&engine);
            }
            state.lock().unwrap().session = None;
            listener(None);
        }
    };

    while !stop.load(Ordering::SeqCst) {
        let procs = native::processes();
        let game = game_in_front(&procs, &games, native::foreground_pid());
        let mut closed = false;
        match &mut session {
            None => {
                if let Some((pid, file)) = game {
                    let name = file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")).unwrap_or(file).to_string();
                    let raised = options.priority && native::priority(*pid) == Some(PRIORITY_NORMAL) && native::set_priority(*pid, PRIORITY_ABOVE_NORMAL);
                    if options.lower_background {
                        lower(&procs, &mut lowered);
                    }
                    let timer = options.timer.then(|| native::timer(options.timer_res, true));
                    let paused = if options.services { pause_services(PAUSABLE) } else { Vec::new() };
                    if !paused.is_empty() {
                        engine.remember("boost-services", Some(&json!(paused).to_string()));
                    }
                    if options.plan {
                        begin_plan(&engine);
                    }
                    let closed = if options.close.is_empty() { Vec::new() } else { close_apps(&options.close, &stem(file)) };
                    {
                        let mut s = state.lock().unwrap();
                        s.session = Some(json!({ "game": name, "since": crate::store::now_iso(), "lowered": lowered.len(), "timer": timer, "closed": closed.len() }));
                        s.last_game = Some(name.clone());
                        s.purges = 0;
                    }
                    listener(Some(name));
                    session = Some(Session { pid: *pid, priority: raised.then_some(PRIORITY_NORMAL), timer: timer.is_some(), last_purge: None, paused, closed });
                }
            }
            Some(s) => {
                if !procs.iter().any(|(pid, _)| *pid == s.pid) || game.is_some_and(|(pid, _)| *pid != s.pid) {
                    closed = true;
                } else {
                    if options.lower_background {
                        lower(&procs, &mut lowered);
                    }
                    let due = s.last_purge.is_none_or(|t| t.elapsed() >= Duration::from_secs(45));
                    if options.standby && due {
                        if let Some([free, standby, _]) = native::memory_lists() {
                            if standby >= 1 << 30 && free < options.free_mb << 20 {
                                native::purge_standby();
                                s.last_purge = Some(Instant::now());
                                state.lock().unwrap().purges += 1;
                            }
                        }
                    }
                }
            }
        }
        if closed {
            end(&mut session, &mut lowered);
        }
        // Sleep 3 s in small steps so a stop is quick.
        for _ in 0..30 {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    end(&mut session, &mut lowered);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_game_in_front_is_boosted() {
        let games: HashSet<String> = ["javaw".to_string()].into();
        let procs = vec![(1, "javaw.exe".to_string()), (2, "javaw.exe".to_string()), (3, "chrome.exe".to_string())];
        assert_eq!(game_in_front(&procs, &games, Some(2)).map(|g| g.0), Some(2));
        assert!(game_in_front(&procs, &games, Some(3)).is_none());
        assert!(game_in_front(&procs, &games, None).is_none());
    }

    #[test]
    fn only_listed_programs_can_be_closed() {
        assert!(!CLOSABLE.iter().any(|c| KNOWN_GAMES.contains(&c.0) || matches!(c.0, "explorer" | "steam" | "javaw")));
        assert!(!reopenable("C:\\Program Files\\WindowsApps\\Spotify\\Spotify.exe") && reopenable("C:\\Users\\x\\Spotify.exe"));
        assert!(close_apps(&["notepad".into(), "explorer".into()], "cs2").is_empty());
        assert_eq!(closable().as_array().unwrap().len(), CLOSABLE.len());
    }
}

//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Galactic Mode: one button that puts the game, the graphics card, the processor and Windows at the
//! level the user chooses. It only combines pieces that exist on their own elsewhere in the app, so
//! each one is explained, saved and restorable, and undoing the mode undoes exactly what it did.

use crate::{catalog, gameconfig, profiles};
use serde_json::{json, Value};

pub const MEMORY: &str = "galactic";

/// Optimizations of a level for this PC, in catalog order.
pub fn windows(level: usize, laptop: bool, cpu: &str) -> Vec<&'static str> {
    let (profile, extra): (&str, &[&str]) = match level {
        0 => ("imagen", &[]),
        1 => ("competitivo", &["sticky-keys-off", "vrr-windowed", "ads-off", "setup-nags-off", "disk-sleep-off", "nv-shader-cache", "nv-low-latency", "nv-threaded"]),
        _ => ("galactico", &[]),
    };
    let chosen = profiles::find(profile).map(|p| p.tweaks).unwrap_or(&[]);
    catalog::tweaks()
        .iter()
        .map(|t| t.id)
        .filter(|id| chosen.contains(id) || extra.contains(id))
        .filter(|id| !(*id == "power-plan" && catalog::needs_balanced_plan(cpu)))
        // On a laptop the graphics card would stay hot and loud all day, also without playing.
        .filter(|id| !(laptop && *id == "nv-power-max"))
        .collect()
}

/// Processor mode of a level. Thin laptops lose speed when they overheat, so they stay one step below.
pub fn processor(level: usize, laptop: bool) -> &'static str {
    if level == 0 || (laptop && level == 1) { "equilibrado" } else { "rapido" }
}

/// Does this optimization belong with the graphics card in the plan?
pub fn is_graphics(id: &str) -> bool {
    id.starts_with("nv-") || matches!(id, "windowed-flip" | "vrr-windowed" | "transparency-off" | "game-dvr")
}

fn exe_label(exe: &str) -> String {
    exe.to_lowercase().trim_end_matches(".exe").to_string()
}

/// Last measurement before the mode was turned on and last one after, of the same game.
/// `runs` come newest first; `exes` limits the search to one game when the mode was made for one.
pub fn before_after(runs: &[Value], at: &str, exes: &[String]) -> (Value, Value) {
    let wanted: Vec<String> = exes.iter().map(|e| exe_label(e)).collect();
    let name = |r: &Value| r["game"].as_str().unwrap_or("").to_lowercase();
    let fits = |r: &&Value| wanted.is_empty() || wanted.contains(&name(r));
    let created = |r: &Value| r["created"].as_str().unwrap_or("").to_string();
    let after = runs.iter().filter(fits).find(|r| created(r).as_str() > at);
    let before = runs.iter().filter(fits).filter(|r| created(r).as_str() <= at && r["label"] != "on").find(|r| after.is_none_or(|a| name(a) == name(r)));
    (before.cloned().unwrap_or(Value::Null), after.cloned().unwrap_or(Value::Null))
}

/// `prior` holds the values the game had before this program touched its file, if it did.
/// The plan as the page draws it: groups with "what it is now → what it will be" and why.
pub fn groups(game: Option<&gameconfig::Game>, level: usize, laptop: bool, cpu: &str, prior: &Value, state: impl Fn(&str) -> String) -> Vec<Value> {
    let mut out = Vec::new();
    if let Some(g) = game {
        match gameconfig::plan_from(g, level, prior) {
            Ok(items) => out.push(json!({ "id": "game", "name": g.name, "items": items })),
            Err(error) => out.push(json!({ "id": "game", "name": g.name, "items": [], "error": error })),
        }
    }
    let all = catalog::tweaks();
    let ids = windows(level, laptop, cpu);
    let rows = |graphics: bool| -> Vec<Value> {
        ids.iter()
            .filter(|id| is_graphics(id) == graphics)
            .filter_map(|id| {
                let now = state(id);
                let t = all.iter().find(|t| t.id == *id)?;
                // What this PC does not have is not part of its plan.
                (now != "unsupported").then(|| json!({ "id": id, "es": t.es[0], "en": t.en[0], "why": [t.es[1], t.en[1]], "done": now != "off" }))
            })
            .collect()
    };
    out.push(json!({ "id": "gpu", "items": rows(true) }));
    out.push(json!({ "id": "cpu", "mode": processor(level, laptop), "items": [] }));
    out.push(json!({ "id": "windows", "items": rows(false) }));
    out.push(json!({ "id": "play", "items": [] }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_grow_and_stay_safe() {
        let sizes: Vec<usize> = (0..3).map(|l| windows(l, false, "x").len()).collect();
        assert!(sizes[0] < sizes[1] && sizes[1] < sizes[2], "{sizes:?}");
        for level in 0..3 {
            for id in windows(level, false, "x") {
                assert!(crate::codes::allowed(id), "{id}");
            }
        }
    }

    #[test]
    fn special_processors_and_laptops() {
        assert!(!windows(2, false, "AMD Ryzen 9 7950X3D").contains(&"power-plan"));
        assert!(!windows(2, true, "x").contains(&"nv-power-max"));
        assert_eq!((processor(2, false), processor(1, true), processor(0, false)), ("rapido", "equilibrado", "equilibrado"));
    }

    #[test]
    fn compares_the_same_game() {
        let run = |created: &str, game: &str, label: &str, avg: f64| json!({ "created": created, "game": game, "label": label, "stats": { "avg": avg } });
        let runs = vec![
            run("2026-12-05", "cs2", "manual", 200.0),
            run("2026-12-03", "javaw", "on", 90.0),
            run("2026-12-02", "cs2", "manual", 120.0),
            run("2026-12-01", "javaw", "manual", 60.0),
        ];
        let (b, a) = before_after(&runs, "2026-12-04", &[]);
        assert_eq!((b["stats"]["avg"].as_f64(), a["stats"]["avg"].as_f64()), (Some(120.0), Some(200.0)));
        let (b, a) = before_after(&runs, "2026-12-04", &["javaw.exe".into()]);
        assert_eq!((b["stats"]["avg"].as_f64(), a.is_null()), (Some(60.0), true));
    }
}

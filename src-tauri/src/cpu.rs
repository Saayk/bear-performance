//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! How hard Windows drives the processor: turbo, energy preference, cooling and top speed. They are
//! settings of the active power plan (some hidden from the Control Panel), written by the engine so
//! the previous values always come back. No voltages and no multipliers: nothing here can hurt a chip.

use crate::engine::Engine;
use crate::sys::{power, Res};
use serde_json::{json, Value};

pub const CHANGE: &str = "cpu:mode";

const PROCESSOR: &str = "54533251-82be-4824-96c1-47b60b740d00";
const BOOST: &str = "be337238-0d82-4146-a960-4f3749d470c7";
/// Energy preference: 0 = all speed, 100 = all saving. The second one is for the efficient cores of hybrid chips.
const PREFERENCE: [&str; 2] = ["36687f9e-e3a5-4dbf-b1dc-15eb381c6863", "36687f9e-e3a5-4dbf-b1dc-15eb381c6864"];
const COOLING: &str = "94d3a615-a899-4ac5-ae2b-e4d8f634367f";
const TOP_SPEED: [&str; 2] = ["bc5038f7-23e0-4960-96da-33abaf5935ec", "bc5038f7-23e0-4960-96da-33abaf5935ed"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    /// 0 off, 1 normal, 2 aggressive.
    pub boost: u64,
    /// 0 (speed) to 100 (saving).
    pub saving: u64,
    /// Fan first (1) or slow down first (0).
    pub cooling: u64,
    /// Highest speed allowed, in percent.
    pub top: u64,
}

pub const MODES: &[(&str, Tune)] = &[
    ("rapido", Tune { boost: 2, saving: 0, cooling: 1, top: 100 }),
    ("equilibrado", Tune { boost: 1, saving: 25, cooling: 1, top: 100 }),
    ("fresco", Tune { boost: 0, saving: 50, cooling: 1, top: 100 }),
];

impl Tune {
    /// Anything outside these limits would leave Windows crawling.
    pub fn clamped(self) -> Tune {
        Tune { boost: self.boost.min(2), saving: self.saving.min(100), cooling: self.cooling.min(1), top: self.top.clamp(50, 100) }
    }

    pub fn ops(self) -> Vec<Value> {
        let t = self.clamped();
        let set = |setting: &str, value: u64| json!({ "kind": "powerSetting", "sub": PROCESSOR, "setting": setting, "ac": value, "dc": value });
        vec![
            set(BOOST, t.boost),
            set(PREFERENCE[0], t.saving),
            set(PREFERENCE[1], t.saving),
            set(COOLING, t.cooling),
            set(TOP_SPEED[0], t.top),
            set(TOP_SPEED[1], t.top),
        ]
    }
}

pub fn mode(id: &str) -> Option<Tune> {
    MODES.iter().find(|m| m.0 == id).map(|m| m.1)
}

/// Puts a mode (or a hand-made tune) in place of the previous one.
pub fn apply(engine: &Engine, name: &str, tune: Tune) -> Res<()> {
    // The values under ours must be Windows' own, or undoing twice would never get there.
    engine.restore(CHANGE)?;
    engine.apply_custom(CHANGE, &tune.ops(), "none")?;
    engine.remember("cpu-mode", Some(name));
    Ok(())
}

pub fn restore(engine: &Engine) -> Res<()> {
    engine.restore(CHANGE)?;
    engine.remember("cpu-mode", None);
    Ok(())
}

/// Values in force now (plugged in), which mode is on and what the page needs to draw.
pub fn status(engine: &Engine) -> Value {
    let scheme = power::active().unwrap_or_default();
    let read = |setting: &'static str| {
        let scheme = scheme.clone();
        move || power::get_setting(&scheme, PROCESSOR, setting).map(|(ac, _)| ac)
    };
    let (boost, saving, cooling, top) = std::thread::scope(|s| {
        let h = [s.spawn(read(BOOST)), s.spawn(read(PREFERENCE[0])), s.spawn(read(COOLING)), s.spawn(read(TOP_SPEED[0]))];
        let mut v = h.into_iter().map(|h| h.join().ok().flatten());
        (v.next().flatten(), v.next().flatten(), v.next().flatten(), v.next().flatten())
    });
    let applied = engine.is_applied(CHANGE);
    let model = crate::monitor::cpu_model();
    json!({
        "model": model,
        "threads": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        "laptop": crate::native::has_battery(),
        "now": { "boost": boost, "saving": saving, "cooling": cooling, "top": top },
        "applied": applied,
        "mode": if applied { engine.recall("cpu-mode") } else { None },
        "modes": MODES.iter().map(|(id, t)| json!({ "id": id, "boost": t.boost, "saving": t.saving, "cooling": t.cooling, "top": t.top })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hand_made_tune_cannot_cripple_the_pc() {
        let t = Tune { boost: 9, saving: 900, cooling: 7, top: 3 }.clamped();
        assert_eq!(t, Tune { boost: 2, saving: 100, cooling: 1, top: 50 });
    }

    #[test]
    fn only_the_cool_mode_turns_turbo_off() {
        assert!(MODES.iter().all(|(id, t)| (t.boost == 0) == (*id == "fresco") && t.top == 100));
        assert!(mode("rapido").is_some() && mode("nada").is_none());
    }

    /// Read-only: Windows hides these settings from `powercfg /q`, so this proves they can be read.
    #[test]
    fn hidden_settings_can_be_read() {
        let scheme = power::active().unwrap();
        let (ac, _) = power::get_setting(&scheme, PROCESSOR, TOP_SPEED[0]).expect("top speed");
        assert!(ac <= 100);
        let (boost, _) = power::get_setting(&scheme, PROCESSOR, BOOST).expect("boost");
        assert!(boost <= 6);
    }
}

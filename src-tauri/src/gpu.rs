//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Graphics card tuning with a safety net: every change is on trial for a few seconds and goes back by
//! itself unless the user says it looks fine. The card forgets it when the PC restarts, so even a hang
//! ends at factory values. Kept settings are put back at start only if Windows has not crashed since.

use crate::engine::Engine;
use crate::nvidia;
use crate::sys::{self, Res};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const TRIAL: Duration = Duration::from_secs(20);
const SAVED: &str = "gpu-tune";
const TRYING: &str = "gpu-trying";
const UNSTABLE: &str = "gpu-unstable";

/// Starting points most cards of the last ten years hold: core MHz, memory MHz, power %.
pub const PRESETS: &[(&str, i32, i32, u32)] = &[("suave", 50, 200, 100), ("medio", 100, 500, 100), ("fresca", 0, 0, 80)];

static TURN: AtomicU64 = AtomicU64::new(0);
static PENDING: Mutex<Option<(u64, Instant, Value)>> = Mutex::new(None);

fn saved(engine: &Engine) -> Option<Value> {
    engine.recall(SAVED).and_then(|t| serde_json::from_str(&t).ok())
}

fn number(v: &Value, key: &str, or: i64) -> i64 {
    v[key].as_i64().unwrap_or(or)
}

/// The kept settings, or factory ones when there are none.
fn go_back(engine: &Engine) {
    match saved(engine) {
        Some(v) if nvidia::tune(number(&v, "core", 0) as i32, number(&v, "vram", 0) as i32, number(&v, "power", 100) as u32).is_ok() => {}
        _ => nvidia::reset(),
    }
    engine.remember(TRYING, None);
}

/// Puts the values on the card and starts the countdown.
pub fn attempt(engine: &Engine, core: i32, vram: i32, power: u32) -> Res<Value> {
    // Written first: if the whole PC hangs, the next start knows why.
    engine.remember(TRYING, Some("1"));
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    if let Err(error) = nvidia::tune(core, vram, power) {
        *PENDING.lock().unwrap() = None;
        engine.remember(TRYING, None);
        return Err(error);
    }
    *PENDING.lock().unwrap() = Some((turn, Instant::now(), json!({ "core": core, "vram": vram, "power": power })));
    let engine = engine.clone();
    std::thread::spawn(move || {
        std::thread::sleep(TRIAL);
        if take(Some(turn)).is_some() {
            go_back(&engine);
        }
    });
    Ok(json!({ "seconds": TRIAL.as_secs() }))
}

/// Ends the trial (only this one, when a turn is given).
fn take(turn: Option<u64>) -> Option<Value> {
    let mut pending = PENDING.lock().unwrap();
    if pending.as_ref().is_some_and(|p| turn.is_none_or(|t| t == p.0)) {
        return pending.take().map(|p| p.2);
    }
    None
}

/// "It looks fine": keeps what is on trial.
pub fn keep(engine: &Engine, at_start: bool) -> Res<()> {
    let mut values = take(None).ok_or("gpu-trial-over")?;
    values["start"] = json!(at_start);
    values["at"] = json!(crate::store::now_iso());
    engine.remember(SAVED, Some(&values.to_string()));
    engine.remember(TRYING, None);
    engine.remember(UNSTABLE, None);
    Ok(())
}

pub fn cancel(engine: &Engine) {
    if take(None).is_some() {
        go_back(engine);
    }
}

/// Factory values, now and at every start.
pub fn factory(engine: &Engine) {
    take(None);
    for name in [SAVED, TRYING, UNSTABLE] {
        engine.remember(name, None);
    }
    nvidia::reset();
}

/// Did Windows die or the graphics driver restart after `since`? Unknown counts as yes.
fn crashed_since(since: &str) -> bool {
    let script = format!(
        "$t = [datetime]::Parse({}, $null, 'RoundtripKind').ToLocalTime(); \
         $n = @(Get-WinEvent -FilterHashtable @{{ LogName='System'; ProviderName='Microsoft-Windows-Kernel-Power'; Id=41; StartTime=$t }} -MaxEvents 1 -ErrorAction SilentlyContinue).Count \
            + @(Get-WinEvent -FilterHashtable @{{ LogName='System'; ProviderName='Display'; Id=4101; StartTime=$t }} -MaxEvents 1 -ErrorAction SilentlyContinue).Count; \
         ConvertTo-Json ($n -gt 0)",
        sys::quote(since)
    );
    sys::ps(&script, 40).map(|v| v != false).unwrap_or(true)
}

/// At start: puts kept settings back when they are safe. True if they were set aside as unstable.
pub fn at_start(engine: &Engine) -> bool {
    if engine.recall(TRYING).is_some() {
        go_back(engine);
    }
    let Some(v) = saved(engine).filter(|v| v["start"] == true) else { return false };
    if crashed_since(v["at"].as_str().unwrap_or("")) {
        nvidia::reset();
        engine.remember(SAVED, None);
        engine.remember(UNSTABLE, Some(&v.to_string()));
        return true;
    }
    let _ = nvidia::tune(number(&v, "core", 0) as i32, number(&v, "vram", 0) as i32, number(&v, "power", 100) as u32);
    false
}

pub fn status(engine: &Engine) -> Value {
    let trial = PENDING.lock().unwrap().as_ref().map(|(_, at, v)| json!({ "left": TRIAL.saturating_sub(at.elapsed()).as_secs(), "values": v }));
    json!({
        "nvidia": nvidia::status(),
        "presets": PRESETS.iter().map(|(id, core, vram, power)| json!({ "id": id, "core": core, "vram": vram, "power": power })).collect::<Vec<_>>(),
        "saved": saved(engine), "trial": trial,
        "unstable": engine.recall(UNSTABLE).and_then(|t| serde_json::from_str::<Value>(&t).ok()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_stay_inside_the_limits() {
        for (id, core, vram, power) in PRESETS {
            assert!((0..=nvidia::MAX_CORE).contains(core) && (0..=nvidia::MAX_VRAM).contains(vram) && (60..=100).contains(power), "{id}");
        }
    }

    #[test]
    fn a_trial_ends_once_and_only_by_its_own_turn() {
        *PENDING.lock().unwrap() = Some((7, Instant::now(), json!({ "core": 50 })));
        assert!(take(Some(6)).is_none());
        assert_eq!(take(Some(7)).unwrap()["core"], 50);
        assert!(take(None).is_none());
    }

    /// Read-only: reads the event log.
    #[test]
    fn the_crash_check_answers() {
        assert!(!crashed_since(&crate::store::now_iso()));
        assert!(crashed_since("nonsense"));
    }
}

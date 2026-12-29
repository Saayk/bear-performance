//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! The optimization engine (port of tweaks.cjs): expands a tweak into concrete operations for this
//! PC, saves what each one replaces, applies it, checks Windows took it, and can put every value
//! back exactly as it was. Rows in `tweak_changes` keep the Electron format: [{ op, prior, result }].

use crate::catalog::{self, Tweak};
use crate::store::Db;
use crate::{gameconfig, native, nvidia};
use crate::sys::{self, number_of, power, reg, Res, PLAN_BALANCED, PLAN_HIGH, PLAN_ULTIMATE};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

const SERVICES: &str = "HKLM\\SYSTEM\\CurrentControlSet\\Services\\";
const INTERFACES: &str = "HKLM\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces";
const NET_CLASS: &str = "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e972-e325-11ce-bfc1-08002be10318}";
const DISPLAY_CLASS: &str = "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";
const DX_KEY: &str = "HKCU\\Software\\Microsoft\\DirectX\\UserGpuPreferences";
const DX_NAME: &str = "DirectXUserGlobalSettings";
/// Power-saving values a network driver may expose (REG_SZ "0" = off). Only ones the driver has are changed.
const NIC_POWER: &[&str] = &["*EEE", "EEELinkAdvertisement", "EnableGreenEthernet", "GreenEthernet", "PowerSavingMode", "EnablePowerManagement", "ULPMode", "AdvancedEEE"];
/// PnPCapabilities 24 = "do not let Windows turn this device off to save power" (KB2740020).
const NIC_PNP: u32 = 24;

fn reboot_rank(r: &str) -> u8 {
    match r {
        "relogin" => 1,
        "restart" => 2,
        _ => 0,
    }
}

/// Sets one "Key=Value;" flag inside a DirectX settings string, keeping every other flag.
pub fn merge_flag(current: &str, flag: &str, value: &str) -> String {
    let mut parts: Vec<String> = current
        .split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty() && !p.split('=').next().unwrap_or("").eq_ignore_ascii_case(flag))
        .map(String::from)
        .collect();
    parts.push(format!("{flag}={value}"));
    parts.join(";") + ";"
}

fn class_instances(key: &str) -> Vec<String> {
    reg::subkeys(key).into_iter().filter(|s| s.len() == 4 && s.chars().all(|c| c.is_ascii_digit())).map(|s| format!("{key}\\{s}")).collect()
}

fn same_value(now: &Value, want: &Value) -> bool {
    match want {
        Value::Number(_) => number_of(now) == number_of(want),
        _ => text(now) == text(want),
    }
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn s<'a>(op: &'a Value, field: &str) -> &'a str {
    op[field].as_str().unwrap_or("")
}

/// The battery-side value a power setting is written with: on a laptop ("acOnly") the value that
/// was already there is kept, so only the plugged-in side changes.
pub fn wanted_dc(op: &Value, prior_dc: Option<u64>) -> u64 {
    if op["acOnly"].as_bool() == Some(true) {
        prior_dc.unwrap_or_else(|| op["dc"].as_u64().unwrap_or(0))
    } else {
        op["dc"].as_u64().unwrap_or(0)
    }
}

/// Does a power setting read back as the operation wants it?
pub fn setting_matches(op: &Value, now_ac: u64, now_dc: u64) -> bool {
    op["ac"].as_u64() == Some(now_ac) && (op["acOnly"].as_bool() == Some(true) || op["dc"].as_u64() == Some(now_dc))
}

fn setting_id(op: &Value) -> u32 {
    op["id"].as_u64().unwrap_or(0) as u32
}

fn reg_op(key: &str, name: &str, kind: &str, value: Value) -> Value {
    json!({ "kind": "reg", "key": key, "name": name, "type": kind, "value": value })
}

pub struct Change {
    pub id: String,
    pub applied_at: String,
    pub ops: Vec<Value>,
    pub reboot: String,
}

#[derive(Clone)]
pub struct Engine {
    db: Db,
    /// One engine operation at a time (the JS version chained a promise queue).
    turn: Arc<Mutex<()>>,
}

impl Engine {
    pub fn new(db: Db) -> Self {
        {
            let c = db.lock().unwrap();
            c.execute_batch(
                "CREATE TABLE IF NOT EXISTS tweak_changes (id TEXT PRIMARY KEY, applied_at TEXT NOT NULL, ops TEXT NOT NULL, reboot TEXT NOT NULL DEFAULT 'none');
                 CREATE TABLE IF NOT EXISTS engine_memory (name TEXT PRIMARY KEY, value TEXT NOT NULL);",
            )
            .expect("engine tables");
        }
        Engine { db, turn: Arc::new(Mutex::new(())) }
    }

    pub fn remember(&self, name: &str, value: Option<&str>) {
        let c = self.db.lock().unwrap();
        let _ = match value {
            None => c.execute("DELETE FROM engine_memory WHERE name = ?1", params![name]),
            Some(v) => c.execute("INSERT OR REPLACE INTO engine_memory VALUES (?1, ?2)", params![name, v]),
        };
    }

    pub fn recall(&self, name: &str) -> Option<String> {
        let c = self.db.lock().unwrap();
        c.query_row("SELECT value FROM engine_memory WHERE name = ?1", params![name], |r| r.get(0)).optional().ok().flatten()
    }

    pub fn changes(&self) -> Vec<Change> {
        let c = self.db.lock().unwrap();
        let mut stmt = c.prepare("SELECT id, applied_at, ops, reboot FROM tweak_changes ORDER BY rowid DESC").unwrap();
        stmt.query_map([], |r| {
            let ops: String = r.get(2)?;
            Ok(Change { id: r.get(0)?, applied_at: r.get(1)?, ops: serde_json::from_str(&ops).unwrap_or_default(), reboot: r.get(3)? })
        })
        .unwrap()
        .flatten()
        .collect()
    }

    pub fn is_applied(&self, id: &str) -> bool {
        self.changes().iter().any(|c| c.id == id)
    }

    /// Concrete operations for this PC (missing services and offline interfaces are skipped).
    pub fn expand(&self, ops: &[Value]) -> Vec<Value> {
        let mut out = Vec::new();
        for op in ops {
            match s(op, "kind") {
                "service" => {
                    let key = format!("{SERVICES}{}", s(op, "name"));
                    if reg::exists(&key, "Start") {
                        out.push(reg_op(&key, "Start", "dword", op["start"].clone()));
                    }
                }
                "tcpInterfaces" => {
                    for sub in reg::subkeys(INTERFACES) {
                        let key = format!("{INTERFACES}\\{sub}");
                        let live = reg::values(&key).iter().any(|v| {
                            (v.name == "DhcpIPAddress" || v.name == "IPAddress") && looks_like_ipv4(&v.data) && !v.data.starts_with("0.0.0.0")
                        });
                        if live {
                            out.push(reg_op(&key, "TcpAckFrequency", "dword", json!(1)));
                            out.push(reg_op(&key, "TCPNoDelay", "dword", json!(1)));
                        }
                    }
                }
                "dxFlag" => {
                    let now = reg::get(DX_KEY, DX_NAME).unwrap_or(json!({ "exists": false }));
                    let current = if now["exists"].as_bool() == Some(true) { text(&now["value"]) } else { String::new() };
                    out.push(reg_op(DX_KEY, DX_NAME, "sz", json!(merge_flag(&current, s(op, "flag"), s(op, "value")))));
                }
                // The game's own graphics entry, keeping any flag the user set there (Auto HDR…).
                "gameGpu" => {
                    let path = s(op, "path");
                    let now = reg::get(DX_KEY, path).unwrap_or(json!({ "exists": false }));
                    let current = if now["exists"].as_bool() == Some(true) { text(&now["value"]) } else { String::new() };
                    let value = merge_flag(&merge_flag(&current, "GpuPreference", "2"), "SwapEffectUpgradeEnable", "1");
                    out.push(reg_op(DX_KEY, path, "sz", json!(value)));
                }
                "nic" => {
                    for key in class_instances(NET_CLASS) {
                        let values = reg::values(&key);
                        let has = |n: &str| values.iter().find(|v| v.name.eq_ignore_ascii_case(n));
                        // Physical Ethernet (6) or Wi-Fi (71) only: virtual, VPN and Bluetooth adapters are left alone.
                        let if_type = has("*IfType").and_then(|v| number_of(&json!(v.data))).unwrap_or(0.0) as u32;
                        if ![6, 71].contains(&if_type) || has("NetCfgInstanceId").is_none() || has("*PhysicalMediaType").is_none() {
                            continue;
                        }
                        for name in NIC_POWER {
                            if let Some(v) = has(name) {
                                if v.reg_type == "REG_SZ" {
                                    out.push(reg_op(&key, &v.name, "sz", json!("0")));
                                }
                            }
                        }
                        out.push(reg_op(&key, "PnPCapabilities", "dword", json!(NIC_PNP)));
                    }
                }
                "displayValue" => {
                    for key in class_instances(DISPLAY_CLASS) {
                        if reg::exists(&key, s(op, "name")) {
                            out.push(reg_op(&key, s(op, "name"), "dword", op["value"].clone()));
                        }
                    }
                }
                "powerSetting" => {
                    let mut op = op.clone();
                    if native::has_battery() {
                        op["acOnly"] = json!(true);
                    }
                    out.push(op);
                }
                // NVIDIA driver settings, only where that driver is installed and knows the setting.
                "nvdrs" => {
                    if nvidia::setting(setting_id(op)).is_ok() {
                        out.push(op.clone());
                    }
                }
                _ => out.push(op.clone()),
            }
        }
        out
    }

    pub fn is_performance_plan(&self, id: &str) -> bool {
        id == PLAN_HIGH || id == PLAN_ULTIMATE || self.recall("performance-plan").as_deref() == Some(id)
    }

    /// Current state of one concrete operation (what a restore would write back).
    fn read(&self, op: &Value) -> Res<Value> {
        match s(op, "kind") {
            "reg" => reg::get(s(op, "key"), s(op, "name")),
            "plan" => Ok(json!({ "active": power::active()? })),
            "powerSetting" => {
                let scheme = match op["scheme"].as_str() {
                    Some(sc) => sc.to_string(),
                    None => power::active()?,
                };
                let value = power::get_setting(&scheme, s(op, "sub"), s(op, "setting")).map(|(ac, dc)| json!({ "ac": ac, "dc": dc }));
                Ok(json!({ "scheme": scheme, "value": value }))
            }
            "dns" => {
                // A NameServer value means DNS typed in by hand; empty means it comes from DHCP.
                let key = format!("{INTERFACES}\\{{{}}}", s(op, "guid").trim_matches(|c| c == '{' || c == '}'));
                let saved = reg::get(&key, "NameServer")?;
                let servers: Vec<String> = if saved["exists"].as_bool() == Some(true) {
                    text(&saved["value"]).split([' ', ',']).filter(|x| !x.is_empty()).map(String::from).collect()
                } else {
                    Vec::new()
                };
                Ok(json!({ "servers": servers }))
            }
            "file" => gameconfig::current(op),
            "nvdrs" => nvidia::setting(setting_id(op)),
            _ => Err("unknown-op".into()),
        }
    }

    fn matches(&self, op: &Value) -> Res<bool> {
        match s(op, "kind") {
            "reg" => {
                let now = reg::get(s(op, "key"), s(op, "name"))?;
                let exists = now["exists"].as_bool() == Some(true);
                Ok(if op["value"].is_null() { !exists } else { exists && same_value(&now["value"], &op["value"]) })
            }
            "plan" => Ok(self.is_performance_plan(&power::active()?)),
            "powerSetting" => {
                let now = self.read(op)?;
                let v = &now["value"];
                Ok(!v.is_null() && setting_matches(op, v["ac"].as_u64().unwrap_or(u64::MAX), v["dc"].as_u64().unwrap_or(u64::MAX)))
            }
            "dns" => {
                let now = self.read(op)?;
                Ok(now["servers"] == op["servers"])
            }
            "file" => gameconfig::matches(op),
            "nvdrs" => Ok(self.read(op)?["value"] == op["value"]),
            _ => Ok(false),
        }
    }

    /// Sets (or, with no servers, hands back to the router) the IPv4 DNS of one adapter. The adapter is
    /// found by its GUID: its index changes when it is unplugged or the driver is reinstalled, and the
    /// old index may belong to another adapter by then. IPv6 DNS is never touched.
    fn set_dns(guid: &str, servers: &[String]) -> Res<()> {
        sys::ps(&dns_script(guid, servers), 60).map(|_| ())
    }

    /// The best performance plan on this PC, created from the hidden built-in ones when missing.
    /// Returns (id, created).
    pub fn performance_plan(&self) -> Res<(String, Option<String>)> {
        let listed: Vec<String> = power::plans()?.into_iter().map(|p| p.id).collect();
        if let Some(known) = self.recall("performance-plan") {
            if listed.contains(&known) {
                return Ok((known, None));
            }
        }
        // Ultimate Performance is meant for workstations and is not offered on battery PCs (it also
        // runs hot and drains the battery): laptops get High performance, desktops Ultimate.
        let order = if native::has_battery() { [PLAN_HIGH, PLAN_ULTIMATE] } else { [PLAN_ULTIMATE, PLAN_HIGH] };
        if let Some(plan) = order.iter().find(|plan| listed.iter().any(|p| p == *plan)) {
            return Ok((plan.to_string(), None));
        }
        for plan in order {
            if let Some(id) = power::duplicate(plan) {
                return Ok((id.clone(), Some(id)));
            }
        }
        Err("no-performance-plan".into())
    }

    fn write(&self, op: &Value, prior: &Value) -> Res<Value> {
        match s(op, "kind") {
            "reg" => {
                if op["value"].is_null() {
                    reg::remove(s(op, "key"), s(op, "name"))?;
                } else {
                    reg::set(s(op, "key"), s(op, "name"), s(op, "type"), &op["value"])?;
                }
                Ok(json!({}))
            }
            "plan" => {
                let (id, created) = self.performance_plan()?;
                if let Some(c) = &created {
                    self.remember("performance-plan", Some(c));
                }
                power::activate(&id)?;
                Ok(json!({ "after": id, "created": created }))
            }
            "powerSetting" => {
                if prior["value"].is_null() {
                    return Ok(json!({ "skipped": true }));
                }
                let scheme = s(prior, "scheme");
                let dc = wanted_dc(op, prior["value"]["dc"].as_u64());
                power::set_setting(scheme, s(op, "sub"), s(op, "setting"), op["ac"].as_u64().unwrap_or(0), dc)?;
                Ok(json!({ "scheme": scheme }))
            }
            "dns" => {
                let servers: Vec<String> = serde_json::from_value(op["servers"].clone()).unwrap_or_default();
                Self::set_dns(s(op, "guid"), &servers)?;
                Ok(json!({}))
            }
            "file" => gameconfig::write(op),
            "nvdrs" => nvidia::set_setting(setting_id(op), op["value"].as_u64().map(|v| v as u32)).map(|_| json!({})),
            _ => Err("unknown-op".into()),
        }
    }

    /// Writes back what was there before (a value that did not exist is removed again).
    fn undo(&self, entry: &Value) -> Res<()> {
        let (op, prior, result) = (&entry["op"], &entry["prior"], &entry["result"]);
        if result["skipped"].as_bool() == Some(true) {
            return Ok(());
        }
        match s(op, "kind") {
            "reg" => {
                let key = s(op, "key");
                // The adapter or graphics card is gone: nothing to put back, and writing would leave a ghost key.
                if [INTERFACES, NET_CLASS, DISPLAY_CLASS].iter().any(|k| key.starts_with(k)) && !reg::key_exists(key) {
                    return Ok(());
                }
                if prior["exists"].as_bool() == Some(true) {
                    reg::set(s(op, "key"), s(op, "name"), s(prior, "type"), &prior["value"])?;
                } else {
                    reg::remove(s(op, "key"), s(op, "name"))?;
                    // Keys created only for ourselves (a QoS policy) go away with their last value.
                    if op["cleanup"].as_bool() == Some(true) {
                        reg::drop_if_empty(s(op, "key"))?;
                    }
                }
            }
            "plan" => {
                if power::active()? == s(result, "after") {
                    // The previous plan may have been deleted meanwhile (manufacturer tools do): Balanced always exists.
                    power::activate(s(prior, "active")).or_else(|_| power::activate(PLAN_BALANCED))?;
                }
                if let Some(created) = result["created"].as_str() {
                    if power::active()? != created {
                        power::remove(created);
                        if self.recall("performance-plan").as_deref() == Some(created) {
                            self.remember("performance-plan", None);
                        }
                    }
                }
            }
            "powerSetting" => {
                let scheme = s(prior, "scheme");
                if power::plans()?.iter().any(|p| p.id == scheme) {
                    let v = &prior["value"];
                    power::set_setting(scheme, s(op, "sub"), s(op, "setting"), v["ac"].as_u64().unwrap_or(0), v["dc"].as_u64().unwrap_or(0))?;
                }
            }
            "dns" => {
                let servers: Vec<String> = serde_json::from_value(prior["servers"].clone()).unwrap_or_default();
                Self::set_dns(s(op, "guid"), &servers)?;
            }
            "file" => gameconfig::undo(op, prior)?,
            // Without the card there is no setting left to put back.
            "nvdrs" if nvidia::has_settings() => {
                let value = if prior["user"].as_bool() == Some(true) { prior["value"].as_u64().map(|v| v as u32) } else { None };
                nvidia::set_setting(setting_id(op), value)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Applies one definition; on any failure the operations already written are undone.
    fn apply_one(&self, id: &str, ops: &[Value], reboot: &str) -> Res<()> {
        let concrete = self.expand(ops);
        if concrete.is_empty() {
            return Err("not-applicable".into());
        }
        let mut done: Vec<Value> = Vec::new();
        let outcome = (|| -> Res<()> {
            for op in &concrete {
                let prior = self.read(op)?;
                let result = self.write(op, &prior)?;
                done.push(json!({ "op": op, "prior": prior, "result": result }));
                if result["skipped"].as_bool() != Some(true) {
                    let check = if s(op, "kind") == "powerSetting" {
                        let mut o = op.clone();
                        o["scheme"] = result["scheme"].clone();
                        o
                    } else {
                        op.clone()
                    };
                    if !self.matches(&check)? {
                        return Err("not-verified".into());
                    }
                }
            }
            // Nothing in it exists on this PC: saying "applied" would be a lie.
            if done.iter().all(|entry| entry["result"]["skipped"].as_bool() == Some(true)) {
                return Err("not-applicable".into());
            }
            Ok(())
        })();
        if let Err(error) = outcome {
            for entry in done.iter().rev() {
                let _ = self.undo(entry);
            }
            return Err(error);
        }
        let c = self.db.lock().unwrap();
        c.execute(
            "INSERT OR REPLACE INTO tweak_changes VALUES (?1, ?2, ?3, ?4)",
            params![id, crate::store::now_iso(), serde_json::to_string(&done).unwrap(), reboot],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn tweak_state(&self, tweak: &Tweak, applied: bool) -> &'static str {
        if applied {
            return "applied";
        }
        let concrete = self.expand(&tweak.ops);
        let missing = |op: &Value| s(op, "kind") == "powerSetting" && self.read(op).is_ok_and(|now| now["value"].is_null());
        if concrete.is_empty() || concrete.iter().all(missing) {
            "unsupported"
        } else if concrete.iter().all(|op| self.matches(op).unwrap_or(false)) {
            "native"
        } else {
            "off"
        }
    }

    pub fn status(&self) -> Value {
        let _turn = self.turn.lock().unwrap();
        let changes = self.changes();
        let tweaks = catalog::tweaks();
        let states: Vec<&'static str> = std::thread::scope(|scope| {
            let handles: Vec<_> = tweaks
                .iter()
                .map(|t| {
                    let applied = changes.iter().any(|c| c.id == t.id);
                    scope.spawn(move || self.tweak_state(t, applied))
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap_or("off")).collect()
        });
        let laptop = native::has_battery();
        let cpu = crate::monitor::cpu_model().unwrap_or_default();
        let rows: Vec<Value> = tweaks
            .iter()
            .zip(states)
            .map(|(t, state)| {
                json!({
                    "id": t.id, "group": t.group, "risk": t.risk, "recommended": catalog::recommended_here(t, laptop, &cpu), "reboot": t.reboot,
                    "es": t.es, "en": t.en, "state": state,
                    "detail": crate::explain::of(t.id).map(|e| json!([e.es, e.en])),
                    "effects": crate::explain::of(t.id).map(|e| e.effects).unwrap_or(&[]),
                    "applied_at": changes.iter().find(|c| c.id == t.id).map(|c| c.applied_at.clone())
                })
            })
            .collect();
        let list: Vec<Value> = changes.iter().map(|c| json!({ "id": c.id, "applied_at": c.applied_at, "reboot": c.reboot, "count": c.ops.len() })).collect();
        let groups: Vec<Value> = catalog::GROUPS.iter().map(|(id, es, en)| json!({ "id": id, "es": es, "en": en })).collect();
        json!({ "tweaks": rows, "changes": list, "groups": groups, "laptop": laptop, "review": self.to_review() })
    }

    /// Changes an older version made that this one no longer recommends (empty once reviewed).
    pub fn to_review(&self) -> Vec<String> {
        if self.recall("reviewed").is_some() {
            return Vec::new();
        }
        let balanced = catalog::needs_balanced_plan(&crate::monitor::cpu_model().unwrap_or_default());
        self.changes()
            .into_iter()
            .filter(|c| catalog::REVIEW.contains(&c.id.as_str()) || (balanced && c.id == "power-plan") || (c.id.starts_with("game:") && catalog::outdated_game_ops(&c.ops)))
            .map(|c| c.id)
            .collect()
    }

    pub fn apply(&self, ids: &[String]) -> Value {
        let _turn = self.turn.lock().unwrap();
        let mut applied = Vec::new();
        let mut failed = Vec::new();
        let mut reboot = "none";
        let existing: Vec<String> = self.changes().into_iter().map(|c| c.id).collect();
        // Catalog order: the power plan first, so per-plan settings land in the new plan.
        for tweak in catalog::tweaks().iter().filter(|t| ids.iter().any(|i| i == t.id)) {
            if existing.iter().any(|e| e == tweak.id) {
                continue;
            }
            match self.apply_one(tweak.id, &tweak.ops, tweak.reboot) {
                Ok(()) => {
                    applied.push(tweak.id);
                    if reboot_rank(tweak.reboot) > reboot_rank(reboot) {
                        reboot = tweak.reboot;
                    }
                }
                Err(error) => failed.push(json!({ "id": tweak.id, "error": error })),
            }
        }
        json!({ "applied": applied, "failed": failed, "reboot": reboot })
    }

    /// Applies an ad-hoc change (a game, a DNS). False if it was already applied.
    pub fn apply_custom(&self, id: &str, ops: &[Value], reboot: &str) -> Res<bool> {
        let _turn = self.turn.lock().unwrap();
        if self.is_applied(id) {
            return Ok(false);
        }
        self.apply_one(id, ops, reboot)?;
        Ok(true)
    }

    fn restore_row(&self, row: &Change) -> Res<()> {
        // One value that cannot be restored must not block the others: keep only what is still pending.
        let mut pending = Vec::new();
        let mut first_error = None;
        for entry in row.ops.iter().rev() {
            if let Err(error) = self.undo(entry) {
                pending.insert(0, entry.clone());
                first_error.get_or_insert(error);
            }
        }
        let c = self.db.lock().unwrap();
        if let Some(error) = first_error {
            let _ = c.execute("UPDATE tweak_changes SET ops = ?2 WHERE id = ?1", params![row.id, serde_json::to_string(&pending).unwrap()]);
            return Err(error);
        }
        c.execute("DELETE FROM tweak_changes WHERE id = ?1", params![row.id]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn restore(&self, id: &str) -> Res<bool> {
        let _turn = self.turn.lock().unwrap();
        match self.changes().into_iter().find(|c| c.id == id) {
            Some(row) => self.restore_row(&row).map(|_| true),
            None => Ok(false),
        }
    }

    pub fn restore_all(&self) -> Value {
        let _turn = self.turn.lock().unwrap();
        let failed: Vec<Value> = self
            .changes()
            .iter()
            .filter_map(|row| self.restore_row(row).err().map(|e| json!({ "id": row.id, "error": e })))
            .collect();
        json!({ "failed": failed })
    }
}

fn dns_script(guid: &str, servers: &[String]) -> String {
    let guid: String = guid.chars().filter(|c| c.is_ascii_hexdigit() || *c == '-').collect();
    let clean: Vec<String> = servers.iter().map(|x| sys::quote(&x.chars().filter(|c| c.is_ascii_hexdigit() || *c == '.' || *c == ':').collect::<String>())).collect();
    let change = if clean.is_empty() {
        "netsh interface ipv4 set dnsservers name=$($a.ifIndex) source=dhcp | Out-Null; if ($LASTEXITCODE) { throw 'netsh' }".to_string()
    } else {
        format!("Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses {}", clean.join(","))
    };
    format!(
        "$a = Get-NetAdapter -IncludeHidden | Where-Object {{ ([string]$_.InterfaceGuid).Trim('{{}}') -eq '{guid}' }} | Select-Object -First 1; \
         if ($a) {{ {change} }} else {{ $k = 'HKLM:\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces\\{{{guid}}}'; if (Test-Path -LiteralPath $k) {{ Set-ItemProperty -LiteralPath $k -Name NameServer -Value '{joined}' }} }}; \
         Clear-DnsClientCache; ConvertTo-Json $true",
        joined = servers.iter().map(|x| x.chars().filter(|c| c.is_ascii_hexdigit() || *c == '.' || *c == ':').collect::<String>()).collect::<Vec<_>>().join(",")
    )
}

fn looks_like_ipv4(text: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.')).any(|t| {
        let parts: Vec<&str> = t.split('.').collect();
        parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.len() <= 3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_flag_keeps_other_flags() {
        assert_eq!(merge_flag("VRROptimizeEnable=0;SwapEffectUpgradeEnable=0;", "SwapEffectUpgradeEnable", "1"), "VRROptimizeEnable=0;SwapEffectUpgradeEnable=1;");
        assert_eq!(merge_flag("", "A", "1"), "A=1;");
    }

    #[test]
    fn dns_goes_by_guid_and_undo_only_touches_ipv4() {
        let set = dns_script("{AB-12}", &["1.1.1.1".into(), "1.0.0.1'; x".into()]);
        assert!(set.contains("-eq 'AB-12'") && set.contains("-ServerAddresses '1.1.1.1','1.0.0.1'"), "{set}");
        let undo = dns_script("{AB-12}", &[]);
        assert!(undo.contains("ipv4 set dnsservers") && !undo.contains("ResetServerAddresses"), "{undo}");
    }

    fn memory_engine() -> Engine {
        Engine::new(Arc::new(Mutex::new(rusqlite::Connection::open_in_memory().unwrap())))
    }

    #[test]
    fn a_failed_undo_keeps_only_what_is_pending() {
        let engine = memory_engine();
        let bad = json!({ "op": { "kind": "reg", "key": "BAD\\x", "name": "a" }, "prior": { "exists": true, "type": "dword", "value": 1 }, "result": {} });
        let gone = json!({ "op": { "kind": "reg", "key": format!("{INTERFACES}\\{{no-such-adapter}}"), "name": "a" }, "prior": { "exists": true, "type": "dword", "value": 1 }, "result": {} });
        engine.db.lock().unwrap().execute("INSERT INTO tweak_changes VALUES ('nagle', '', ?1, 'none')", params![json!([gone, bad]).to_string()]).unwrap();
        assert_eq!(engine.to_review(), vec!["nagle"]);
        assert!(engine.restore("nagle").is_err());
        assert_eq!(engine.changes()[0].ops, vec![bad]);
        engine.remember("reviewed", Some("1"));
        assert!(engine.to_review().is_empty());
    }

    #[test]
    fn ac_only_keeps_dc_value() {
        let ac_only = json!({ "kind": "powerSetting", "ac": 100, "dc": 100, "acOnly": true });
        let both = json!({ "kind": "powerSetting", "ac": 100, "dc": 100 });
        assert_eq!(wanted_dc(&ac_only, Some(5)), 5);
        assert_eq!(wanted_dc(&ac_only, None), 100);
        assert_eq!(wanted_dc(&both, Some(5)), 100);
        assert!(setting_matches(&ac_only, 100, 5));
        assert!(!setting_matches(&both, 100, 5));
    }

    #[test]
    fn ipv4_detection() {
        assert!(looks_like_ipv4("192.168.1.20"));
        assert!(!looks_like_ipv4(""));
    }
}

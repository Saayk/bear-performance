//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Startup apps (port of startup.cjs): the same switch Task Manager uses (Explorer\StartupApproved),
//! so anything turned off here shows as disabled in Task Manager too and can be turned back on there.

use crate::sys::{reg, Res};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

const APPROVED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\";
const ENABLED: &str = "020000000000000000000000";
const DISABLED: &str = "030000000000000000000000";

struct Source {
    scope: &'static str,
    run: Option<String>,
    folder: Option<PathBuf>,
    approved: String,
}

fn sources() -> Vec<Source> {
    let appdata = PathBuf::from(std::env::var("APPDATA").unwrap_or_default());
    let program_data = PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into()));
    vec![
        Source { scope: "HKCU", run: Some("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run".into()), folder: None, approved: format!("HKCU\\{APPROVED}Run") },
        Source { scope: "HKLM", run: Some("HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Run".into()), folder: None, approved: format!("HKLM\\{APPROVED}Run") },
        Source { scope: "HKLM32", run: Some("HKLM\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run".into()), folder: None, approved: format!("HKLM\\{APPROVED}Run32") },
        Source { scope: "user-folder", run: None, folder: Some(appdata.join("Microsoft\\Windows\\Start Menu\\Programs\\Startup")), approved: format!("HKCU\\{APPROVED}StartupFolder") },
        Source { scope: "all-folder", run: None, folder: Some(program_data.join("Microsoft\\Windows\\Start Menu\\Programs\\StartUp")), approved: format!("HKLM\\{APPROVED}StartupFolder") },
    ]
}

fn approvals(key: &str) -> HashMap<String, String> {
    reg::values(key).into_iter().map(|v| (v.name.to_lowercase(), v.data.trim().to_string())).collect()
}

/// Enabled unless the first byte of the StartupApproved flag is odd.
fn enabled(flag: Option<&String>) -> bool {
    flag.and_then(|f| u8::from_str_radix(f.get(..2)?, 16).ok()).is_none_or(|b| b & 1 == 0)
}

pub fn list() -> Vec<Value> {
    let mut rows = Vec::new();
    for source in sources() {
        let approved = approvals(&source.approved);
        if let Some(run) = &source.run {
            for v in reg::values(run).into_iter().filter(|v| !v.name.is_empty()) {
                rows.push(json!({ "id": format!("{}:{}", source.scope, v.name), "name": v.name, "command": v.data, "scope": source.scope, "enabled": enabled(approved.get(&v.name.to_lowercase())) }));
            }
        }
        if let Some(folder) = &source.folder {
            let Ok(entries) = std::fs::read_dir(folder) else { continue };
            for entry in entries.flatten().filter(|e| e.path().is_file()) {
                let file = entry.file_name().to_string_lossy().into_owned();
                if file.eq_ignore_ascii_case("desktop.ini") {
                    continue;
                }
                let name = file.strip_suffix(".lnk").or_else(|| file.strip_suffix(".LNK")).unwrap_or(&file).to_string();
                rows.push(json!({ "id": format!("{}:{}", source.scope, file), "name": name, "command": entry.path().to_string_lossy(), "scope": source.scope, "enabled": enabled(approved.get(&file.to_lowercase())) }));
            }
        }
    }
    rows
}

pub fn toggle(id: &str, on: bool) -> Res<Vec<Value>> {
    let rows = list();
    let row = rows.iter().find(|r| r["id"] == id).ok_or("unknown-startup")?;
    let (scope, rest) = id.split_once(':').ok_or("unknown-startup")?;
    let source = sources().into_iter().find(|s| s.scope == scope).ok_or("unknown-startup")?;
    let value_name = if source.folder.is_some() { rest.to_string() } else { row["name"].as_str().unwrap_or(rest).to_string() };
    reg::set(&source.approved, &value_name, "binary", &json!(if on { ENABLED } else { DISABLED }))?;
    Ok(list())
}

//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Updates from the project's GitHub Releases (github.com/Saayk/bear-performance).
//! With "automatic updates" on, the app checks at start and every few hours, downloads the new
//! installer, checks it against the SHA-256 digest GitHub publishes for it and installs it silently
//! when you are not playing, then opens again. It can be turned off in Settings.

use crate::sys::{self, Res};
use serde_json::{json, Value};

pub const REPO: &str = "Saayk/bear-performance";

/// "v1.2.3" / "1.2.3-beta" -> [1, 2, 3].
fn parse(version: &str) -> [u64; 3] {
    let core = version.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next().unwrap_or("");
    let mut out = [0; 3];
    for (i, part) in core.split('.').take(3).enumerate() {
        out[i] = part.parse().unwrap_or(0);
    }
    out
}

pub fn newer(latest: &str, current: &str) -> bool {
    parse(latest) > parse(current)
}

/// Asks GitHub for the latest release and picks its Windows installer.
pub fn check(current: &str) -> Res<Value> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let release = sys::ps(
        &format!("Invoke-RestMethod -Uri {} -Headers @{{ 'Accept' = 'application/vnd.github+json' }} -TimeoutSec 20 | ConvertTo-Json -Depth 6 -Compress", sys::quote(&url)),
        40,
    )
    .map_err(|_| "update-offline".to_string())?;
    let tag = release["tag_name"].as_str().unwrap_or("");
    let asset = release["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str().is_some_and(|n| n.to_lowercase().ends_with("-setup.exe")));
    Ok(json!({
        "current": current,
        "latest": tag.trim_start_matches('v'),
        "newer": !tag.is_empty() && newer(tag, current) && asset.is_some(),
        "notes": release["body"].as_str().unwrap_or("").chars().take(2000).collect::<String>(),
        "page": release["html_url"],
        "asset": asset.map(|a| json!({ "name": a["name"], "url": a["browser_download_url"], "size": a["size"], "digest": a["digest"] })),
    }))
}

/// Downloads the installer of the latest release and checks it. Returns (version, path).
pub fn download(current: &str) -> Res<(String, String)> {
    let info = check(current)?;
    if info["newer"] != true {
        return Err("update-none".into());
    }
    let asset = &info["asset"];
    let (Some(name), Some(url)) = (asset["name"].as_str(), asset["url"].as_str()) else { return Err("update-none".into()) };
    // Only accept downloads from this repository's releases.
    let prefix = format!("https://github.com/{REPO}/releases/download/");
    if !url.starts_with(&prefix) || name.contains(['\\', '/', '"']) {
        return Err("update-bad-asset".into());
    }
    let digest = asset["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or("").to_lowercase();
    let size = asset["size"].as_u64().unwrap_or(0);
    let script = format!(
        "$dir = Join-Path $env:TEMP 'BearPerformance-update'; New-Item -ItemType Directory -Force -Path $dir | Out-Null;
         $file = Join-Path $dir {name};
         Invoke-WebRequest -UseBasicParsing -Uri {url} -OutFile $file -TimeoutSec 600;
         $len = (Get-Item -LiteralPath $file).Length;
         if ({size} -gt 0 -and $len -ne {size}) {{ Remove-Item -LiteralPath $file -Force; throw 'size' }}
         $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant();
         if ({digest} -ne '' -and $hash -ne {digest}) {{ Remove-Item -LiteralPath $file -Force; throw 'hash' }}
         ConvertTo-Json $file",
        name = sys::quote(name),
        url = sys::quote(url),
        digest = sys::quote(&digest),
    );
    let file = sys::ps(&script, 700).map_err(|e| if e.contains("hash") || e.contains("size") { "update-corrupt".to_string() } else { "update-download".to_string() })?;
    let path = file.as_str().ok_or("update-download")?.to_string();
    Ok((info["latest"].as_str().unwrap_or("").to_string(), path))
}

/// Starts a helper that waits for Bear Performance to close, installs silently and opens the new
/// version. The caller must exit right after.
pub fn apply(installer: &str) -> Res<()> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let script = format!(
        "Wait-Process -Id {pid} -Timeout 60 -ErrorAction SilentlyContinue;
         Start-Process -FilePath {installer} -ArgumentList '/S' -Wait;
         Start-Process -FilePath {exe}",
        pid = std::process::id(),
        installer = sys::quote(installer),
        exe = sys::quote(&exe.to_string_lossy()),
    );
    sys::spawn_ps(&script)
}

#[cfg(test)]
mod tests {
    #[test]
    fn versions() {
        assert!(super::newer("v0.4.0", "0.3.0"));
        assert!(super::newer("1.0.0", "0.9.9"));
        assert!(!super::newer("v0.3.0", "0.3.0"));
        assert!(!super::newer("0.2.9", "0.3.0"));
        assert!(super::newer("0.3.1-beta", "0.3.0"));
    }
}

//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Updates from the project's GitHub Releases (github.com/Saayk/bear-performance).
//! With "automatic updates" on, the app checks at start and every few hours, downloads the new
//! installer, checks it against the SHA-256 digest GitHub publishes for it and installs it silently
//! when you are not playing, then opens again. It can be turned off in Settings.

use crate::sys::{self, Res};
use serde_json::{json, Value};
use std::time::Duration;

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

const AGENT: &str = "Bear-Performance-Updater";
/// PowerShell 5.1 on older Windows 10 builds only speaks TLS 1.0/1.1 unless told otherwise, and
/// GitHub refuses those: every request from the app failed as "offline".
const TLS12: &str = "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.ServicePointManager]::SecurityProtocol;";

fn curl() -> Option<std::path::PathBuf> {
    let exe = sys::system32().join("curl.exe");
    exe.is_file().then_some(exe)
}

/// Reads a public address of GitHub's API (no account, no key).
pub fn api(path: &str) -> Res<Value> {
    let url = format!("https://api.github.com{path}");
    if let Some(curl) = curl() {
        if let Ok(out) = sys::run(&curl, &["-sSL", "--fail", "--max-time", "20", "-A", AGENT, "-H", "Accept: application/vnd.github+json", &url], Duration::from_secs(30)) {
            if let Ok(v) = serde_json::from_str(out.trim()) {
                return Ok(v);
            }
        }
    }
    sys::ps(
        &format!("{TLS12} ConvertTo-Json -Depth 6 -Compress -InputObject @(Invoke-RestMethod -Uri {} -UserAgent '{AGENT}' -Headers @{{ 'Accept' = 'application/vnd.github+json' }} -TimeoutSec 20)", sys::quote(&url)),
        40,
    )
}

/// The latest release as GitHub's API describes it. PowerShell first (it follows the system proxy),
/// then curl.exe, which has its own TLS stack and survives a broken PowerShell.
fn fetch_release() -> Res<Value> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let via_ps = sys::ps(
        &format!("{TLS12} Invoke-RestMethod -Uri {} -UserAgent '{AGENT}' -Headers @{{ 'Accept' = 'application/vnd.github+json' }} -TimeoutSec 20 | ConvertTo-Json -Depth 6 -Compress", sys::quote(&url)),
        40,
    );
    if let Ok(v) = &via_ps {
        if v["tag_name"].is_string() {
            return via_ps;
        }
    }
    if let Some(curl) = curl() {
        let out = sys::run(&curl, &["-sSL", "--max-time", "20", "-A", AGENT, "-H", "Accept: application/vnd.github+json", &url], Duration::from_secs(30))?;
        let v: Value = serde_json::from_str(out.trim()).map_err(|e| format!("curl-json: {e}"))?;
        if v["tag_name"].is_string() {
            return Ok(v);
        }
    }
    Err("no-release".into())
}

/// The newest tag without the API (which is rate-limited to 60 requests an hour per address, so a
/// shared network runs out): GitHub's "latest" page redirects to the tag.
fn latest_tag() -> Option<String> {
    let page = format!("https://github.com/{REPO}/releases/latest");
    let from = |final_url: &str| final_url.rsplit_once("/tag/").map(|(_, tag)| tag.trim().to_string()).filter(|t| !t.is_empty() && !t.contains('/'));
    let ps = sys::ps(&format!("{TLS12} $r = [Net.HttpWebRequest]::Create({}); $r.UserAgent = '{AGENT}'; $r.Timeout = 20000; $resp = $r.GetResponse(); $u = $resp.ResponseUri.AbsoluteUri; $resp.Close(); ConvertTo-Json $u", sys::quote(&page)), 40);
    if let Some(tag) = ps.ok().and_then(|v| v.as_str().and_then(from)) {
        return Some(tag);
    }
    let curl = curl()?;
    let out = sys::run(&curl, &["-sSL", "--max-time", "20", "-A", AGENT, "-o", "NUL", "-w", "%{url_effective}", &page], Duration::from_secs(30)).ok()?;
    from(out.trim())
}

/// Turns GitHub's release into what the page needs. `newer` no longer depends on the installer being
/// attached: with no installer to download the page offers the release page instead ("manual").
fn describe(release: &Value, current: &str) -> Value {
    let tag = release["tag_name"].as_str().unwrap_or("");
    let asset = release["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str().is_some_and(|n| n.to_lowercase().ends_with("-setup.exe")));
    let is_newer = !tag.is_empty() && newer(tag, current);
    json!({
        "current": current,
        "latest": tag.trim_start_matches('v'),
        "newer": is_newer,
        "manual": is_newer && asset.is_none(),
        "notes": release["body"].as_str().unwrap_or("").chars().take(2000).collect::<String>(),
        "page": release["html_url"],
        "asset": asset.map(|a| json!({ "name": a["name"], "url": a["browser_download_url"], "size": a["size"], "digest": a["digest"] })),
    })
}

/// Asks GitHub for the latest release and picks its Windows installer.
pub fn check(current: &str) -> Res<Value> {
    if let Ok(release) = fetch_release() {
        return Ok(describe(&release, current));
    }
    // The API is out of reach (rate limit, proxy, TLS): the tag alone still says whether there is news.
    match latest_tag() {
        Some(tag) => Ok(describe(&json!({ "tag_name": tag, "html_url": format!("https://github.com/{REPO}/releases/latest") }), current)),
        None => Err("update-offline".into()),
    }
}

/// Downloads the installer of the latest release and checks it. Returns (version, path).
pub fn download(current: &str) -> Res<(String, String)> {
    let info = check(current)?;
    if info["newer"] != true {
        return Err("update-none".into());
    }
    if info["manual"] == true {
        return Err("update-manual".into());
    }
    let asset = &info["asset"];
    let (Some(name), Some(url)) = (asset["name"].as_str(), asset["url"].as_str()) else { return Err("update-manual".into()) };
    // Only accept downloads from this repository's releases.
    let prefix = format!("https://github.com/{REPO}/releases/download/").to_lowercase();
    if !url.to_lowercase().starts_with(&prefix) || name.contains(['\\', '/', '"']) {
        return Err("update-bad-asset".into());
    }
    let digest = asset["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or("").to_lowercase();
    let size = asset["size"].as_u64().unwrap_or(0);
    let dir = work_dir();
    std::fs::create_dir_all(&dir).map_err(|_| "update-download".to_string())?;
    let file = dir.join(name);
    let file_text = file.to_string_lossy().into_owned();
    let _ = std::fs::remove_file(&file);

    let via_ps = sys::ps(&format!("{TLS12} Invoke-WebRequest -UseBasicParsing -UserAgent '{AGENT}' -Uri {} -OutFile {} -TimeoutSec 600", sys::quote(url), sys::quote(&file_text)), 700);
    if via_ps.is_err() || !file.is_file() {
        let curl = curl().ok_or("update-download")?;
        sys::run(&curl, &["-sSL", "--max-time", "600", "-A", AGENT, "-o", &file_text, url], Duration::from_secs(620)).map_err(|_| "update-download".to_string())?;
    }
    let len = std::fs::metadata(&file).map(|m| m.len()).map_err(|_| "update-download".to_string())?;
    if size > 0 && len != size {
        let _ = std::fs::remove_file(&file);
        return Err("update-corrupt".into());
    }
    if !digest.is_empty() {
        let hash = sys::ps(&format!("ConvertTo-Json (Get-FileHash -LiteralPath {} -Algorithm SHA256).Hash.ToLowerInvariant()", sys::quote(&file_text)), 120).map_err(|_| "update-download".to_string())?;
        if hash.as_str() != Some(digest.as_str()) {
            let _ = std::fs::remove_file(&file);
            return Err("update-corrupt".into());
        }
    }
    Ok((info["latest"].as_str().unwrap_or("").to_string(), file_text))
}

fn work_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("BearPerformance-update")
}

/// The helper script that installs the downloaded version. It waits for this app to close, closes
/// any other copy (a locked file is what makes an installer "do nothing"), installs silently, and
/// if that did not work opens the installer window instead of reopening the old version unnoticed.
/// Everything it does is written to `update.log` in the update folder.
fn helper_script(pid: u32, process: &str, exe: &str, installer: &str, version: &str, log: &str, relaunch: bool) -> String {
    // Installing after a quit: if the app was opened again meanwhile, leave it alone (closing it looked like
    // "it does not open"); the update waits for the next quit.
    let respect = if relaunch { String::new() } else { format!("if (Get-Process -Name {} -ErrorAction SilentlyContinue) {{ Write-UpdateLog 'the app was opened again: not installing now'; exit }}", sys::quote(process)) };
    let reopen = if relaunch { format!("Start-Process -FilePath {}", sys::quote(exe)) } else { "Write-UpdateLog 'not reopening: the app was closed on purpose'".to_string() };
    format!(
        "$ErrorActionPreference = 'Continue'
         $log = {log}
         function Write-UpdateLog($m) {{ try {{ Add-Content -LiteralPath $log -Value ((Get-Date -Format s) + ' ' + $m) }} catch {{}} }}
         function Get-InstalledVersion {{ try {{ (Get-Item -LiteralPath {exe}).VersionInfo.FileVersion }} catch {{ '' }} }}
         Write-UpdateLog ('helper started; installed version ' + (Get-InstalledVersion) + '; wanted {version}')
         Wait-Process -Id {pid} -Timeout 90 -ErrorAction SilentlyContinue
         {respect}
         Get-Process -Name {process} -ErrorAction SilentlyContinue | Where-Object {{ $_.Id -ne $PID }} | Stop-Process -Force -ErrorAction SilentlyContinue
         Start-Sleep -Seconds 2
         $ok = $false
         try {{
           $p = Start-Process -FilePath {installer} -ArgumentList '/S' -Verb RunAs -Wait -PassThru
           Write-UpdateLog ('silent install exit code ' + $p.ExitCode)
           if ($p.ExitCode -eq 0) {{ $ok = $true }}
         }} catch {{ Write-UpdateLog ('silent install failed: ' + $_.Exception.Message) }}
         if ((Get-InstalledVersion) -like '{version}*') {{ $ok = $true }}
         Write-UpdateLog ('installed version now ' + (Get-InstalledVersion) + '; ok=' + $ok)
         if (-not $ok) {{
           Write-UpdateLog 'opening the installer window'
           try {{ Start-Process -FilePath {installer} -Verb RunAs -Wait }} catch {{ Write-UpdateLog ('installer window failed: ' + $_.Exception.Message); Start-Process 'https://github.com/{REPO}/releases/latest' }}
           Write-UpdateLog ('installed version after window ' + (Get-InstalledVersion))
         }}
         {reopen}",
        log = sys::quote(log),
        exe = sys::quote(exe),
        installer = sys::quote(installer),
        process = sys::quote(process),
    )
}

/// Starts a helper that waits for Bear Performance to close and installs the new version; it opens
/// it again only when `relaunch` (an update the user asked for), never after a deliberate quit.
/// The caller must exit right after.
pub fn apply(installer: &str, version: &str, relaunch: bool) -> Res<()> {
    if !std::path::Path::new(installer).is_file() {
        return Err("update-download".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let process = exe.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "bear-performance".into());
    let log = work_dir().join("update.log");
    sys::spawn_ps(&helper_script(std::process::id(), &process, &exe.to_string_lossy(), installer, version.trim_start_matches('v'), &log.to_string_lossy(), relaunch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(newer("v0.4.0", "0.3.0"));
        assert!(newer("1.0.0", "0.9.9"));
        assert!(!newer("v0.3.0", "0.3.0"));
        assert!(!newer("0.2.9", "0.3.0"));
        assert!(newer("0.3.1-beta", "0.3.0"));
        assert!(newer("v0.5.10", "0.5.9"));
    }

    #[test]
    fn a_release_with_an_installer_is_downloadable() {
        let release = json!({ "tag_name": "v0.5.2", "html_url": "https://x", "assets": [{ "name": "Bear.Performance_0.5.2_x64-setup.exe", "browser_download_url": "https://github.com/a", "size": 5, "digest": "sha256:ab" }] });
        let info = describe(&release, "0.5.1");
        assert_eq!((info["newer"].as_bool(), info["manual"].as_bool()), (Some(true), Some(false)));
        assert_eq!(info["asset"]["name"], "Bear.Performance_0.5.2_x64-setup.exe");
    }

    #[test]
    fn a_newer_release_without_an_installer_is_manual_not_ignored() {
        let info = describe(&json!({ "tag_name": "v0.5.2", "assets": [] }), "0.5.1");
        assert_eq!((info["newer"].as_bool(), info["manual"].as_bool()), (Some(true), Some(true)));
        assert_eq!(describe(&json!({ "tag_name": "v0.5.1" }), "0.5.1")["newer"], false);
    }

    #[test]
    fn the_helper_checks_the_result_and_never_hides_a_failed_install() {
        let script = helper_script(42, "bear-performance", "C:\\P\\bear-performance.exe", "C:\\T\\setup.exe", "0.5.2", "C:\\T\\update.log", true);
        assert!(script.contains("Wait-Process -Id 42"));
        assert!(script.contains("-ArgumentList '/S' -Verb RunAs -Wait -PassThru"));
        assert!(script.contains("-like '0.5.2*'"));
        assert!(script.contains("opening the installer window"));
        assert!(script.find("Stop-Process").unwrap() < script.find("'/S'").unwrap());
        assert!(script.contains("'C:\\T\\update.log'"));
        assert!(script.trim_end().ends_with("Start-Process -FilePath 'C:\\P\\bear-performance.exe'"));
    }

    /// Talks to GitHub (read only). Run with `cargo test --lib -- --ignored updates`.
    #[test]
    #[ignore]
    fn updates_check_reaches_github_both_ways() {
        let info = check("0.0.1").expect("check");
        assert_eq!(info["newer"], true, "{info}");
        let tag = latest_tag().expect("tag from the releases page");
        assert!(parse(&tag) > [0, 0, 1], "{tag}");
    }

    /// The helper must at least be valid PowerShell. Run with `cargo test --lib -- --ignored updates`.
    #[test]
    #[ignore]
    fn updates_helper_script_parses() {
        let script = helper_script(1, "bear-performance", "C:\\P\\a b\\bear-performance.exe", "C:\\T\\it's setup.exe", "0.5.2", "C:\\T\\update.log", true);
        let check = format!("$e = $null; [System.Management.Automation.Language.Parser]::ParseInput({}, [ref]$null, [ref]$e) | Out-Null; ConvertTo-Json @($e | ForEach-Object {{ $_.Message }})", sys::quote(&script));
        let errors = sys::ps(&check, 30).expect("powershell");
        assert!(errors.as_array().is_none_or(|a| a.is_empty()) && errors.as_str().is_none(), "{errors}");
    }

    #[test]
    fn a_deliberate_quit_never_reopens_the_app() {
        let script = helper_script(1, "bear-performance", "C:\\P\\bear-performance.exe", "C:\\T\\setup.exe", "0.5.2", "C:\\T\\update.log", false);
        assert!(!script.contains("Start-Process -FilePath 'C:\\P\\bear-performance.exe'"));
        assert!(script.contains("'/S'"));
        assert!(script.find("not installing now").unwrap() < script.find("Stop-Process").unwrap());
    }
}

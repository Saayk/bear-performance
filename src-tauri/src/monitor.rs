//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Live counters and the hardware inventory (port of monitor.cjs + windows.cjs). CPU and RAM come
//! straight from Win32; GPU usage/temperature and the ACPI thermal zone are read in the background
//! (nvidia-smi or Windows' own GPU engine counters) so a snapshot never waits on PowerShell.

use crate::native;
use crate::sys::{self, Res};
use serde_json::{json, Value};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Live {
    last_cpu: Option<(u64, u64)>,
    cpu: Option<f64>,
    gpu: Option<f64>,
    gpu_temperature: Option<f64>,
    gpu_model: Option<String>,
    cpu_temperature: Option<f64>,
}

/// When the page last asked for numbers. The background sampler (nvidia-smi, WMI) only works while
/// somebody is looking, and never while a full-screen game is in front: those calls are what used
/// to cause small hitches during matches.
static LAST_ASK: Mutex<Option<Instant>> = Mutex::new(None);

pub fn touch() {
    if let Ok(mut t) = LAST_ASK.lock() {
        *t = Some(Instant::now());
    }
}

/// True when a sample is worth taking: the page asked in the last 10 s and our window is the one in
/// front (a windowed game counts as a game too).
pub fn wanted() -> bool {
    let asked = LAST_ASK.lock().ok().and_then(|t| *t).is_some_and(|t| t.elapsed() < Duration::from_secs(10));
    asked && native::foreground_pid() == Some(std::process::id())
}

fn live_state() -> &'static Mutex<Live> {
    static STATE: OnceLock<Mutex<Live>> = OnceLock::new();
    STATE.get_or_init(|| {
        std::thread::spawn(background);
        Mutex::new(Live::default())
    })
}

fn nvidia() -> Option<(String, Option<f64>, Option<f64>)> {
    let mut candidates = vec![sys::system32().join("nvidia-smi.exe")];
    if let Ok(pf) = std::env::var("ProgramW6432") {
        candidates.push(std::path::PathBuf::from(pf).join("NVIDIA Corporation\\NVSMI\\nvidia-smi.exe"));
    }
    for exe in candidates.iter().filter(|p| p.exists()) {
        let Ok(out) = sys::run(exe, &["--query-gpu=name,utilization.gpu,temperature.gpu", "--format=csv,noheader,nounits"], Duration::from_millis(3500)) else { continue };
        let line = out.lines().next().unwrap_or("");
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        if cells.len() == 3 {
            return Some((cells[0].to_string(), cells[1].parse().ok(), cells[2].parse().ok()));
        }
    }
    None
}

/// GPU every 7 s, thermal zone every 15 s (stops asking once Windows says it has none).
fn background() {
    let mut thermal_missing = false;
    let mut last_thermal = Instant::now() - Duration::from_secs(60);
    let mut gpu_counter: Option<crate::native::GpuCounter> = None;
    loop {
        if !wanted() {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        let reading = nvidia();
        let (model, mut usage, temp) = match reading {
            Some((m, u, t)) => (Some(m), u, t),
            None => (None, None, None),
        };
        if usage.is_none() {
            // AMD / Intel (and NVIDIA without nvidia-smi): Windows' own GPU engine counters.
            if gpu_counter.is_none() {
                gpu_counter = crate::native::GpuCounter::open();
            }
            usage = gpu_counter.as_ref().and_then(|c| c.sample()).map(|u| u.round());
        }
        let thermal = if !thermal_missing && last_thermal.elapsed() >= Duration::from_secs(15) {
            last_thermal = Instant::now();
            let value = sys::ps("$z = Get-CimInstance -Namespace root/wmi -ClassName MSAcpi_ThermalZoneTemperature -ErrorAction Stop | Select-Object -First 1; ConvertTo-Json ([Math]::Round($z.CurrentTemperature / 10 - 273.15))", 20)
                .ok()
                .and_then(|v| v.as_f64())
                .filter(|t| *t > 20.0 && *t < 125.0);
            if value.is_none() {
                thermal_missing = true;
            }
            Some(value)
        } else {
            None
        };
        if let Ok(mut s) = live_state().lock() {
            s.gpu = usage;
            s.gpu_temperature = temp;
            if model.is_some() {
                s.gpu_model = model;
            }
            if let Some(t) = thermal {
                s.cpu_temperature = t;
            }
        }
        std::thread::sleep(Duration::from_secs(if gpu_counter.is_some() { 2 } else { 7 }));
    }
}

pub fn live() -> Value {
    touch();
    let mut s = live_state().lock().unwrap();
    if let Some((idle, total)) = native::cpu_times() {
        if let Some((pi, pt)) = s.last_cpu {
            if total > pt {
                s.cpu = Some((100.0 * (1.0 - (idle - pi) as f64 / (total - pt) as f64)).clamp(0.0, 100.0));
            }
        }
        s.last_cpu = Some((idle, total));
    }
    let (total, available) = native::memory();
    json!({
        "cpu": s.cpu, "cpuTemperature": s.cpu_temperature, "gpu": s.gpu, "gpuTemperature": s.gpu_temperature, "gpuModel": s.gpu_model,
        "ram": if total > 0 { 100.0 * (1.0 - available as f64 / total as f64) } else { 0.0 },
        "ramTotal": total, "ramUsed": total.saturating_sub(available), "uptime": native::uptime_seconds()
    })
}

fn cim(name: &str, fields: &str, filter: &str) -> String {
    let filter = if filter.is_empty() { String::new() } else { format!(" -Filter '{filter}'") };
    format!("Get-CimInstance {name}{filter} | Select-Object {fields}")
}

fn query_for(name: &str) -> Option<String> {
    Some(match name {
        "gpus" => cim("Win32_VideoController", "Name,DriverVersion", ""),
        "volumes" => cim("Win32_LogicalDisk", "DeviceID,Size,FreeSpace", "DriveType=3"),
        "system" => cim("Win32_OperatingSystem", "Caption,Version,BuildNumber", ""),
        "boards" => cim("Win32_BaseBoard", "Manufacturer,Product", ""),
        "bios" => cim("Win32_BIOS", "Manufacturer,SMBIOSBIOSVersion", ""),
        "memory" => cim("Win32_PhysicalMemory", "Manufacturer,Capacity,ConfiguredClockSpeed", ""),
        "disks" => "Get-PhysicalDisk | Select-Object FriendlyName,MediaType,Size,HealthStatus,OperationalStatus".into(),
        "adapters" => "Get-NetAdapter | Select-Object Name,InterfaceDescription,Status,LinkSpeed,NdisPhysicalMedium".into(),
        "drivers" => cim("Win32_PnPSignedDriver", "DeviceName,DriverVersion,DriverProviderName,InfName", ""),
        "deviceIssues" => cim("Win32_PnPEntity", "Name,PNPClass,ConfigManagerErrorCode", "Present=True AND ConfigManagerErrorCode<>0"),
        _ => return None,
    })
}

pub fn read(name: &str) -> Res<Value> {
    let q = query_for(name).ok_or("unknown-query")?;
    sys::ps(&format!("ConvertTo-Json -Compress -Depth 4 -InputObject @({q})"), 60)
}

pub fn cpu_model() -> Option<String> {
    let v = sys::reg::get("HKLM\\HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", "ProcessorNameString").ok()?;
    v["value"].as_str().map(|s| s.trim().to_string())
}

/// Inventory, cached for 30 s.
pub fn hardware() -> Value {
    static CACHE: OnceLock<Mutex<Option<(Instant, Value)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Some((at, v)) = cache.lock().unwrap().as_ref() {
        if at.elapsed() < Duration::from_secs(30) {
            return v.clone();
        }
    }
    let names = ["gpus", "volumes", "system", "boards", "bios", "memory", "disks", "adapters"];
    let readings: Vec<Value> = std::thread::scope(|s| {
        let handles: Vec<_> = names.iter().map(|n| s.spawn(move || read(n).unwrap_or(Value::Null))).collect();
        handles.into_iter().map(|h| h.join().unwrap_or(Value::Null)).collect()
    });
    let mut out = json!({ "cpuModel": cpu_model(), "ramBytes": native::memory().0, "cores": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0) });
    for (n, v) in names.iter().zip(readings) {
        out[*n] = v;
    }
    *cache.lock().unwrap() = Some((Instant::now(), out.clone()));
    out
}

pub fn processes() -> Res<Value> {
    sys::ps(
        r#"
    function Get-ProcessCounters { Get-CimInstance Win32_PerfRawData_PerfProc_Process -Property IDProcess,ElapsedTime,PercentProcessorTime,Timestamp_Sys100NS }
    $percent = @{}
    try {
      $previous = @{}
      foreach ($sample in Get-ProcessCounters) { if ($sample.IDProcess -gt 0) { $previous[[int]$sample.IDProcess] = $sample } }
      Start-Sleep -Milliseconds 350
      foreach ($sample in Get-ProcessCounters) {
        $id = [int]$sample.IDProcess
        $before = $previous[$id]
        if (-not $before -or $sample.ElapsedTime -ne $before.ElapsedTime) { continue }
        $elapsed = [decimal]$sample.Timestamp_Sys100NS - [decimal]$before.Timestamp_Sys100NS
        $used = [decimal]$sample.PercentProcessorTime - [decimal]$before.PercentProcessorTime
        if ($elapsed -gt 0 -and $used -ge 0) { $percent[$id] = [Math]::Round([Math]::Min(100, 100 * $used / $elapsed / [Environment]::ProcessorCount), 1) }
      }
    } catch { $percent.Clear() }
    $rows = Get-CimInstance Win32_Process | Select-Object Name,ProcessId,ExecutablePath,WorkingSetSize,Priority, @{Name='Cpu';Expression={$percent[[int]$_.ProcessId]}}
    ConvertTo-Json -Compress -InputObject @($rows)"#,
        60,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampler_waits_until_the_page_asks() {
        *LAST_ASK.lock().unwrap() = None;
        assert!(!wanted());
        *LAST_ASK.lock().unwrap() = Some(Instant::now() - Duration::from_secs(60));
        assert!(!wanted());
    }
}

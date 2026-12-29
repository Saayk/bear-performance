//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! FPS counter that works for any game without injecting into it: a real-time ETW session listens
//! to the "Present" events DirectX emits for every frame (the same source PresentMon and CapFrameX
//! use). Microsoft-Windows-DXGI covers Direct3D 10/11/12 (and Vulkan/OpenGL when the driver presents
//! through DXGI); Microsoft-Windows-D3D9 covers older games. Needs administrator rights.
#![allow(non_snake_case)]

use crate::native;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct GUID(u32, u16, u16, [u8; 8]);

const DXGI: GUID = GUID(0xCA11C036, 0x0102, 0x4A2D, [0xA6, 0xAD, 0xF0, 0x3C, 0xFE, 0xD5, 0xD3, 0xC9]);
const D3D9: GUID = GUID(0x783ACA0A, 0x790E, 0x4D7F, [0x84, 0x51, 0xAA, 0x85, 0x05, 0x11, 0xC6, 0xB9]);
const DXGI_PRESENT_START: u16 = 42;
const D3D9_PRESENT_START: u16 = 1;

const SESSION: &str = "BearPerformance-FPS";
const WNODE_FLAG_TRACED_GUID: u32 = 0x0002_0000;
const EVENT_TRACE_REAL_TIME_MODE: u32 = 0x0000_0100;
const EVENT_TRACE_CONTROL_STOP: u32 = 1;
const EVENT_CONTROL_CODE_ENABLE_PROVIDER: u32 = 1;
const PROCESS_TRACE_MODE_REAL_TIME: u32 = 0x0000_0100;
const PROCESS_TRACE_MODE_EVENT_RECORD: u32 = 0x1000_0000;
const ERROR_ALREADY_EXISTS: u32 = 183;
const INVALID_PROCESSTRACE_HANDLE: u64 = u64::MAX;

#[repr(C)]
struct WNODE_HEADER {
    BufferSize: u32,
    ProviderId: u32,
    HistoricalContext: u64,
    TimeStamp: i64,
    Guid: GUID,
    ClientContext: u32,
    Flags: u32,
}

#[repr(C)]
struct EVENT_TRACE_PROPERTIES {
    Wnode: WNODE_HEADER,
    BufferSize: u32,
    MinimumBuffers: u32,
    MaximumBuffers: u32,
    MaximumFileSize: u32,
    LogFileMode: u32,
    FlushTimer: u32,
    EnableFlags: u32,
    AgeLimit: i32,
    NumberOfBuffers: u32,
    FreeBuffers: u32,
    EventsLost: u32,
    BuffersWritten: u32,
    LogBuffersLost: u32,
    RealTimeBuffersLost: u32,
    LoggerThreadId: *mut c_void,
    LogFileNameOffset: u32,
    LoggerNameOffset: u32,
}

/// EVENT_TRACE_PROPERTIES followed by room for the session name, as StartTrace wants it.
#[repr(C)]
struct Properties {
    p: EVENT_TRACE_PROPERTIES,
    name: [u16; 64],
}

type RecordCallback = unsafe extern "system" fn(*const u8);

#[repr(C)]
struct EVENT_TRACE_LOGFILEW {
    LogFileName: *mut u16,
    LoggerName: *mut u16,
    CurrentTime: i64,
    BuffersRead: u32,
    ProcessTraceMode: u32,
    CurrentEvent: [u64; 11],    // EVENT_TRACE, 88 bytes
    LogfileHeader: [u64; 35],   // TRACE_LOGFILE_HEADER, 280 bytes
    BufferCallback: *mut c_void,
    BufferSize: u32,
    Filled: u32,
    EventsLost: u32,
    EventRecordCallback: Option<RecordCallback>,
    IsKernelTrace: u32,
    Context: *mut c_void,
}

const _: () = assert!(std::mem::size_of::<EVENT_TRACE_PROPERTIES>() == 120);
const _: () = assert!(std::mem::size_of::<EVENT_TRACE_LOGFILEW>() == 448);

#[link(name = "advapi32")]
extern "system" {
    fn StartTraceW(handle: *mut u64, name: *const u16, props: *mut EVENT_TRACE_PROPERTIES) -> u32;
    fn ControlTraceW(handle: u64, name: *const u16, props: *mut EVENT_TRACE_PROPERTIES, code: u32) -> u32;
    fn EnableTraceEx2(handle: u64, provider: *const GUID, code: u32, level: u8, any: u64, all: u64, timeout: u32, params: *const c_void) -> u32;
    fn OpenTraceW(logfile: *mut EVENT_TRACE_LOGFILEW) -> u64;
    fn ProcessTrace(handles: *const u64, count: u32, start: *const c_void, end: *const c_void) -> u32;
    fn CloseTrace(handle: u64) -> u32;
}

/// Frame timestamps (QPC ticks) per process for the last few seconds, plus an optional recording.
struct Frames {
    recent: HashMap<u32, VecDeque<i64>>,
    recording: Option<(u32, Vec<i64>)>,
}

static FRAMES: Mutex<Option<Frames>> = Mutex::new(None);
static RUNNING: AtomicBool = AtomicBool::new(false);
static FREQ: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
/// QPC-independent clock of the last time something used the session (page, recording, game spotting).
static LAST_USE: Mutex<Option<std::time::Instant>> = Mutex::new(None);

/// Marks the session as in use now.
pub fn touch_use() {
    if let Ok(mut t) = LAST_USE.lock() {
        *t = Some(std::time::Instant::now());
    }
}

/// Seconds since the session was last used (u64::MAX when never).
pub fn idle_secs() -> u64 {
    LAST_USE.lock().ok().and_then(|t| *t).map(|t| t.elapsed().as_secs()).unwrap_or(u64::MAX)
}

fn recording_now() -> bool {
    FRAMES.lock().ok().and_then(|g| g.as_ref().map(|f| f.recording.is_some())).unwrap_or(false)
}

/// Ends the session when nothing used it for `max_secs` and no measurement is running, so no
/// DirectX event stream is kept open while nobody needs frame counts.
pub fn stop_if_idle(max_secs: u64) -> bool {
    if RUNNING.load(Ordering::SeqCst) && !recording_now() && idle_secs() >= max_secs {
        stop_session();
        return true;
    }
    false
}

fn freq() -> i64 {
    *FREQ.get_or_init(native::qpc_frequency)
}

unsafe extern "system" fn on_event(record: *const u8) {
    // EVENT_RECORD starts with EVENT_HEADER: ProcessId @12, TimeStamp @16, ProviderId @24, Id @40.
    let pid = std::ptr::read_unaligned(record.add(12) as *const u32);
    let stamp = std::ptr::read_unaligned(record.add(16) as *const i64);
    let provider = std::ptr::read_unaligned(record.add(24) as *const GUID);
    let id = std::ptr::read_unaligned(record.add(40) as *const u16);
    let present = (provider == DXGI && id == DXGI_PRESENT_START) || (provider == D3D9 && id == D3D9_PRESENT_START);
    if !present {
        return;
    }
    if let Ok(mut guard) = FRAMES.lock() {
        let Some(frames) = guard.as_mut() else { return };
        let keep = freq() * 3;
        let list = frames.recent.entry(pid).or_default();
        list.push_back(stamp);
        while list.front().is_some_and(|t| stamp - t > keep) {
            list.pop_front();
        }
        if let Some((target, stamps)) = frames.recording.as_mut() {
            if *target == pid && stamps.len() < 2_000_000 {
                stamps.push(stamp);
            }
        }
    }
}

fn properties() -> Properties {
    let mut props: Properties = unsafe { std::mem::zeroed() };
    props.p.Wnode.BufferSize = std::mem::size_of::<Properties>() as u32;
    props.p.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
    props.p.Wnode.ClientContext = 1; // QPC timestamps
    props.p.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
    props.p.FlushTimer = 1;
    props.p.LoggerNameOffset = std::mem::size_of::<EVENT_TRACE_PROPERTIES>() as u32;
    props
}

fn name() -> Vec<u16> {
    SESSION.encode_utf16().chain(Some(0)).collect()
}

fn stop_session() {
    let mut props = properties();
    unsafe { ControlTraceW(0, name().as_ptr(), &mut props.p, EVENT_TRACE_CONTROL_STOP) };
}

/// Starts listening (idempotent). Fails without administrator rights.
pub fn start() -> Result<(), String> {
    touch_use();
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    *FRAMES.lock().unwrap() = Some(Frames { recent: HashMap::new(), recording: None });
    let session_name = name();
    let mut handle = 0u64;
    let mut props = properties();
    let mut status = unsafe { StartTraceW(&mut handle, session_name.as_ptr(), &mut props.p) };
    if status == ERROR_ALREADY_EXISTS {
        // Left over from a previous run that did not close cleanly.
        stop_session();
        props = properties();
        status = unsafe { StartTraceW(&mut handle, session_name.as_ptr(), &mut props.p) };
    }
    if status != 0 {
        RUNNING.store(false, Ordering::SeqCst);
        return Err(if status == 5 { "fps-admin".into() } else { format!("fps-start-{status}") });
    }
    for provider in [DXGI, D3D9] {
        unsafe { EnableTraceEx2(handle, &provider, EVENT_CONTROL_CODE_ENABLE_PROVIDER, 4, 0, 0, 0, std::ptr::null()) };
    }
    std::thread::spawn(move || {
        let mut logger = session_name.clone();
        let mut logfile: EVENT_TRACE_LOGFILEW = unsafe { std::mem::zeroed() };
        logfile.LoggerName = logger.as_mut_ptr();
        logfile.ProcessTraceMode = PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
        logfile.EventRecordCallback = Some(on_event);
        let trace = unsafe { OpenTraceW(&mut logfile) };
        if trace != INVALID_PROCESSTRACE_HANDLE {
            // Blocks until the session is stopped.
            unsafe { ProcessTrace(&trace, 1, std::ptr::null(), std::ptr::null()) };
            unsafe { CloseTrace(trace) };
        }
        RUNNING.store(false, Ordering::SeqCst);
    });
    Ok(())
}

pub fn stop() {
    if RUNNING.load(Ordering::SeqCst) {
        stop_session();
    }
}

/// Processes presenting frames right now, with their FPS over the last second.
pub fn live() -> Value {
    touch_use();
    let now = native::qpc_now();
    let f = freq();
    let mut rates: Vec<(u32, f64)> = {
        let guard = FRAMES.lock().unwrap();
        let Some(frames) = guard.as_ref() else { return json!({ "running": false, "apps": [] }) };
        frames
            .recent
            .iter()
            .map(|(pid, stamps)| (*pid, stamps.iter().filter(|t| now - **t <= f).count() as f64))
            .filter(|(_, n)| *n >= 1.0)
            .collect()
    };
    rates.sort_by(|a, b| b.1.total_cmp(&a.1));
    let names: HashMap<u32, String> = native::processes().into_iter().collect();
    let front = native::foreground_pid();
    let own = std::process::id();
    let apps: Vec<Value> = rates
        .into_iter()
        // This window is painted by msedgewebview2, which is never a game.
        .filter(|(pid, _)| *pid != own && names.get(pid).is_some_and(|n| !n.eq_ignore_ascii_case("msedgewebview2.exe")))
        .map(|(pid, fps)| {
            let exe = names.get(&pid).cloned().unwrap_or_default();
            json!({ "pid": pid, "exe": exe, "name": exe.trim_end_matches(".exe").trim_end_matches(".EXE"), "fps": fps, "foreground": front == Some(pid) })
        })
        .collect();
    json!({ "running": RUNNING.load(Ordering::SeqCst), "apps": apps })
}

/// Average FPS and 1% / 0.1% lows (FPS equivalent of the 99th / 99.9th percentile frame time).
pub fn stats(stamps: &[i64]) -> Value {
    if stamps.len() < 10 {
        return json!({ "frames": stamps.len(), "avg": null, "low1": null, "low01": null, "seconds": 0 });
    }
    let f = freq() as f64;
    let seconds = (stamps[stamps.len() - 1] - stamps[0]) as f64 / f;
    let mut times: Vec<f64> = stamps.windows(2).map(|w| (w[1] - w[0]) as f64 / f).filter(|t| *t > 0.0).collect();
    times.sort_by(|a, b| b.total_cmp(a));
    let pct = |p: f64| {
        let n = ((times.len() as f64 * p).ceil() as usize).clamp(1, times.len());
        let slow = &times[..n];
        1.0 / (slow.iter().sum::<f64>() / n as f64)
    };
    let round = |x: f64| (x * 10.0).round() / 10.0;
    json!({
        "frames": stamps.len(),
        "seconds": round(seconds),
        "avg": round((stamps.len() - 1) as f64 / seconds.max(1e-6)),
        "low1": round(pct(0.01)),
        "low01": round(pct(0.001)),
    })
}

/// Records the frames of one process for `seconds` and returns its statistics. Blocks.
pub fn record(pid: u32, seconds: u64) -> Result<Value, String> {
    start()?;
    {
        let mut guard = FRAMES.lock().unwrap();
        let frames = guard.as_mut().ok_or("fps-not-running")?;
        frames.recording = Some((pid, Vec::with_capacity(seconds as usize * 400)));
    }
    std::thread::sleep(Duration::from_secs(seconds));
    let stamps = {
        let mut guard = FRAMES.lock().unwrap();
        guard.as_mut().and_then(|f| f.recording.take()).map(|r| r.1).unwrap_or_default()
    };
    if stamps.len() < 10 {
        return Err("fps-no-frames".into());
    }
    Ok(stats(&stamps))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_of_steady_60() {
        let f = freq();
        let stamps: Vec<i64> = (0..=600).map(|i| i * f / 60).collect();
        let s = stats(&stamps);
        assert!((s["avg"].as_f64().unwrap() - 60.0).abs() < 0.2, "{s}");
        assert!((s["low1"].as_f64().unwrap() - 60.0).abs() < 0.5, "{s}");
    }

    #[test]
    fn idle_tracking() {
        touch_use();
        assert!(idle_secs() < 2);
        // Nothing is running in a unit test, so there is nothing to stop.
        assert!(!stop_if_idle(0));
    }

    #[test]
    fn stutter_lowers_the_1_percent_low() {
        let f = freq();
        let mut t = 0;
        let mut stamps = vec![0];
        for i in 0..1000 {
            t += if i % 100 == 0 { f / 10 } else { f / 120 };
            stamps.push(t);
        }
        let s = stats(&stamps);
        assert!(s["low1"].as_f64().unwrap() < 15.0, "{s}");
        assert!(s["avg"].as_f64().unwrap() > 90.0, "{s}");
    }

    /// Needs administrator rights and something drawing on screen: cargo test -- --ignored live_counter
    #[test]
    #[ignore]
    fn live_counter() {
        start().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(4));
        let live = live();
        println!("{}", serde_json::to_string_pretty(&live).unwrap());
        stop();
        assert!(live["running"] == true);
    }
}

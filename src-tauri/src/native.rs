//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Direct Win32 / NT calls: memory lists and standby purge (the calls ISLC and RAMMap use), the
//! 0.5 ms system timer, process priorities, CPU/RAM counters and the administrator check.
//! Replaces the C# helper the Electron version compiled through PowerShell at run time.
#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;

type HANDLE = *mut c_void;
const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FILETIME {
    low: u32,
    high: u32,
}

#[repr(C)]
#[derive(Default)]
struct MEMORYSTATUSEX {
    dwLength: u32,
    dwMemoryLoad: u32,
    ullTotalPhys: u64,
    ullAvailPhys: u64,
    ullTotalPageFile: u64,
    ullAvailPageFile: u64,
    ullTotalVirtual: u64,
    ullAvailVirtual: u64,
    ullAvailExtendedVirtual: u64,
}

#[repr(C)]
struct PROCESSENTRY32W {
    dwSize: u32,
    cntUsage: u32,
    th32ProcessID: u32,
    th32DefaultHeapID: usize,
    th32ModuleID: u32,
    cntThreads: u32,
    th32ParentProcessID: u32,
    pcPriClassBase: i32,
    dwFlags: u32,
    szExeFile: [u16; 260],
}

#[repr(C)]
struct LUID {
    low: u32,
    high: i32,
}

#[repr(C)]
struct TOKEN_PRIVILEGES {
    count: u32,
    luid: LUID,
    attributes: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> HANDLE;
    fn CloseHandle(h: HANDLE) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
    fn GetPriorityClass(h: HANDLE) -> u32;
    fn SetPriorityClass(h: HANDLE, class: u32) -> i32;
    fn GetSystemTimes(idle: *mut FILETIME, kernel: *mut FILETIME, user: *mut FILETIME) -> i32;
    fn GlobalMemoryStatusEx(status: *mut MEMORYSTATUSEX) -> i32;
    fn GetTickCount64() -> u64;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    fn Process32FirstW(snap: HANDLE, entry: *mut PROCESSENTRY32W) -> i32;
    fn Process32NextW(snap: HANDLE, entry: *mut PROCESSENTRY32W) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(process: HANDLE, access: u32, token: *mut HANDLE) -> i32;
    fn LookupPrivilegeValueW(system: *const u16, name: *const u16, luid: *mut LUID) -> i32;
    fn AdjustTokenPrivileges(token: HANDLE, disable_all: i32, state: *const TOKEN_PRIVILEGES, len: u32, prev: *mut c_void, ret: *mut u32) -> i32;
    fn GetTokenInformation(token: HANDLE, class: u32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
}

#[link(name = "ntdll")]
extern "system" {
    fn NtSetTimerResolution(desired: u32, set: u8, current: *mut u32) -> i32;
    fn NtQuerySystemInformation(class: i32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
    fn NtSetSystemInformation(class: i32, info: *mut c_void, len: u32) -> i32;
}

pub const PRIORITY_NORMAL: u32 = 0x20;
pub const PRIORITY_ABOVE_NORMAL: u32 = 0x8000;
pub const PRIORITY_BELOW_NORMAL: u32 = 0x4000;
const PROCESS_SET_INFORMATION: u32 = 0x0200;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const TOKEN_ADJUST_PRIVILEGES: u32 = 0x20;
const TOKEN_QUERY: u32 = 0x08;
const SYSTEM_MEMORY_LIST_INFORMATION: i32 = 80;
const MEMORY_PURGE_STANDBY_LIST: i32 = 4;
const PAGE: u64 = 4096;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Is this process elevated (running as administrator)?
pub fn is_admin() -> bool {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevated: u32 = 0;
        let mut ret = 0u32;
        let ok = GetTokenInformation(token, 20, &mut elevated as *mut u32 as *mut c_void, 4, &mut ret);
        CloseHandle(token);
        ok != 0 && elevated != 0
    }
}

/// Enables one privilege the process token already holds (elevated tokens hold it disabled).
fn enable_privilege(name: &str) -> bool {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut luid = LUID { low: 0, high: 0 };
        let name = wide(name);
        let ok = LookupPrivilegeValueW(std::ptr::null(), name.as_ptr(), &mut luid) != 0
            && AdjustTokenPrivileges(token, 0, &TOKEN_PRIVILEGES { count: 1, luid, attributes: 2 }, 0, std::ptr::null_mut(), std::ptr::null_mut()) != 0;
        CloseHandle(token);
        ok
    }
}

/// [free + zeroed, standby, modified] in bytes, or None.
pub fn memory_lists() -> Option<[u64; 3]> {
    enable_privilege("SeProfileSingleProcessPrivilege");
    for words in [22usize, 24, 32] {
        let mut buffer = vec![0usize; words];
        let mut ret = 0u32;
        let status = unsafe {
            NtQuerySystemInformation(SYSTEM_MEMORY_LIST_INFORMATION, buffer.as_mut_ptr() as *mut c_void, (words * std::mem::size_of::<usize>()) as u32, &mut ret)
        };
        if status != 0 {
            continue;
        }
        let v: Vec<u64> = buffer.iter().map(|&x| x as u64).collect();
        let standby: u64 = v[5..13].iter().sum();
        return Some([(v[0] + v[1]) * PAGE, standby * PAGE, v[2] * PAGE]);
    }
    None
}

/// Empties the standby list. Returns the NTSTATUS (0 = done).
pub fn purge_standby() -> i32 {
    enable_privilege("SeProfileSingleProcessPrivilege");
    let mut command = MEMORY_PURGE_STANDBY_LIST;
    unsafe { NtSetSystemInformation(SYSTEM_MEMORY_LIST_INFORMATION, &mut command as *mut i32 as *mut c_void, 4) }
}

/// Requests (or releases) a timer resolution in 100 ns units (5000 = 0.5 ms); returns the one in effect.
pub fn timer(resolution: u32, set: bool) -> u32 {
    let mut current = 0;
    unsafe { NtSetTimerResolution(resolution, set as u8, &mut current) };
    current
}


/// Current priority class of a process, or None when it cannot be opened.
pub fn priority(pid: u32) -> Option<u32> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let class = GetPriorityClass(h);
        CloseHandle(h);
        (class != 0).then_some(class)
    }
}

pub fn set_priority(pid: u32, class: u32) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = SetPriorityClass(h, class) != 0;
        CloseHandle(h);
        ok
    }
}

/// Running processes: (pid, executable file name).
pub fn processes() -> Vec<(u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x2, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return out;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snap, &mut entry) != 0;
        while more {
            let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(260);
            out.push((entry.th32ProcessID, String::from_utf16_lossy(&entry.szExeFile[..len])));
            more = Process32NextW(snap, &mut entry) != 0;
        }
        CloseHandle(snap);
    }
    out
}

/// (idle, total) time of each logical processor in 100 ns units since boot (one group: up to 64).
pub fn core_times() -> Vec<(u64, u64)> {
    // SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION: idle, kernel (idle included), user, dpc, interrupt, count.
    const SIZE: usize = 6;
    let mut raw = vec![0u64; SIZE * 64];
    let mut used = 0u32;
    if unsafe { NtQuerySystemInformation(8, raw.as_mut_ptr() as *mut c_void, (raw.len() * 8) as u32, &mut used) } != 0 {
        return Vec::new();
    }
    raw.chunks_exact(SIZE).take(used as usize / (SIZE * 8)).map(|c| (c[0], c[1] + c[2])).collect()
}

/// (idle, total) CPU time in 100 ns units since boot, for usage deltas.
pub fn cpu_times() -> Option<(u64, u64)> {
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return None;
    }
    let n = |t: FILETIME| ((t.high as u64) << 32) | t.low as u64;
    // Kernel time already includes idle time.
    Some((n(idle), n(kernel) + n(user)))
}

/// (total, available) physical memory in bytes.
pub fn memory() -> (u64, u64) {
    let mut status = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { GlobalMemoryStatusEx(&mut status) };
    (status.ullTotalPhys, status.ullAvailPhys)
}

pub fn uptime_seconds() -> u64 {
    unsafe { GetTickCount64() / 1000 }
}

// --- shell, foreground window, clock --------------------------------------------------------------

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(hwnd: HANDLE, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
}

#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> HANDLE;
    fn GetWindowThreadProcessId(hwnd: HANDLE, pid: *mut u32) -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn QueryPerformanceFrequency(freq: *mut i64) -> i32;
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
}

/// Opens an https link in the default browser. Only https URLs are accepted.
pub fn open_url(url: &str) -> bool {
    if !url.starts_with("https://") || url.chars().any(|c| c.is_whitespace() || c == '"') {
        return false;
    }
    let (op, file) = (wide("open"), wide(url));
    unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), 1) > 32 }
}

/// Process id of the window in front (the game, while playing).
pub fn foreground_pid() -> Option<u32> {
    let mut pid = 0;
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    (pid != 0).then_some(pid)
}

/// High resolution clock ticks per second (the unit of ETW timestamps in our FPS session).
pub fn qpc_frequency() -> i64 {
    let mut f = 0;
    unsafe { QueryPerformanceFrequency(&mut f) };
    f.max(1)
}

pub fn qpc_now() -> i64 {
    let mut c = 0;
    unsafe { QueryPerformanceCounter(&mut c) };
    c
}

#[repr(C)]
struct OSVERSIONINFOW {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    csd: [u16; 128],
}

#[link(name = "ntdll")]
extern "system" {
    fn RtlGetVersion(info: *mut OSVERSIONINFOW) -> i32;
}

/// Windows build number (22000+ is Windows 11).
pub fn windows_build() -> u32 {
    let mut info = OSVERSIONINFOW { size: std::mem::size_of::<OSVERSIONINFOW>() as u32, major: 0, minor: 0, build: 0, platform: 0, csd: [0; 128] };
    unsafe { RtlGetVersion(&mut info) };
    info.build
}

// --- GPU usage through PDH (works for NVIDIA, AMD and Intel, in any Windows language) -----------

#[link(name = "pdh")]
extern "system" {
    fn PdhOpenQueryW(source: *const u16, user: usize, query: *mut isize) -> u32;
    fn PdhAddEnglishCounterW(query: isize, path: *const u16, user: usize, counter: *mut isize) -> u32;
    fn PdhCollectQueryData(query: isize) -> u32;
    fn PdhGetFormattedCounterArrayW(counter: isize, format: u32, size: *mut u32, count: *mut u32, items: *mut u8) -> u32;
    fn PdhCloseQuery(query: isize) -> u32;
}

const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
const PDH_FMT_NOCAP100: u32 = 0x0000_8000;
const PDH_MORE_DATA: u32 = 0x8000_07D2;

/// "\GPU Engine(*engtype_3D)\Utilization Percentage" summed over every process, like Task Manager.
pub struct GpuCounter {
    query: isize,
    counter: isize,
}

impl GpuCounter {
    pub fn open() -> Option<Self> {
        let mut query = 0;
        let mut counter = 0;
        let path = wide("\\GPU Engine(*engtype_3D)\\Utilization Percentage");
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
                return None;
            }
            if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 {
                PdhCloseQuery(query);
                return None;
            }
            PdhCollectQueryData(query);
        }
        Some(GpuCounter { query, counter })
    }

    /// Usage since the previous call, 0–100.
    pub fn sample(&self) -> Option<f64> {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut size, mut count) = (0u32, 0u32);
            let status = PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE | PDH_FMT_NOCAP100, &mut size, &mut count, std::ptr::null_mut());
            if status != PDH_MORE_DATA || size == 0 {
                return None;
            }
            let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE | PDH_FMT_NOCAP100, &mut size, &mut count, buffer.as_mut_ptr() as *mut u8) != 0 {
                return None;
            }
            // PDH_FMT_COUNTERVALUE_ITEM_W: name pointer (8), status (4), padding (4), double (8).
            let base = buffer.as_ptr() as *const u8;
            let mut total = 0.0;
            for i in 0..count as usize {
                let item = base.add(i * 24);
                let status = std::ptr::read_unaligned(item.add(8) as *const u32);
                if status == 0 {
                    total += std::ptr::read_unaligned(item.add(16) as *const f64);
                }
            }
            Some(total.clamp(0.0, 100.0))
        }
    }
}

impl Drop for GpuCounter {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}

#[cfg(test)]
mod gpu_tests {
    #[test]
    fn gpu_counter_reads() {
        let c = super::GpuCounter::open().expect("open");
        std::thread::sleep(std::time::Duration::from_millis(1200));
        let v = c.sample();
        println!("gpu usage: {v:?}");
        assert!(v.is_some());
    }
}

// --- windows, monitors and launching (crosshair overlay, game spotting, quick start) ----------------

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Default)]
struct MONITORINFO {
    size: u32,
    monitor: RECT,
    work: RECT,
    flags: u32,
}

#[link(name = "user32")]
extern "system" {
    fn MonitorFromWindow(hwnd: HANDLE, flags: u32) -> HANDLE;
    fn MonitorFromPoint(pt: POINT, flags: u32) -> HANDLE;
    fn GetMonitorInfoW(monitor: HANDLE, info: *mut MONITORINFO) -> i32;
    fn GetWindowRect(hwnd: HANDLE, rect: *mut RECT) -> i32;
    fn GetWindowTextW(hwnd: HANDLE, text: *mut u16, max: i32) -> i32;
    fn GetClassNameW(hwnd: HANDLE, text: *mut u16, max: i32) -> i32;
    fn SetWindowPos(hwnd: HANDLE, after: HANDLE, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn GetWindowLongPtrW(hwnd: HANDLE, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: HANDLE, index: i32, value: isize) -> isize;
}

#[link(name = "kernel32")]
extern "system" {
    fn QueryFullProcessImageNameW(process: HANDLE, flags: u32, name: *mut u16, size: *mut u32) -> i32;
}

const MONITOR_DEFAULTTONEAREST: u32 = 2;
const MONITOR_DEFAULTTOPRIMARY: u32 = 1;
const HWND_TOPMOST: HANDLE = -1isize as HANDLE;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_SHOWWINDOW: u32 = 0x0040;
const SWP_HIDEWINDOW: u32 = 0x0080;
const SWP_NOOWNERZORDER: u32 = 0x0200;
const GWL_EXSTYLE: i32 = -20;
const WS_EX_TOPMOST: isize = 0x0000_0008;
const WS_EX_TRANSPARENT: isize = 0x0000_0020;
const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
const WS_EX_APPWINDOW: isize = 0x0004_0000;
const WS_EX_NOACTIVATE: isize = 0x0800_0000;

fn text_of(read: impl Fn(*mut u16, i32) -> i32) -> String {
    let mut buf = [0u16; 512];
    let n = read(buf.as_mut_ptr(), buf.len() as i32).clamp(0, buf.len() as i32) as usize;
    String::from_utf16_lossy(&buf[..n])
}

fn monitor_rect(monitor: HANDLE) -> Option<RECT> {
    let mut info = MONITORINFO { size: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    (!monitor.is_null() && unsafe { GetMonitorInfoW(monitor, &mut info) } != 0).then_some(info.monitor)
}

/// The window in front: its process, title, where it is and whether it fills its monitor.
pub struct Foreground {
    pub pid: u32,
    pub title: String,
    pub monitor: RECT,
    /// Covers its whole monitor (exclusive or borderless full screen).
    pub fullscreen: bool,
    /// The desktop or the taskbar rather than an application.
    pub shell: bool,
}

pub fn foreground() -> Option<Foreground> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let monitor = monitor_rect(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST))?;
        let mut window = RECT::default();
        GetWindowRect(hwnd, &mut window);
        let class = text_of(|b, n| GetClassNameW(hwnd, b, n));
        let shell = matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd");
        let fullscreen = !shell && window.left <= monitor.left && window.top <= monitor.top && window.right >= monitor.right && window.bottom >= monitor.bottom;
        Some(Foreground { pid, title: text_of(|b, n| GetWindowTextW(hwnd, b, n)), monitor, fullscreen, shell })
    }
}

/// The main monitor's rectangle, in physical pixels.
pub fn primary_monitor() -> Option<RECT> {
    monitor_rect(unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) })
}

/// Full path of a process' executable.
pub fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut size) != 0;
        CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&buf[..size as usize]))
    }
}

/// Makes a window an overlay: always on top, never takes focus, ignores the mouse, not in Alt+Tab.
pub fn make_overlay(hwnd: isize) {
    let hwnd = hwnd as HANDLE;
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, (style | WS_EX_TOPMOST | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) & !WS_EX_APPWINDOW);
    }
}

/// Puts a window above every other one (again: games and other "topmost" windows compete for it)
/// at the given physical position, without activating it.
pub fn place_topmost(hwnd: isize, x: i32, y: i32, w: i32, h: i32) {
    unsafe { SetWindowPos(hwnd as HANDLE, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER) };
}

pub fn hide_window(hwnd: isize) {
    unsafe { SetWindowPos(hwnd as HANDLE, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOOWNERZORDER) };
}

/// Is a full-screen program (a game, most likely) in front right now?
pub fn fullscreen_app_in_front() -> bool {
    foreground().is_some_and(|f| f.fullscreen && !f.shell && f.pid != std::process::id())
}

/// A plain Windows message, for errors that happen before (or instead of) our own window.
pub fn message_box(text: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: HANDLE, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    const MB_ICONERROR_FOREGROUND: u32 = 0x10 | 0x1_0000;
    let (text, caption) = (wide(text), wide("Bear Performance"));
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), MB_ICONERROR_FOREGROUND) };
}

/// Opens a program or a link (steam://…) as the signed-in user, not as administrator: Explorer
/// starts it, so games and their launchers run as if opened from the desktop.
pub fn open_as_user(target: &str) -> bool {
    if target.is_empty() || target.contains('"') {
        return false;
    }
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let (op, file, params) = (wide("open"), wide(&format!("{windir}\\explorer.exe")), wide(&format!("\"{target}\"")));
    unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), params.as_ptr(), std::ptr::null(), 1) > 32 }
}

#[link(name = "kernel32")]
extern "system" {
    fn WaitForSingleObject(handle: HANDLE, ms: u32) -> u32;
}

/// Arguments for the elevated copy of ourselves: it waits for `pid` to leave before it starts, so the
/// single-instance check never hands the new window to the old, non-elevated one.
pub fn elevated_params(pid: u32) -> String {
    format!("--wait-pid {pid}")
}

/// Asks Windows (UAC) to start this program again as administrator. True when the request went
/// through; false when it was declined or failed. The caller exits right after a true.
pub fn relaunch_elevated(wait_pid: u32) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let (op, file, params) = (wide("runas"), wide(&exe.to_string_lossy()), wide(&elevated_params(wait_pid)));
    unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), params.as_ptr(), std::ptr::null(), 1) > 32 }
}

/// Waits (up to `ms`) for another process to exit. Returns at once when it cannot be opened.
pub fn wait_for_exit(pid: u32, ms: u32) {
    const SYNCHRONIZE: u32 = 0x0010_0000;
    unsafe {
        let h = OpenProcess(SYNCHRONIZE, 0, pid);
        if !h.is_null() {
            WaitForSingleObject(h, ms);
            CloseHandle(h);
        }
    }
}

#[repr(C)]
#[derive(Default)]
struct SYSTEM_POWER_STATUS {
    ac_line: u8,
    battery_flag: u8,
    battery_percent: u8,
    system_flag: u8,
    life_time: u32,
    full_life_time: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetSystemPowerStatus(status: *mut SYSTEM_POWER_STATUS) -> i32;
}

/// Does this PC have a battery (a laptop or tablet)? Desktops report "no system battery" (128).
pub fn has_battery() -> bool {
    static CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CACHE.get_or_init(|| {
        let mut status = SYSTEM_POWER_STATUS::default();
        unsafe { GetSystemPowerStatus(&mut status) != 0 && status.battery_flag != 128 && status.battery_flag != 255 }
    })
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(callback: unsafe extern "system" fn(HANDLE, isize) -> i32, lparam: isize) -> i32;
    fn IsWindowVisible(hwnd: HANDLE) -> i32;
    fn GetWindow(hwnd: HANDLE, cmd: u32) -> HANDLE;
    fn GetWindowTextLengthW(hwnd: HANDLE) -> i32;
}

unsafe extern "system" fn collect_window(hwnd: HANDLE, lparam: isize) -> i32 {
    const GW_OWNER: u32 = 4;
    if IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER).is_null() && GetWindowTextLengthW(hwnd) > 0 {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let title = text_of(|b, n| GetWindowTextW(hwnd, b, n));
        (*(lparam as *mut Vec<(u32, String)>)).push((pid, title));
    }
    1
}

/// Programs with a visible top-level window: (process id, window title). The "pick an open app" list.
pub fn app_windows() -> Vec<(u32, String)> {
    let mut found: Vec<(u32, String)> = Vec::new();
    unsafe { EnumWindows(collect_window, &mut found as *mut Vec<(u32, String)> as isize) };
    found
}

#[link(name = "user32")]
extern "system" {
    fn PostMessageW(hwnd: HANDLE, msg: u32, wparam: usize, lparam: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn TerminateProcess(process: HANDLE, code: u32) -> i32;
}

unsafe extern "system" fn close_window(hwnd: HANDLE, lparam: isize) -> i32 {
    const WM_CLOSE: u32 = 0x0010;
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if IsWindowVisible(hwnd) != 0 && (*(lparam as *const Vec<u32>)).contains(&pid) {
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
    }
    1
}

/// Asks the windows of these programs to close, as if the user had pressed the X.
pub fn close_windows(pids: &[u32]) {
    let list = pids.to_vec();
    unsafe { EnumWindows(close_window, &list as *const Vec<u32> as isize) };
}

pub fn end_process(pid: u32) -> bool {
    const PROCESS_TERMINATE: u32 = 0x0001;
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = TerminateProcess(h, 0) != 0;
        CloseHandle(h);
        ok
    }
}

/// Starts a program with arguments (inherits this process' rights).
pub fn open_with(file: &str, params: &str) -> bool {
    let (op, file, params) = (wide("open"), wide(file), wide(params));
    unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), params.as_ptr(), std::ptr::null(), 1) > 32 }
}

#[cfg(test)]
mod elevation_tests {
    #[test]
    fn elevated_params_wait_for_the_old_process() {
        assert_eq!(super::elevated_params(123), "--wait-pid 123");
    }
}

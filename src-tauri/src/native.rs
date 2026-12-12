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
pub const PRIORITY_HIGH: u32 = 0x80;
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

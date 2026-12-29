//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! NVIDIA graphics cards through the two libraries that NVIDIA's own driver installs: NVML (sensors,
//! power limit and clock offsets) and NVAPI (the driver's 3D settings, the ones in its control panel).
//! Both are loaded only if present, so on other cards everything here simply answers "not available".
//! Clock and power changes live in the card's memory: a restart always brings the factory values back.

use crate::sys::Res;
use serde_json::{json, Value};
use std::ffi::{c_char, c_void, CStr};
use std::sync::{Mutex, OnceLock};

const NOT_HERE: &str = "no-nvidia";

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
}

struct Library(*mut c_void);
// A loaded module handle is just an address, valid for the whole life of the program.
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

impl Library {
    /// Only from System32: a library planted next to a game or in the PATH is never picked up.
    fn open(name: &str) -> Option<Library> {
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let module = unsafe { LoadLibraryExW(wide.as_ptr(), std::ptr::null_mut(), 0x800) };
        (!module.is_null()).then_some(Library(module))
    }

    /// Address of a function, or None when this driver version does not have it.
    fn find(&self, name: &CStr) -> Option<*mut c_void> {
        let p = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!p.is_null()).then_some(p)
    }
}

/// Finds a function and gives it its C signature.
macro_rules! bind {
    ($library:expr, $name:literal, $signature:ty) => {
        $library.find($name).map(|p| unsafe { std::mem::transmute::<*mut c_void, $signature>(p) })
    };
}

// ------------------------------------------------------------------ NVML: sensors, power and clocks

type Device = *mut c_void;

#[repr(C)]
#[derive(Default)]
struct Usage {
    gpu: u32,
    memory: u32,
}

#[repr(C)]
#[derive(Default)]
struct Memory {
    total: u64,
    a: u64,
    b: u64,
}

#[repr(C)]
#[derive(Default)]
struct ClockOffset {
    version: u32,
    kind: u32,
    pstate: u32,
    offset: i32,
    min: i32,
    max: i32,
}
const CLOCK_OFFSET_V1: u32 = std::mem::size_of::<ClockOffset>() as u32 | (1 << 24);

const CORE: u32 = 0;
const VRAM: u32 = 2;

struct Nvml {
    library: Library,
}

static NVML: OnceLock<Option<Nvml>> = OnceLock::new();
static TURN: Mutex<()> = Mutex::new(());

fn nvml() -> Option<&'static Nvml> {
    NVML.get_or_init(|| {
        let library = Library::open("nvml.dll")?;
        let init = bind!(library, c"nvmlInit_v2", unsafe extern "C" fn() -> i32)?;
        (unsafe { init() } == 0).then_some(Nvml { library })
    })
    .as_ref()
}

impl Nvml {
    fn device(&self) -> Option<Device> {
        let get = bind!(self.library, c"nvmlDeviceGetHandleByIndex_v2", unsafe extern "C" fn(u32, *mut Device) -> i32)?;
        let mut device = std::ptr::null_mut();
        (unsafe { get(0, &mut device) } == 0).then_some(device)
    }

    fn number(&self, name: &CStr, device: Device) -> Option<u32> {
        let get = self.library.find(name).map(|p| unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Device, *mut u32) -> i32>(p) })?;
        let mut value = 0;
        (unsafe { get(device, &mut value) } == 0).then_some(value)
    }

    fn number_of(&self, name: &CStr, device: Device, kind: u32) -> Option<u32> {
        let get = self.library.find(name).map(|p| unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Device, u32, *mut u32) -> i32>(p) })?;
        let mut value = 0;
        (unsafe { get(device, kind, &mut value) } == 0).then_some(value)
    }

    fn pair(&self, name: &CStr, device: Device) -> Option<(i32, i32)> {
        let get = self.library.find(name).map(|p| unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Device, *mut i32, *mut i32) -> i32>(p) })?;
        let (mut a, mut b) = (0, 0);
        (unsafe { get(device, &mut a, &mut b) } == 0).then_some((a, b))
    }

    fn memory(&self, name: &CStr, device: Device) -> Option<Memory> {
        let get = self.library.find(name).map(|p| unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Device, *mut Memory) -> i32>(p) })?;
        let mut m = Memory::default();
        (unsafe { get(device, &mut m) } == 0).then_some(m)
    }

    fn name(&self, device: Device) -> Option<String> {
        let get = bind!(self.library, c"nvmlDeviceGetName", unsafe extern "C" fn(Device, *mut c_char, u32) -> i32)?;
        let mut buffer = [0 as c_char; 96];
        (unsafe { get(device, buffer.as_mut_ptr(), 96) } == 0).then(|| unsafe { CStr::from_ptr(buffer.as_ptr()) }.to_string_lossy().into_owned())
    }

    fn usage(&self, device: Device) -> Option<u32> {
        let get = bind!(self.library, c"nvmlDeviceGetUtilizationRates", unsafe extern "C" fn(Device, *mut Usage) -> i32)?;
        let mut u = Usage::default();
        (unsafe { get(device, &mut u) } == 0).then_some(u.gpu)
    }

    /// (current, min, max) clock offset in MHz, with the new call and, on older drivers, the previous one.
    fn offset(&self, device: Device, kind: u32) -> Option<(i32, i32, i32)> {
        if let Some(get) = bind!(self.library, c"nvmlDeviceGetClockOffsets", unsafe extern "C" fn(Device, *mut ClockOffset) -> i32) {
            let mut o = ClockOffset { version: CLOCK_OFFSET_V1, kind, ..Default::default() };
            if unsafe { get(device, &mut o) } == 0 {
                return Some((o.offset, o.min, o.max));
            }
        }
        let (now, range) = if kind == CORE {
            (c"nvmlDeviceGetGpcClkVfOffset", c"nvmlDeviceGetGpcClkMinMaxVfOffset")
        } else {
            (c"nvmlDeviceGetMemClkVfOffset", c"nvmlDeviceGetMemClkMinMaxVfOffset")
        };
        let (min, max) = self.pair(range, device)?;
        Some((self.number(now, device)? as i32, min, max))
    }

    fn set_offset(&self, device: Device, kind: u32, mhz: i32) -> Res<()> {
        let mut code = -1;
        if let Some(set) = bind!(self.library, c"nvmlDeviceSetClockOffsets", unsafe extern "C" fn(Device, *mut ClockOffset) -> i32) {
            let mut o = ClockOffset { version: CLOCK_OFFSET_V1, kind, offset: mhz, ..Default::default() };
            code = unsafe { set(device, &mut o) };
        }
        if code != 0 {
            let name = if kind == CORE { c"nvmlDeviceSetGpcClkVfOffset" } else { c"nvmlDeviceSetMemClkVfOffset" };
            if let Some(p) = self.library.find(name) {
                let set = unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Device, i32) -> i32>(p) };
                code = unsafe { set(device, mhz) };
            }
        }
        if code == 0 { Ok(()) } else { Err(format!("nvml-{code}")) }
    }

    fn set_power(&self, device: Device, milliwatts: u32) -> Res<()> {
        let set = bind!(self.library, c"nvmlDeviceSetPowerManagementLimit", unsafe extern "C" fn(Device, u32) -> i32).ok_or("nvml-missing")?;
        match unsafe { set(device, milliwatts) } {
            0 => Ok(()),
            code => Err(format!("nvml-{code}")),
        }
    }
}

/// The furthest this app lets anyone go, whatever the driver accepts. The driver itself allows far more.
pub const MAX_CORE: i32 = 200;
pub const MAX_VRAM: i32 = 1500;

/// Range a control offers: what the driver allows, inside our own limits. None: this card cannot change it.
pub fn offered(range: Option<(i32, i32, i32)>, limit: i32) -> Option<(i32, i32)> {
    let (_, min, max) = range?;
    let (low, high) = (min.max(-limit), max.min(limit));
    (low < high && high > 0).then_some((low.min(0), high))
}

/// Everything the graphics page shows about an NVIDIA card. None when there is none.
pub fn status() -> Option<Value> {
    let n = nvml()?;
    let d = n.device()?;
    let memory = n.memory(c"nvmlDeviceGetMemoryInfo", d);
    let bar = n.memory(c"nvmlDeviceGetBAR1MemoryInfo", d);
    let core = n.offset(d, CORE);
    let vram = n.offset(d, VRAM);
    let watts = |v: u32| v as f64 / 1000.0;
    let limits = n.pair(c"nvmlDeviceGetPowerManagementLimitConstraints", d).filter(|(a, b)| *a > 0 && b > a);
    let factory = n.number(c"nvmlDeviceGetPowerManagementDefaultLimit", d);
    let limit = n.number(c"nvmlDeviceGetPowerManagementLimit", d);
    let control = |now: Option<(i32, i32, i32)>, ours: i32| offered(now, ours).map(|(min, max)| json!({ "now": now.map(|x| x.0), "min": min, "max": max }));
    Some(json!({
        "name": n.name(d),
        "temp": n.number_of(c"nvmlDeviceGetTemperature", d, 0),
        "usage": n.usage(d),
        "fan": n.number(c"nvmlDeviceGetFanSpeed", d),
        "core_mhz": n.number_of(c"nvmlDeviceGetClockInfo", d, CORE),
        "vram_mhz": n.number_of(c"nvmlDeviceGetClockInfo", d, VRAM),
        "watts": n.number(c"nvmlDeviceGetPowerUsage", d).map(watts),
        "vram_total": memory.as_ref().map(|m| m.total),
        "vram_used": memory.as_ref().map(|m| m.b),
        // With Resizable BAR the processor reaches the whole card memory; without it, a 256 MB window.
        "rebar": match (&memory, &bar) { (Some(m), Some(b)) if m.total > 0 => Some(b.total as f64 >= m.total as f64 * 0.9), _ => None },
        "core": control(core, MAX_CORE),
        "vram": control(vram, MAX_VRAM),
        "power": match (limits, factory, limit) {
            (Some((min, max)), Some(f), Some(l)) if f > 0 => json!({ "now": percent(l, f), "min": percent(min as u32, f).max(50), "max": percent(max as u32, f), "watts": watts(f) }),
            _ => Value::Null,
        }
    }))
}

fn percent(value: u32, of: u32) -> u32 {
    (value as f64 * 100.0 / of as f64).round() as u32
}

/// Resizable BAR on or off (None: unknown card).
pub fn rebar() -> Option<bool> {
    status()?["rebar"].as_bool()
}

/// Sets clock offsets (MHz) and the power limit (% of factory). Values are clamped to what is offered.
/// If one of the changes is refused, the card goes back to its factory values.
pub fn tune(core: i32, vram: i32, power: u32) -> Res<Value> {
    let _turn = TURN.lock().unwrap();
    let n = nvml().ok_or(NOT_HERE)?;
    let d = n.device().ok_or(NOT_HERE)?;
    let outcome = (|| -> Res<()> {
        for (kind, wanted, limit) in [(CORE, core, MAX_CORE), (VRAM, vram, MAX_VRAM)] {
            if let Some((min, max)) = offered(n.offset(d, kind), limit) {
                n.set_offset(d, kind, wanted.clamp(min, max))?;
            }
        }
        if let (Some((min, max)), Some(factory)) = (n.pair(c"nvmlDeviceGetPowerManagementLimitConstraints", d), n.number(c"nvmlDeviceGetPowerManagementDefaultLimit", d)) {
            let wanted = (factory as f64 * power as f64 / 100.0).round() as i64;
            if factory > 0 && max > min {
                n.set_power(d, wanted.clamp(min as i64, max as i64) as u32)?;
            }
        }
        Ok(())
    })();
    if let Err(error) = outcome {
        factory_values(n, d);
        return Err(error);
    }
    drop(_turn);
    Ok(status().unwrap_or(Value::Null))
}

fn factory_values(n: &Nvml, d: Device) {
    for kind in [CORE, VRAM] {
        if n.offset(d, kind).is_some_and(|(now, _, _)| now != 0) {
            let _ = n.set_offset(d, kind, 0);
        }
    }
    if let Some(factory) = n.number(c"nvmlDeviceGetPowerManagementDefaultLimit", d) {
        if n.number(c"nvmlDeviceGetPowerManagementLimit", d) != Some(factory) {
            let _ = n.set_power(d, factory);
        }
    }
}

/// Back to the values the card left the factory with.
pub fn reset() {
    let _turn = TURN.lock().unwrap();
    if let Some(n) = nvml() {
        if let Some(d) = n.device() {
            factory_values(n, d);
        }
    }
}

// ------------------------------------------------------------------ NVAPI: the driver's 3D settings

/// Ids from NVIDIA's public NvApiDriverSettings.h.
pub const POWER_MODE: u32 = 0x1057_EB71;
pub const PRERENDERED: u32 = 0x007B_A09E;
pub const SHADER_CACHE: u32 = 0x00AC_8497;
pub const TEXTURE_QUALITY: u32 = 0x00CE_2691;
pub const THREADED: u32 = 0x20C1_221E;

/// NVDRS_SETTING (version 1). The union is 4100 bytes; a number sits in its first four.
#[repr(C, packed)]
struct Setting {
    version: u32,
    name: [u16; 2048],
    id: u32,
    kind: u32,
    location: u32,
    current_is_predefined: u32,
    predefined_is_valid: u32,
    predefined: [u8; 4100],
    current: [u8; 4100],
}
const SETTING_V1: u32 = std::mem::size_of::<Setting>() as u32 | (1 << 16);
const SETTING_NOT_FOUND: i32 = -160;
/// The value comes from the driver itself, nobody chose it.
const DEFAULT_LOCATION: u32 = 3;

impl Setting {
    fn empty(id: u32) -> Box<Setting> {
        // Plain numbers: all zeros is a valid value.
        let mut s: Box<Setting> = unsafe { Box::new(std::mem::zeroed()) };
        s.version = SETTING_V1;
        s.id = id;
        s
    }
}

type Handle = *mut c_void;
type Query = unsafe extern "C" fn(u32) -> *mut c_void;

struct Nvapi {
    query: Query,
}
unsafe impl Send for Nvapi {}
unsafe impl Sync for Nvapi {}

static NVAPI: OnceLock<Option<Nvapi>> = OnceLock::new();

fn nvapi() -> Option<&'static Nvapi> {
    NVAPI
        .get_or_init(|| {
            let library = Library::open("nvapi64.dll")?;
            let query = bind!(library, c"nvapi_QueryInterface", Query)?;
            let api = Nvapi { query };
            let init = api.function(0x0150_E828)?;
            let init = unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn() -> i32>(init) };
            (unsafe { init() } == 0).then_some(api)
        })
        .as_ref()
}

impl Nvapi {
    fn function(&self, id: u32) -> Option<*mut c_void> {
        let p = unsafe { (self.query)(id) };
        (!p.is_null()).then_some(p)
    }

    /// Opens the driver's settings, runs `work` on the global profile and closes them again.
    fn session<T>(&self, work: impl FnOnce(&Nvapi, Handle, Handle) -> Res<T>) -> Res<T> {
        type One = unsafe extern "C" fn(Handle) -> i32;
        type Out = unsafe extern "C" fn(*mut Handle) -> i32;
        type Profile = unsafe extern "C" fn(Handle, *mut Handle) -> i32;
        let missing = || "nvapi-missing".to_string();
        let create = unsafe { std::mem::transmute::<*mut c_void, Out>(self.function(0x0694_D52E).ok_or_else(missing)?) };
        let destroy = unsafe { std::mem::transmute::<*mut c_void, One>(self.function(0xDAD9_CFF8).ok_or_else(missing)?) };
        let load = unsafe { std::mem::transmute::<*mut c_void, One>(self.function(0x375D_BD6B).ok_or_else(missing)?) };
        let base = unsafe { std::mem::transmute::<*mut c_void, Profile>(self.function(0xDA84_66A0).ok_or_else(missing)?) };
        let mut session = std::ptr::null_mut();
        check(unsafe { create(&mut session) })?;
        let result = (|| {
            check(unsafe { load(session) })?;
            let mut profile = std::ptr::null_mut();
            check(unsafe { base(session, &mut profile) })?;
            work(self, session, profile)
        })();
        unsafe { destroy(session) };
        result
    }
}

fn check(code: i32) -> Res<()> {
    if code == 0 { Ok(()) } else { Err(format!("nvapi{code}")) }
}

/// Is NVIDIA's settings library here at all?
pub fn has_settings() -> bool {
    nvapi().is_some()
}

/// The global value of a driver setting: {value, user}. `user` = someone chose it (not the driver's default).
pub fn setting(id: u32) -> Res<Value> {
    let api = nvapi().ok_or(NOT_HERE)?;
    let _turn = TURN.lock().unwrap();
    api.session(|api, session, profile| {
        type Get = unsafe extern "C" fn(Handle, Handle, u32, *mut Setting) -> i32;
        let get = unsafe { std::mem::transmute::<*mut c_void, Get>(api.function(0x73BF_8338).ok_or("nvapi-missing")?) };
        let mut s = Setting::empty(id);
        match unsafe { get(session, profile, id, &mut *s) } {
            0 => {
                let value = u32::from_le_bytes([s.current[0], s.current[1], s.current[2], s.current[3]]);
                let (location, predefined) = (s.location, s.current_is_predefined);
                Ok(json!({ "value": value, "user": location != DEFAULT_LOCATION && predefined == 0 }))
            }
            SETTING_NOT_FOUND => Ok(json!({ "value": null, "user": false })),
            code => check(code).map(|_| Value::Null),
        }
    })
}

/// Sets the global value of a driver setting, or with None gives it back to the driver.
pub fn set_setting(id: u32, value: Option<u32>) -> Res<()> {
    let api = nvapi().ok_or(NOT_HERE)?;
    let _turn = TURN.lock().unwrap();
    api.session(|api, session, profile| {
        type Set = unsafe extern "C" fn(Handle, Handle, *mut Setting) -> i32;
        type Clear = unsafe extern "C" fn(Handle, Handle, u32) -> i32;
        type Save = unsafe extern "C" fn(Handle) -> i32;
        let missing = || "nvapi-missing".to_string();
        match value {
            Some(v) => {
                let set = unsafe { std::mem::transmute::<*mut c_void, Set>(api.function(0x577D_D202).ok_or_else(missing)?) };
                let mut s = Setting::empty(id);
                s.current[..4].copy_from_slice(&v.to_le_bytes());
                check(unsafe { set(session, profile, &mut *s) })?;
            }
            None => {
                let restore = unsafe { std::mem::transmute::<*mut c_void, Clear>(api.function(0x53F0_381E).ok_or_else(missing)?) };
                if unsafe { restore(session, profile, id) } != 0 {
                    let delete = unsafe { std::mem::transmute::<*mut c_void, Clear>(api.function(0xE4A2_6362).ok_or_else(missing)?) };
                    match unsafe { delete(session, profile, id) } {
                        0 | SETTING_NOT_FOUND => {}
                        code => check(code)?,
                    }
                }
            }
        }
        let save = unsafe { std::mem::transmute::<*mut c_void, Save>(api.function(0xFCBC_7E14).ok_or_else(missing)?) };
        check(unsafe { save(session) })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structures_have_the_size_the_driver_expects() {
        assert_eq!(std::mem::size_of::<Setting>(), 12320);
        assert_eq!(SETTING_V1, 0x13020);
        assert_eq!(CLOCK_OFFSET_V1, 0x0100_0018);
        let s = Setting::empty(7);
        let base = &*s as *const Setting as usize;
        assert_eq!(std::ptr::addr_of!(s.id) as usize - base, 4100);
        assert_eq!(std::ptr::addr_of!(s.current) as usize - base, 8220);
    }

    #[test]
    fn controls_stay_inside_our_limits() {
        assert_eq!(offered(Some((0, -1000, 1000)), 200), Some((-200, 200)));
        assert_eq!(offered(Some((0, -100, 150)), 200), Some((-100, 150)));
        assert_eq!(offered(Some((0, 0, 0)), 200), None);
        assert_eq!(offered(None, 200), None);
    }

    #[test]
    fn percentages_are_of_the_factory_limit() {
        assert_eq!(percent(170_000, 170_000), 100);
        assert_eq!(percent(200_000, 170_000), 118);
    }

    /// Without an NVIDIA card every call answers calmly instead of failing.
    #[test]
    fn works_without_the_card() {
        if nvml().is_none() {
            assert!(status().is_none() && rebar().is_none());
            assert_eq!(tune(50, 100, 100).unwrap_err(), NOT_HERE);
            reset();
        }
        if !has_settings() {
            assert_eq!(setting(POWER_MODE).unwrap_err(), NOT_HERE);
            assert_eq!(set_setting(POWER_MODE, Some(1)).unwrap_err(), NOT_HERE);
        }
    }
}

//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! What the BIOS is leaving unused. No program can safely write a home PC's BIOS from Windows (each
//! board is different and a wrong write leaves it dead), so this reads what is on and off, explains
//! the exact steps for this board's maker, restarts straight into the BIOS and checks the result after.

use crate::sys::{self, Res};
use serde_json::{json, Value};
use std::time::Duration;

const DDR4: &[u32] = &[2133, 2400, 2666, 2800, 2933, 3000, 3200, 3333, 3400, 3466, 3600, 3733, 3800, 4000, 4133, 4266, 4400, 4600];
const DDR5: &[u32] = &[4800, 5200, 5600, 6000, 6200, 6400, 6600, 6800, 7000, 7200, 7600, 7800, 8000];

fn speeds(kind: u32) -> &'static [u32] {
    match kind {
        26 => DDR4,
        34 => DDR5,
        _ => &[],
    }
}

/// The speed printed on the stick, read from its part number ("F4-3600C16", "KF432C16", "BL8G32C16").
pub fn rated(part: &str, kind: u32) -> Option<u32> {
    let known = speeds(kind);
    let part = part.trim().to_uppercase();
    let numbers: Vec<&str> = part.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).collect();
    if let Some(speed) = numbers.iter().filter(|n| n.len() == 4).filter_map(|n| n.parse().ok()).find(|n| known.contains(n)) {
        return Some(speed);
    }
    // Kingston: one digit for the generation and two for the speed.
    let short = if let Some(rest) = part.strip_prefix("KF").or_else(|| part.strip_prefix("HX")) {
        rest.get(1..3).map(String::from)
    } else if part.starts_with("BL") {
        // Crucial Ballistix: BL8G32C16U4B.
        part.split_once('G').and_then(|(_, r)| r.get(0..2)).map(String::from)
    } else {
        None
    };
    let hundreds: u32 = short?.parse().ok()?;
    known.iter().copied().find(|s| s / 100 == hundreds)
}

/// Some boards report the real clock instead of the double rate printed on the box.
fn effective(speed: u32, kind: u32) -> u32 {
    let least = if kind == 34 { 2500 } else { 1900 };
    if speed > 0 && speed < least && speeds(kind).iter().any(|s| s.abs_diff(speed * 2) <= 2) { speed * 2 } else { speed }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Brand {
    Asus,
    Msi,
    Gigabyte,
    Asrock,
    /// Dell, HP, Lenovo, Acer…: ready-made PCs, whose BIOS rarely offers these options.
    Ready,
    Other,
}

pub fn brand(maker: &str) -> Brand {
    let m = maker.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| m.contains(w));
    if has(&["asus"]) {
        Brand::Asus
    } else if has(&["micro-star", "msi"]) {
        Brand::Msi
    } else if has(&["gigabyte"]) {
        Brand::Gigabyte
    } else if has(&["asrock"]) {
        Brand::Asrock
    } else if has(&["dell", "alienware", "hewlett", "hp", "lenovo", "acer", "huawei", "samsung", "toshiba", "medion"]) {
        Brand::Ready
    } else {
        Brand::Other
    }
}

type Text = (&'static str, &'static str);

/// Steps on this maker's BIOS for each thing it can improve.
fn steps(brand: Brand, topic: &str) -> Vec<Text> {
    let open: Text = match brand {
        Brand::Asus => ("Pulsa F7 para pasar al modo avanzado.", "Press F7 to switch to advanced mode."),
        Brand::Msi => ("Pulsa F7 para pasar al modo avanzado.", "Press F7 to switch to advanced mode."),
        Brand::Gigabyte => ("Pulsa F2 para pasar al modo avanzado.", "Press F2 to switch to advanced mode."),
        Brand::Asrock => ("Pulsa F6 para pasar al modo avanzado.", "Press F6 to switch to advanced mode."),
        _ => ("Busca una pestaña llamada Avanzado, Advanced, OC o Tweaker.", "Look for a tab called Advanced, OC or Tweaker."),
    };
    let save: Text = ("Pulsa F10 y acepta para guardar y salir.", "Press F10 and accept to save and exit.");
    let middle: Text = match (topic, brand) {
        ("ram", Brand::Asus) => ("Entra en Ai Tweaker y pon «Ai Overclock Tuner» en XMP, DOCP o EXPO.", "Open Ai Tweaker and set \"Ai Overclock Tuner\" to XMP, DOCP or EXPO."),
        ("ram", Brand::Msi) => ("Activa el botón A-XMP o EXPO de arriba y elige el Perfil 1.", "Turn on the A-XMP or EXPO button at the top and choose Profile 1."),
        ("ram", Brand::Gigabyte) => ("Entra en Tweaker y pon «Extreme Memory Profile (X.M.P.)» o «XMP/EXPO Profile» en Profile 1.", "Open Tweaker and set \"Extreme Memory Profile (X.M.P.)\" or \"XMP/EXPO Profile\" to Profile 1."),
        ("ram", Brand::Asrock) => ("Entra en OC Tweaker y elige el perfil XMP o EXPO en «Load XMP Setting» o «DRAM Profile».", "Open OC Tweaker and choose the XMP or EXPO profile in \"Load XMP Setting\" or \"DRAM Profile\"."),
        ("ram", _) => ("Busca XMP, DOCP o EXPO y elige el Perfil 1. Si no aparece, tu placa no lo permite.", "Look for XMP, DOCP or EXPO and choose Profile 1. If it is not there, your board does not allow it."),
        ("rebar", Brand::Asus) => ("Pon «Resize BAR» en On, arriba de la pantalla. Si no está: Advanced > PCI Subsystem Settings.", "Set \"Resize BAR\" to On at the top of the screen. If missing: Advanced > PCI Subsystem Settings."),
        ("rebar", Brand::Msi) => ("Settings > Advanced > PCIe/PCI Sub-system Settings: activa «Above 4G» y luego «Re-Size BAR».", "Settings > Advanced > PCIe/PCI Sub-system Settings: turn on \"Above 4G\" and then \"Re-Size BAR\"."),
        ("rebar", Brand::Gigabyte) => ("Settings > IO Ports: activa «Above 4G Decoding» y luego «Re-Size BAR Support».", "Settings > IO Ports: turn on \"Above 4G Decoding\" and then \"Re-Size BAR Support\"."),
        ("rebar", Brand::Asrock) => ("Advanced > PCI Configuration: activa «Above 4G Decoding» y «Re-Size BAR» (o C.A.M.).", "Advanced > PCI Configuration: turn on \"Above 4G Decoding\" and \"Re-Size BAR\" (or C.A.M.)."),
        ("rebar", _) => ("Busca «Above 4G Decoding» y «Re-Size BAR» y activa los dos. Si no aparecen, tu placa no lo permite.", "Look for \"Above 4G Decoding\" and \"Re-Size BAR\" and turn both on. If missing, your board does not allow it."),
        ("secure", _) => ("En Boot o Security, pon «Secure Boot» en Enabled. Si pide claves, elige «Install default keys» o «Standard».", "In Boot or Security, set \"Secure Boot\" to Enabled. If it asks for keys, choose \"Install default keys\" or \"Standard\"."),
        ("pbo", _) => ("Busca «Precision Boost Overdrive» y ponlo en Enabled o Advanced sin tocar nada más.", "Look for \"Precision Boost Overdrive\" and set it to Enabled or Advanced without touching anything else."),
        _ => ("", ""),
    };
    vec![open, middle, save]
}

fn u(v: &Value) -> u32 {
    v.as_u64().unwrap_or(0) as u32
}

fn t(v: &Value) -> &str {
    v.as_str().unwrap_or("").trim()
}

/// Turns the readings of this PC into a list of {id, state: ok|improve|info|unknown, title, now, what, gain, risk, steps}.
pub fn advise(d: &Value) -> Vec<Value> {
    let maker = brand(t(&d["board"]["Manufacturer"]));
    let empty = Vec::new();
    let sticks = d["memory"].as_array().unwrap_or(&empty);
    let mut out = Vec::new();
    let mut add = |id: &str, state: &str, title: Text, now: (String, String), what: Text, gain: Text, risk: Text, topic: &str| {
        let steps: Vec<Value> = if topic.is_empty() { vec![] } else { steps(maker, topic).into_iter().map(|(es, en)| json!([es, en])).collect() };
        out.push(json!({
            "id": id, "state": state, "title": [title.0, title.1], "now": [now.0, now.1], "what": [what.0, what.1],
            "gain": [gain.0, gain.1], "risk": [risk.0, risk.1], "steps": steps
        }));
    };
    let both = |s: String| (s.clone(), s);

    // Memory speed.
    let kind = sticks.first().map(|s| u(&s["SMBIOSMemoryType"])).unwrap_or(0);
    let now = sticks.iter().map(|s| effective(u(&s["ConfiguredClockSpeed"]), kind)).filter(|s| *s > 0).min().unwrap_or(0);
    let printed: Vec<Option<u32>> = sticks.iter().map(|s| rated(t(&s["PartNumber"]), kind)).collect();
    // Mixed sticks run at the slowest one, so one unknown stick makes the answer unknown.
    let best = if !printed.is_empty() && printed.iter().all(Option::is_some) { printed.iter().flatten().min().copied() } else { None };
    let title: Text = ("Velocidad de la memoria (XMP / EXPO)", "Memory speed (XMP / EXPO)");
    let what: Text = (
        "La memoria viene de fábrica a una velocidad baja y hay que activar en la BIOS la que pone en la caja.",
        "Memory leaves the factory at a low speed, and the one printed on the box has to be turned on in the BIOS.",
    );
    let gain: Text = ("Más FPS en juegos que dependen del procesador (Fortnite, CS2, VALORANT, Minecraft).", "More FPS in games that depend on the processor (Fortnite, CS2, VALORANT, Minecraft).");
    let risk: Text = ("Si el PC no arranca, la placa vuelve sola a la velocidad anterior tras unos intentos.", "If the PC does not start, the board goes back to the previous speed by itself after a few tries.");
    match (now, best) {
        (0, _) => add("ram", "unknown", title, ("Tu PC no informa de la velocidad.".into(), "Your PC does not report the speed.".into()), what, gain, risk, "ram"),
        (n, Some(b)) if n + 50 < b => add("ram", "improve", title, (format!("Va a {n} MT/s y puede ir a {b} MT/s."), format!("Runs at {n} MT/s and can do {b} MT/s.")), what, gain, risk, "ram"),
        (n, Some(_)) => add("ram", "ok", title, (format!("Ya va a su velocidad: {n} MT/s."), format!("Already at full speed: {n} MT/s.")), what, gain, risk, ""),
        (n, None) if (kind == 26 && n <= 2666) || (kind == 34 && n <= 4800) => add(
            "ram", "unknown", title,
            (format!("Va a {n} MT/s, la velocidad básica. Mira en la caja o en la pegatina si admite más."), format!("Runs at {n} MT/s, the basic speed. Check the box or the sticker to see if it can do more.")),
            what, gain, risk, "ram",
        ),
        (n, None) => add("ram", "ok", title, both(format!("{n} MT/s")), what, gain, risk, ""),
    }

    // Two sticks working together.
    let channel = |s: &Value| {
        let label = format!("{} {}", t(&s["BankLabel"]), t(&s["DeviceLocator"])).to_uppercase().replace(['_', '-'], " ");
        ["A", "B", "C", "D"].into_iter().find(|c| label.contains(&format!("CHANNEL {c}")) || label.contains(&format!("CHANNEL{c}")) || label.contains(&format!("DIMM {c}")) || label.contains(&format!("DIMM{c}")) || label.contains(&format!("CHA{c}")))
    };
    let mut channels: Vec<&str> = sticks.iter().filter_map(channel).collect();
    channels.sort();
    channels.dedup();
    let title: Text = ("Dos memorias a la vez (doble canal)", "Two memory sticks at once (dual channel)");
    let what: Text = ("Con dos memorias iguales en las ranuras correctas, el procesador lee de las dos a la vez.", "With two matching sticks in the right slots, the processor reads from both at once.");
    let gain: Text = ("Mucho con gráfica integrada y en juegos de procesador; mínimos de FPS más altos en el resto.", "A lot with integrated graphics and in processor-heavy games; higher FPS lows in the rest.");
    let slots: Text = ("No se arregla en la BIOS: hay que poner la memoria en las ranuras 2 y 4 con el PC apagado y desenchufado.", "The BIOS cannot fix this: the sticks go in slots 2 and 4, with the PC off and unplugged.");
    match (sticks.len(), channels.len()) {
        (0, _) => {}
        (1, _) => add("dual", "improve", title, ("Solo hay una memoria puesta. Añadir otra igual es de lo que más se nota por poco dinero.".into(), "Only one stick is installed. Adding a matching one is among the best cheap upgrades.".into()), what, gain, slots, ""),
        (_, 1) => add("dual", "improve", title, ("Las memorias están en el mismo canal: cámbialas de ranura.".into(), "The sticks share one channel: move one to another slot.".into()), what, gain, slots, ""),
        (n, c) if c >= 2 => add("dual", "ok", title, (format!("{n} memorias en doble canal."), format!("{n} sticks in dual channel.")), what, gain, slots, ""),
        (n, _) => add("dual", "unknown", title, (format!("{n} memorias. Tu PC no dice en qué canal están."), format!("{n} sticks. Your PC does not say which channel they use.")), what, gain, slots, ""),
    }

    // Resizable BAR.
    let title: Text = ("Resizable BAR (acceso completo a la gráfica)", "Resizable BAR (full access to the graphics card)");
    let what: Text = ("El procesador ve toda la memoria de la gráfica en vez de una ventana de 256 MB.", "The processor sees all the graphics memory instead of a 256 MB window.");
    let gain: Text = ("Algunos FPS más en juegos modernos con RTX 30 o Radeon RX 6000 en adelante.", "A few more FPS in modern games with RTX 30, Radeon RX 6000 or newer.");
    let risk: Text = ("Si Windows no arranca después, vuelve a la BIOS y desactívalo: tu disco usa el formato antiguo (MBR).", "If Windows does not start afterwards, go back and turn it off: your disk uses the old format (MBR).");
    let radeon = d["gpus"].as_array().is_some_and(|g| g.iter().any(|x| t(&x["Name"]).to_uppercase().contains("RADEON")));
    match d["rebar"].as_bool() {
        Some(true) => add("rebar", "ok", title, ("Activado.".into(), "On.".into()), what, gain, risk, ""),
        Some(false) => add("rebar", "improve", title, ("Desactivado.".into(), "Off.".into()), what, gain, risk, "rebar"),
        None if radeon => add(
            "rebar", "unknown", title,
            ("Compruébalo en AMD Software > Rendimiento > Ajuste: allí se llama Smart Access Memory.".into(), "Check it in AMD Software > Performance > Tuning: it is called Smart Access Memory there.".into()),
            what, gain, risk, "rebar",
        ),
        None => add("rebar", "unknown", title, ("Windows no dice si está activado en tu gráfica.".into(), "Windows does not say whether it is on for your card.".into()), what, gain, risk, "rebar"),
    }

    // Ryzen's own automatic overclock.
    let cpu = t(&d["cpu"]).to_uppercase();
    if cpu.contains("RYZEN") && !d["laptop"].as_bool().unwrap_or(false) && maker != Brand::Ready && !cpu.contains("X3D") {
        add(
            "pbo", "info",
            ("Precision Boost Overdrive (opcional)", "Precision Boost Overdrive (optional)"),
            ("Windows no puede leer si está activo.".into(), "Windows cannot read whether it is on.".into()),
            ("Deja que tu Ryzen suba más de velocidad si la temperatura se lo permite.", "Lets your Ryzen go faster when temperature allows."),
            ("Poco: unos pocos FPS en juegos de procesador.", "Small: a few FPS in processor-heavy games."),
            ("Más calor y consumo. Solo con un buen disipador; AMD no lo cubre con la garantía.", "More heat and power. Only with a good cooler; AMD does not cover it under warranty."),
            "pbo",
        );
    }

    // Secure Boot: not speed, but some games refuse to start without it.
    if let Some(on) = d["secureBoot"].as_bool() {
        add(
            "secure", if on { "ok" } else { "info" },
            ("Arranque seguro (Secure Boot)", "Secure Boot"),
            if on { ("Activado.".into(), "On.".into()) } else { ("Desactivado.".into(), "Off.".into()) },
            ("Comprueba que nada raro se cuele al encender. No cambia los FPS.", "Checks that nothing odd sneaks in at power-on. It does not change FPS."),
            ("VALORANT, Battlefield 6 y Call of Duty lo piden en Windows 11 para poder jugar.", "VALORANT, Battlefield 6 and Call of Duty ask for it on Windows 11 to let you play."),
            ("Con un disco en formato antiguo (MBR) u otro sistema instalado, el PC puede no arrancar hasta desactivarlo.", "With an old-format (MBR) disk or another system installed, the PC may not start until you turn it off."),
            if on { "" } else { "secure" },
        );
    }
    out
}

/// Reads this PC. Everything here is read-only.
pub fn read() -> Res<Value> {
    let mut d = sys::ps(
        "$b = Get-CimInstance Win32_BIOS; $m = Get-CimInstance Win32_BaseBoard; \
         $sb = (Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\SecureBoot\\State' -ErrorAction SilentlyContinue).UEFISecureBootEnabled; \
         ConvertTo-Json -Compress -Depth 4 -InputObject @{ \
           memory = @(Get-CimInstance Win32_PhysicalMemory | Select-Object Manufacturer,PartNumber,Speed,ConfiguredClockSpeed,SMBIOSMemoryType,BankLabel,DeviceLocator,Capacity); \
           bios = @{ version = $b.SMBIOSBIOSVersion; date = $(if ($b.ReleaseDate) { $b.ReleaseDate.ToString('yyyy-MM-dd') }) }; \
           board = $m | Select-Object Manufacturer,Product; \
           gpus = @(Get-CimInstance Win32_VideoController | Select-Object Name); \
           secureBoot = $(if ($null -ne $sb) { [bool]$sb }); \
           uefi = (Test-Path 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\SecureBoot') }",
        60,
    )?;
    d["cpu"] = json!(crate::monitor::cpu_model());
    d["laptop"] = json!(crate::native::has_battery());
    d["rebar"] = json!(crate::nvidia::rebar());
    d["items"] = json!(advise(&d));
    d["ready"] = json!(brand(t(&d["board"]["Manufacturer"])) == Brand::Ready);
    Ok(d)
}

/// What to compare after coming back from the BIOS.
pub fn footprint(d: &Value) -> Value {
    let state = |id: &str| d["items"].as_array().and_then(|a| a.iter().find(|i| i["id"] == id)).map(|i| i["state"].clone()).unwrap_or(Value::Null);
    json!({ "ram": state("ram"), "rebar": state("rebar"), "secure": state("secure") })
}

/// Things that were off before the visit and are on now.
pub fn improved(before: &Value, now: &Value) -> Vec<&'static str> {
    ["ram", "rebar", "secure"].into_iter().filter(|k| !before[*k].is_null() && before[*k] != "ok" && now[*k] == "ok").collect()
}

/// Restarts straight into the BIOS screen (UEFI only: Windows refuses on old ones and says so).
pub fn restart_into() -> Res<()> {
    sys::run(&sys::system32().join("shutdown.exe"), &["/r", "/fw", "/t", "5"], Duration::from_secs(20)).map(|_| ()).map_err(|_| "bios-restart".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rated_speed_from_the_part_number() {
        for (part, kind, speed) in [
            ("TEAMGROUP-UD4-3200  ", 26, Some(3200)),
            ("CMK16GX4M2B3200C16", 26, Some(3200)),
            ("F4-3600C16-8GVKC", 26, Some(3600)),
            ("F5-6000J3038F16G", 34, Some(6000)),
            ("KF432C16BB/8", 26, Some(3200)),
            ("KF560C36-16", 34, Some(6000)),
            ("HX426C16FB3/8", 26, Some(2666)),
            ("BL8G36C16U4B.M8FE1", 26, Some(3600)),
            ("CT8G4DFRA32A", 26, None),
            ("PSD48G320081", 26, None),
            ("", 26, None),
        ] {
            assert_eq!(rated(part, kind), speed, "{part}");
        }
    }

    fn pc(speed: u32, part: &str, labels: &[&str]) -> Value {
        let sticks: Vec<Value> = labels.iter().map(|l| json!({ "PartNumber": part, "ConfiguredClockSpeed": speed, "SMBIOSMemoryType": 26, "BankLabel": l, "DeviceLocator": "DIMM 1" })).collect();
        json!({ "memory": sticks, "board": { "Manufacturer": "Gigabyte Technology Co., Ltd." }, "gpus": [{ "Name": "AMD Radeon RX 7600" }], "cpu": "AMD Ryzen 5 5500", "secureBoot": true })
    }

    fn state(d: &Value, id: &str) -> String {
        advise(d).iter().find(|i| i["id"] == id).map(|i| i["state"].as_str().unwrap().to_string()).unwrap_or_default()
    }

    #[test]
    fn memory_below_its_speed_is_reported() {
        let ab = ["P0 CHANNEL A", "P0 CHANNEL B"];
        assert_eq!(state(&pc(2133, "F4-3200C16", &ab), "ram"), "improve");
        assert_eq!(state(&pc(3200, "F4-3200C16", &ab), "ram"), "ok");
        assert_eq!(state(&pc(1600, "F4-3200C16", &ab), "ram"), "ok"); // reported as the real clock
        assert_eq!(state(&pc(2400, "mystery", &ab), "ram"), "unknown");
        let steps = advise(&pc(2133, "F4-3200C16", &ab))[0]["steps"].as_array().unwrap().len();
        assert_eq!(steps, 3);
    }

    #[test]
    fn channels() {
        assert_eq!(state(&pc(3200, "x", &["P0 CHANNEL A", "P0 CHANNEL B"]), "dual"), "ok");
        assert_eq!(state(&pc(3200, "x", &["P0 CHANNEL A"]), "dual"), "improve");
        assert_eq!(state(&pc(3200, "x", &["P0 CHANNEL A", "P0 CHANNEL A"]), "dual"), "improve");
        assert_eq!(state(&pc(3200, "x", &["BANK 0", "BANK 1"]), "dual"), "unknown");
    }

    #[test]
    fn every_item_explains_itself_in_both_languages() {
        for item in advise(&pc(2133, "F4-3200C16", &["P0 CHANNEL A"])) {
            for field in ["title", "now", "what", "gain", "risk"] {
                assert!(item[field].as_array().unwrap().iter().all(|x| !x.as_str().unwrap().is_empty()), "{} {field}", item["id"]);
            }
        }
    }

    #[test]
    fn a_visit_shows_only_what_improved() {
        let before = json!({ "ram": "improve", "rebar": "unknown", "secure": "ok" });
        let now = json!({ "ram": "ok", "rebar": "unknown", "secure": "ok" });
        assert_eq!(improved(&before, &now), vec!["ram"]);
    }

    #[test]
    fn brands() {
        assert_eq!(brand("ASUSTeK COMPUTER INC."), Brand::Asus);
        assert_eq!(brand("Micro-Star International Co., Ltd."), Brand::Msi);
        assert_eq!(brand("Dell Inc."), Brand::Ready);
        assert_eq!(brand("Colorful"), Brand::Other);
    }
}

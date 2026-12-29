//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! A configuration as a short text anyone can paste anywhere. It carries only numbers that point at
//! this program's own catalog (which optimizations, which game level, which processor mode): never a
//! file, a path, a command or anything about the PC it came from, so a code from a stranger can do
//! nothing the user could not already do with a click.

use crate::{catalog, cpu, gameconfig};
use serde_json::{json, Value};

/// One bit per optimization. Only ever add at the end: moving one would change old codes.
#[rustfmt::skip]
pub const ORDER: &[&str] = &[
    "power-plan", "game-mode", "game-dvr", "menu-delay", "windowed-flip", "startup-delay", "mouse-precision", "foreground-boost", "mmcss-games",
    "network-throttling", "nagle", "nic-power", "delivery-optimization", "hags", "visual-effects", "timer-resolution", "telemetry", "background-apps",
    "fullscreen-dvr-policy", "qos-games", "mpo-off", "sysmain", "search-indexer", "xbox-services", "core-parking", "usb-pcie", "power-throttling",
    "gpu-ulps", "memory-integrity-off", "widgets-off", "edge-background-off", "search-indexer-off", "transparency-off", "ads-off", "setup-nags-off",
    "bing-search-off", "copilot-recall-off", "activity-history-off", "sticky-keys-off", "keyboard-fast", "game-bar-button-off", "no-auto-reboot",
    "drivers-from-update-off", "vrr-windowed", "disk-sleep-off", "wifi-power-max", "ntfs-last-access", "fast-startup-off", "leftover-services",
    "error-reporting-off", "print-spooler-off", "nv-power-max", "nv-shader-cache", "nv-low-latency", "nv-texture-perf", "nv-threaded",
];

/// Games a code can name (their number is the position plus one). Only ever add at the end.
pub const GAMES: &[&str] = &[
    "minecraft", "fortnite", "palworld", "marvel-rivals", "the-finals", "dead-by-daylight", "pubg", "satisfactory", "ark", "cs2", "apex", "gta5", "gta5-enhanced", "rocket-league", "roblox",
];

const PREFIX: &str = "BEAR2";
const VERSION: u8 = 1;
/// Crockford's alphabet: no I, L, O or U, so a code survives being read aloud or copied by hand.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Config {
    pub game: Option<String>,
    pub level: Option<usize>,
    pub cpu: Option<String>,
    pub tweaks: Vec<String>,
    /// It was made by a newer version and has things this one does not know.
    pub newer: bool,
}

fn crc16(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xFFFF, |mut crc, b| {
        crc ^= (*b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
        }
        crc
    })
}

pub fn encode(c: &Config) -> String {
    let game = c.game.as_deref().and_then(|g| GAMES.iter().position(|x| *x == g)).map(|i| i as u8 + 1).unwrap_or(0);
    let level = c.level.map(|l| l as u8 + 1).unwrap_or(0);
    let mode = c.cpu.as_deref().and_then(|m| cpu::MODES.iter().position(|x| x.0 == m)).map(|i| i as u8 + 1).unwrap_or(0);
    let mut mask = vec![0u8; ORDER.len().div_ceil(8)];
    for id in &c.tweaks {
        if let Some(i) = ORDER.iter().position(|x| x == id) {
            mask[i / 8] |= 1 << (i % 8);
        }
    }
    while mask.last() == Some(&0) {
        mask.pop();
    }
    let mut bytes = vec![VERSION, game, level | mode << 2];
    bytes.extend(mask);
    bytes.extend(crc16(&bytes).to_be_bytes());
    let (mut text, mut hold, mut bits) = (String::new(), 0u32, 0);
    for b in bytes {
        hold = hold << 8 | b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            text.push(ALPHABET[(hold >> bits & 31) as usize] as char);
        }
    }
    if bits > 0 {
        text.push(ALPHABET[(hold << (5 - bits) & 31) as usize] as char);
    }
    let groups: Vec<String> = text.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
    format!("{PREFIX}-{}", groups.join("-"))
}

/// Reads a code. Errors: "code-invalid" (not one of ours or mistyped).
pub fn decode(text: &str) -> Result<Config, String> {
    let bad = || "code-invalid".to_string();
    let clean: String = text.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    let body = clean.strip_prefix(PREFIX).filter(|b| (8..=120).contains(&b.len())).ok_or_else(bad)?;
    let (mut bytes, mut hold, mut bits) = (Vec::new(), 0u32, 0);
    for c in body.bytes() {
        let c = match c {
            b'O' => b'0',
            b'I' | b'L' => b'1',
            other => other,
        };
        let v = ALPHABET.iter().position(|a| *a == c).ok_or_else(bad)? as u32;
        hold = hold << 5 | v;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes.push((hold >> bits) as u8);
            hold &= (1 << bits) - 1;
        }
    }
    if hold != 0 || bytes.len() < 5 {
        return Err(bad());
    }
    let (data, crc) = bytes.split_at(bytes.len() - 2);
    if crc16(data).to_be_bytes() != crc {
        return Err(bad());
    }
    let (game, level, mode) = (data[1] as usize, (data[2] & 3) as usize, (data[2] >> 2 & 3) as usize);
    let mut c = Config { newer: data[0] > VERSION || game > GAMES.len() || data[2] >> 4 != 0, ..Default::default() };
    c.game = game.checked_sub(1).and_then(|i| GAMES.get(i)).map(|g| g.to_string());
    c.level = level.checked_sub(1);
    c.cpu = mode.checked_sub(1).and_then(|i| cpu::MODES.get(i)).map(|m| m.0.to_string());
    for (at, byte) in data[3..].iter().enumerate() {
        for bit in 0..8 {
            if byte & 1 << bit != 0 {
                match ORDER.get(at * 8 + bit) {
                    Some(id) => c.tweaks.push(id.to_string()),
                    None => c.newer = true,
                }
            }
        }
    }
    Ok(c)
}

/// The first code inside a longer text (a GitHub post), if there is a valid one.
pub fn find(text: &str) -> Option<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|w| w.len() >= PREFIX.len() && w[..PREFIX.len()].eq_ignore_ascii_case(PREFIX))
        .find_map(|w| decode(w.trim_end_matches('-')).ok())
        .map(|c| encode(&c))
}

/// Things nobody should get from a stranger, besides the ones under review: they can leave something
/// not working or they only help some PCs. They are listed so the user can turn them on by hand.
const BY_HAND: &[&str] = &["print-spooler-off", "drivers-from-update-off", "search-indexer-off", "xbox-services", "mpo-off", "gpu-ulps"];

pub fn allowed(id: &str) -> bool {
    !catalog::REVIEW.contains(&id) && !BY_HAND.contains(&id) && ORDER.contains(&id)
}

/// What the page shows before applying a code.
pub fn preview(c: &Config) -> Value {
    let (yes, no): (Vec<&String>, Vec<&String>) = c.tweaks.iter().partition(|id| allowed(id));
    json!({
        "code": encode(c), "game": c.game, "level": c.level.map(|l| gameconfig::LEVELS[l]), "cpu": c.cpu,
        "tweaks": yes, "skipped": no, "newer": c.newer
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Config {
        Config { game: Some("fortnite".into()), level: Some(2), cpu: Some("rapido".into()), tweaks: vec!["power-plan".into(), "ads-off".into(), "nv-threaded".into()], newer: false }
    }

    #[test]
    fn round_trip() {
        let code = encode(&sample());
        assert!(code.starts_with("BEAR2-") && code.len() < 60, "{code}");
        assert_eq!(decode(&code).unwrap(), sample());
        assert_eq!(decode(&format!("  {}\n", code.to_lowercase())).unwrap(), sample());
        assert_eq!(decode(&encode(&Config::default())).unwrap(), Config::default());
        let all = Config { tweaks: ORDER.iter().map(|s| s.to_string()).collect(), ..Default::default() };
        assert_eq!(decode(&encode(&all)).unwrap(), all);
    }

    #[test]
    fn a_typo_never_becomes_another_configuration() {
        let code = encode(&sample());
        for i in 6..code.len() {
            if code.as_bytes()[i] == b'-' {
                continue;
            }
            for wrong in ["7", "K"] {
                let mut typo = code.clone();
                typo.replace_range(i..i + 1, wrong);
                if typo != code {
                    assert!(decode(&typo).is_err(), "{typo}");
                }
            }
        }
        for junk in ["", "BEAR2", "BEAR2-", "hola", "BEAR2-ÑÑÑÑ-ÑÑÑÑ", "BEAR2-0000-0000-0000"] {
            assert!(decode(junk).is_err(), "{junk}");
        }
    }

    #[test]
    fn every_optimization_has_a_place_in_the_code() {
        for t in catalog::tweaks() {
            assert!(ORDER.contains(&t.id), "{} is missing at the end of ORDER", t.id);
        }
        assert!(BY_HAND.iter().chain(ORDER).all(|id| catalog::tweaks().iter().any(|t| t.id == *id)));
        assert!(ORDER.iter().collect::<std::collections::HashSet<_>>().len() == ORDER.len());
        // The first ones are fixed for ever.
        assert_eq!((ORDER[0], ORDER[1]), ("power-plan", "game-mode"));
    }

    #[test]
    fn codes_from_strangers_cannot_weaken_the_pc() {
        let c = Config { tweaks: vec!["memory-integrity-off".into(), "print-spooler-off".into(), "nagle".into(), "visual-effects".into()], ..Default::default() };
        let p = preview(&c);
        assert_eq!(p["tweaks"], json!(["visual-effects"]));
        assert_eq!(p["skipped"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn a_code_is_found_inside_a_post() {
        let code = encode(&sample());
        assert_eq!(find(&format!("Va genial en mi 1650!\n\n`{code}`\n<script>x</script>")), Some(code));
        assert_eq!(find("sin código ñ BEAR"), None);
    }
}

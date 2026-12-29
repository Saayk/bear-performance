//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Configurations people share. They are ordinary public posts in this project's GitHub page: reading
//! them needs no account, publishing opens the browser with the post already written and the user sends
//! it with their own account. This program has no server, no key and no access to anyone's account.

use crate::codes::{self, Config};
use crate::sys::Res;
use crate::updates;
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const MARK: &str = "[Config]";

/// Ready-made ones, so the page is never empty. Nobody has measured these: the page says so.
pub fn starters() -> Vec<Value> {
    let make = |es: &str, en: &str, game: &str, level: usize, cpu: &str, profile: &str| {
        let tweaks = crate::profiles::find(profile).map(|p| p.tweaks.iter().filter(|t| codes::allowed(t)).map(|t| t.to_string()).collect()).unwrap_or_default();
        let config = Config { game: Some(game.into()), level: Some(level), cpu: Some(cpu.into()), tweaks, newer: false };
        json!({ "title": [es, en], "by": "Bear Performance", "own": true, "preview": codes::preview(&config) })
    };
    vec![
        make("Fortnite en un PC humilde", "Fortnite on a low-end PC", "fortnite", 2, "rapido", "humilde"),
        make("Minecraft al máximo de FPS", "Minecraft at top FPS", "minecraft", 2, "rapido", "galactico"),
        make("CS2 competitivo", "Competitive CS2", "cs2", 1, "rapido", "competitivo"),
        make("GTA V fluido sin verse mal", "Smooth GTA V that still looks good", "gta5", 0, "equilibrado", "imagen"),
        make("Roblox en un portátil", "Roblox on a laptop", "roblox", 1, "equilibrado", "portatil"),
        make("Rocket League sin tirones", "Rocket League without stutter", "rocket-league", 1, "rapido", "competitivo"),
    ]
}

/// One line of plain text, short, without control characters.
fn plain(text: &str, most: usize) -> String {
    let line: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(most).collect()
}

/// Turns GitHub's list of posts into entries. Anything without a valid code is left out.
pub fn entries(posts: &Value) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    posts
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["pull_request"].is_null())
        .filter_map(|p| {
            let body = p["body"].as_str().unwrap_or("");
            let title = p["title"].as_str().unwrap_or("");
            let code = codes::find(body).or_else(|| codes::find(title))?;
            let preview = codes::preview(&codes::decode(&code).ok()?);
            let number = p["number"].as_u64()?;
            if !seen.insert(code) {
                return None;
            }
            // "PC: …" is the line our own form writes.
            let pc = body.lines().find_map(|l| l.trim().strip_prefix("PC:")).map(|l| plain(l, 120));
            let name = plain(title.trim_start_matches(MARK), 90);
            Some(json!({
                "title": [name, name], "by": plain(p["user"]["login"].as_str().unwrap_or(""), 40), "own": false, "pc": pc,
                "likes": p["reactions"]["+1"].as_u64().unwrap_or(0), "number": number, "created": p["created_at"], "preview": preview
            }))
        })
        .collect()
}

static CACHE: Mutex<Option<(Instant, Vec<Value>)>> = Mutex::new(None);

/// Shared configurations, most liked first. GitHub allows few requests an hour, so they are kept 10 minutes.
pub fn fetch(again: bool) -> Res<Vec<Value>> {
    let wait = Duration::from_secs(if again { 60 } else { 600 });
    if let Some((at, list)) = CACHE.lock().unwrap().as_ref() {
        if at.elapsed() < wait {
            return Ok(list.clone());
        }
    }
    let posts = updates::api(&format!("/repos/{}/issues?state=open&per_page=100&sort=created", updates::REPO)).map_err(|_| "community-offline".to_string())?;
    let mut list = entries(&posts);
    list.sort_by_key(|e| std::cmp::Reverse(e["likes"].as_u64().unwrap_or(0)));
    *CACHE.lock().unwrap() = Some((Instant::now(), list.clone()));
    Ok(list)
}

fn escape(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The GitHub page with the post already written. The user reads it and decides whether to send it.
pub fn publish_url(title: &str, pc: &str, code: &str, english: bool) -> Res<String> {
    let code = codes::encode(&codes::decode(code)?);
    let title = plain(title, 80);
    if title.is_empty() {
        return Err("title-missing".into());
    }
    let how = if english { "Paste the code in Bear Performance > Community > Use a code." } else { "Pega el código en Bear Performance > Comunidad > Usar un código." };
    let pc = plain(pc, 120);
    let pc = if pc.is_empty() { String::new() } else { format!("PC: {pc}\n\n") };
    let body = format!("{pc}```\n{code}\n```\n\n{how}\n");
    Ok(format!("https://github.com/{}/issues/new?title={}&body={}", updates::REPO, escape(&format!("{MARK} {title}")), escape(&body)))
}

pub fn post_url(number: u64) -> String {
    format!("https://github.com/{}/issues/{number}", updates::REPO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starters_have_valid_codes_and_nothing_blocked() {
        for s in starters() {
            let code = s["preview"]["code"].as_str().unwrap();
            assert!(codes::decode(code).is_ok());
            assert!(s["preview"]["skipped"].as_array().unwrap().is_empty() && !s["preview"]["tweaks"].as_array().unwrap().is_empty());
        }
    }

    #[test]
    fn only_posts_with_a_code_are_listed_and_as_plain_text() {
        let code = starters()[0]["preview"]["code"].as_str().unwrap().to_string();
        let posts = json!([
            { "number": 1, "title": "No me abre", "body": "ayuda", "user": { "login": "a" } },
            { "number": 2, "title": "[Config] Mi\nFortnite", "body": format!("PC: GTX 1650, i3\n\n```\n{code}\n```"), "user": { "login": "b" }, "reactions": { "+1": 4 }, "created_at": "2026-12-01" },
            { "number": 3, "title": "copia", "body": code, "user": { "login": "c" } },
            { "number": 4, "title": "x", "body": code, "pull_request": {}, "user": { "login": "d" } },
        ]);
        let list = entries(&posts);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["title"][0], "Mi Fortnite");
        assert_eq!((list[0]["pc"].as_str(), list[0]["likes"].as_u64()), (Some("GTX 1650, i3"), Some(4)));
        assert!(entries(&json!({ "message": "rate limit" })).is_empty());
    }

    #[test]
    fn the_post_is_escaped() {
        let code = starters()[1]["preview"]["code"].as_str().unwrap().to_string();
        let url = publish_url("Ñandú & más?", "RX 7600 #1", &code, false).unwrap();
        assert!(url.starts_with("https://github.com/Saayk/bear-performance/issues/new?title=%5BConfig%5D%20%C3%91and"), "{url}");
        assert!(!url.contains(' ') && !url.contains('#') && url.matches('&').count() == 1, "{url}");
        assert!(publish_url("", "", &code, false).is_err() && publish_url("a", "", "nada", false).is_err());
    }
}

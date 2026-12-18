# Bear Performance 0.5.2 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship 0.5.2: robust start/exit/uninstall, no background cost while playing, laptop-aware and better-explained tweaks, per-game and general profiles from real guides, a saved PC analysis with reasoned recommendations, reliable "add game", new welcome/tour.

**Architecture:** Keep the existing Rust (Tauri 2) engine/catalog/boost layers. Add two pure, unit-tested modules (`advisor.rs` for PC analysis rules, `profiles.rs` for profile data and resolution), thin Tauri commands in `lib.rs`, and one new React page (`Profiles.jsx`). Profiles apply through the existing `Engine::apply` / `apply_custom`, so restore keeps working.

**Tech Stack:** Rust 1.100, Tauri 2, rusqlite, winreg, React 19, Vite 8, NSIS installer hooks.

**Spec:** `docs/superpowers/specs/2026-12-17-bear-performance-0.5.2-design.md`

## Global Constraints
- Version `0.5.2` in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, README.
- Bilingual: every user-facing string has `es` and `en`.
- Saved-change format (`tweak_changes` rows `[{op, prior, result}]`) must stay restorable; no destructive migrations.
- No new crates. No injection. No `Image File Execution Options` writes for anti-cheat games (VALORANT, Fortnite, Apex, Warzone/CoD, Rainbow Six, Overwatch 2, Marvel Rivals, THE FINALS).
- Never lower performance on purpose; everything reversible.
- Commits: never add Co-Authored-By / "Generated with" lines unless the system attribution asks; commit only when the user asks.

## Review Focus
- Standard (non-admin) user or declined UAC: app must still open, show a banner and a working "Reiniciar como administrador" button.
- Laptop on battery: no Ultimate plan, no DC-side 100 % processor state.
- Game added twice / as `.lnk` / non-`.exe` file / a path that no longer exists: clear message, no duplicate.
- Uninstall while the app is running or the startup task exists: both handled.
- Hardware changed since last analysis: re-analysis offered, old memory not trusted.

---

### Task 1: Start model — never fail to open, elevate on demand
**Files:** Modify `src-tauri/build.rs`, `src-tauri/app.manifest`, `src-tauri/src/native.rs`, `src-tauri/src/lib.rs`, `ui/src/main.jsx`, `ui/src/ui.jsx`.
**Interfaces:** Produces `native::relaunch_elevated(wait_pid: u32) -> bool`, command `relaunch_admin() -> Res<()>`, CLI arg `--wait-pid <n>`.
- [ ] Manifest level is always `asInvoker`. In `run()`, before the Builder, parse `--wait-pid` and wait (≤10 s) for that process to exit (so single-instance does not hand over to the old one).
- [ ] At startup in release, if not admin and not `--no-elevate`: call `relaunch_elevated(std::process::id())`; on success exit(0); on failure/decline continue in limited mode.
- [ ] `relaunch_admin` command does the same on demand; UI banner (replaces the "ábrelo como administrador" text) gets a button calling it.
- [ ] Test (`native`): `elevated_args_quote_path` — building the ShellExecute params for a path with spaces yields `--wait-pid 123` and no unquoted path. Run `cargo test --lib`.

### Task 2: Real off switch, exit, uninstall
**Files:** Modify `src-tauri/src/lib.rs`, `src-tauri/src/store.rs`, `src-tauri/tauri.conf.json`, `ui/src/main.jsx`, `ui/src/pages/Settings.jsx`; Create `src-tauri/nsis/hooks.nsh`.
**Interfaces:** Produces commands `quit_app()`, `shutdown_app(restore: bool)`; CLI `--cleanup [--restore]` (headless: removes startup task, optionally `engine.restore_all()`, exits).
- [ ] `tray` default becomes `false` (existing saved prefs untouched); closing with tray off exits; first time hiding to tray shows a notification.
- [ ] Title bar gets a power menu: "Salir por completo" and "Apagar y salir" (confirm dialog; stops boost, ETW, crosshair, deletes the task, optional restore-all).
- [ ] NSIS hook `NSIS_HOOK_PREUNINSTALL`: `taskkill /F /IM` the exe, `schtasks /Delete /TN "Bear Performance" /F`, MessageBox YESNO → run `--cleanup --restore`. Registered via `bundle.windows.nsis.installerHooks`.
- [ ] Test (`store`): `tray_defaults_off`. Run `cargo test --lib`.

### Task 3: No background cost while playing
**Files:** Modify `src-tauri/src/monitor.rs`, `src-tauri/src/fps.rs`, `src-tauri/src/lib.rs` (spot_loop).
**Interfaces:** Produces `monitor::touch()` (called by `live()`), `fps::idle_secs() -> u64`, `fps::stop_if_idle(max_secs: u64)`.
- [ ] `monitor::background` samples only if `live()` was called in the last 10 s and no fullscreen non-own window is in front; otherwise sleeps.
- [ ] `spot_loop`: start ETW only when a fullscreen, non-excluded foreground app exists or the UI/measurement uses it; `stop_if_idle(60)` otherwise and never while recording.
- [ ] Test (`fps`): `idle_tracking` — after `touch_use()` `idle_secs()==0`; stop_if_idle does nothing while `recording` is set.

### Task 4: Laptop-aware and revised tweaks
**Files:** Modify `src-tauri/src/native.rs` (`has_battery() -> bool` via GetSystemPowerStatus), `src-tauri/src/engine.rs`, `src-tauri/src/catalog.rs`, `src-tauri/src/store.rs` (`gameDscp` bool pref, default false), `src-tauri/src/lib.rs`.
**Interfaces:** `catalog::game_ops(path: &str, dscp: bool, ifeo: bool) -> Vec<Value>`; `catalog::anti_cheat(exe: &str) -> bool`; engine marks `powerSetting` ops `acOnly` on battery PCs; `Engine::performance_plan` prefers `PLAN_HIGH` on battery PCs.
- [ ] `hags`, `fullscreen-dvr-policy`, `qos-games` → `recommended:false`; on battery PCs `power-throttling`, `core-parking`, `usb-pcie` report `recommended:false` in `status()`.
- [ ] `game_ops` omits QoS rows unless `dscp`, omits the IFEO priority row when `!ifeo`; callers pass `ifeo = !anti_cheat(exe)`.
- [ ] Tests: `anti_cheat_games_get_no_ifeo`, `dscp_is_opt_in`, `acOnly_keeps_dc_value` (pure helper). Run `cargo test --lib`.

### Task 5: Explain every tweak
**Files:** Modify `src-tauri/src/catalog.rs` (field `detail: [&str; 2]` per tweak, es/en: what it changes, who it helps, the cost), `src-tauri/src/engine.rs` (`status()` emits `detail`), `ui/src/pages/Optimize.jsx` (expandable "¿Qué hace exactamente?").
- [ ] Test: `every_tweak_has_detail` — all tweaks have non-empty es/en detail.

### Task 6: Adding games that works
**Files:** Modify `src-tauri/src/games.rs`, `src-tauri/src/native.rs` (`windowed_pids()`), `src-tauri/src/lib.rs`, `ui/src/pages/Gaming.jsx`.
**Interfaces:** `games::resolve_lnk(path) -> Option<String>`, `games::infer_launch(exe_path) -> Option<String>`, `Found.root: String`; commands `add_game_path(path: String) -> Res<Value>` (returns `{status: "added"|"duplicate"|"not-exe"|"missing", view}`), `add_game_folder()`, `running_apps() -> Value`.
- [ ] `add_game` dialog gets `.set_parent(main window)`; filter exe+lnk; every outcome returns a status the UI toasts.
- [ ] Drag & drop of files onto the Games page calls `add_game_path`.
- [ ] Test: `infer_launch_matches_steam_root` (temp dir with fake `steamapps\appmanifest_1.acf` + `common\X\x.exe` → `steam://rungameid/1`).

### Task 7: PC analysis and memory (advisor)
**Files:** Create `src-tauri/src/advisor.rs`; Modify `src-tauri/src/store.rs` (table `pc_profile(id=1, json, analyzed_at)`), `src-tauri/src/lib.rs`.
**Interfaces:** `advisor::Specs { cpu, cores, ram_gb, gpus: Vec<String>, laptop, ssd, wifi, win11, hvci_on }`; `advisor::advise(&Specs) -> Analysis { tier, profile_id, reasons: Vec<Reason{es,en,tweak_ids}>, fingerprint }`; commands `analyze_pc() -> Res<Value>` (reads hardware, saves, returns), `pc_profile() -> Value` (saved or null).
- [ ] Tests: `laptop_gets_portable_profile`, `hdd_recommends_sysmain`, `low_ram_lowers_tier`, `fingerprint_changes_with_gpu`.

### Task 8: Profiles
**Files:** Create `src-tauri/src/profiles.rs`; Modify `src-tauri/src/lib.rs`.
**Interfaces:** `profiles::all() -> Vec<Profile>` with `{id, kind: general|game, names, exes, tweaks: Vec<&str>, boost: [...], advice: Vec<Advice{es,en,source_title,source_url}>, anti_cheat}`; commands `profiles_list() -> Value` (adds per-profile `installed_path`, `applied`), `apply_profile(id)`, `restore_profile(id)` (restores what it applied, stored in `engine_memory` `profile:<id>`).
- [ ] General: seguro, competitivo, maximo, portatil. Games: Fortnite, VALORANT, CS2, Apex, Warzone/CoD, League of Legends, Minecraft, GTA V, Rainbow Six Siege, Overwatch 2, Rust, Roblox. Every advice has a source URL from the research list in the spec.
- [ ] Tests: `profiles_ids_unique`, `every_game_advice_has_https_source`, `general_profiles_only_reference_real_tweaks`.

### Task 9: UI — Profiles page, welcome analysis, tour, polish
**Files:** Create `ui/src/pages/Profiles.jsx`; Modify `ui/src/main.jsx` (nav + DEFAULTS incl. `gameDscp`), `ui/src/Welcome.jsx` (analysis step shows specs + recommended profile + reasons; tour includes Profiles), `ui/src/pages/Overview.jsx` ("Tu PC" card from memory), `ui/src/pages/Settings.jsx` (`gameDscp`), `ui/src/mock.js`, `ui/src/styles.css`.
- [ ] Verify with `npm run build:ui` and the mock in the browser (screenshots of Profiles, Welcome, Games).

### Task 10: Release hygiene and verification
**Files:** Modify `package.json`, `Cargo.toml`, `tauri.conf.json`, `README.md`.
- [ ] Bump versions; README "Novedades 0.5.2". Run `cargo test --lib`, `cargo clippy` if available, `npm run build:ui`. Report what could not be tested (real tweaks, installer, UAC). Folder rename `realopt-src` → `bear-performance` is done by the user after closing the session (Windows locks the working directory).

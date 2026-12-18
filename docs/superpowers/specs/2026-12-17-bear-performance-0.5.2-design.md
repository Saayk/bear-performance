# Bear Performance 0.5.2 — design

Status: approved by the user in chat ("Sí, adelante") on 2026-12-17.

## Intent
Users report: the app does not start "as administrator", ping sometimes rises, FPS sometimes does not improve, some buttons do nothing, a game `.exe` added by hand does not stick, and it "is always active" and cannot be uninstalled or switched off. The owner (Saayk) wants a "mega update" that fixes these, explains every option, adds per-game profiles from real guides, adapts to the PC on first run (and remembers it), and keeps the UI. Everything stays reversible and only ever aims at *more* FPS / less latency.

## Goals
1. App always opens; admin is requested once and gracefully (manifest `asInvoker` + self-elevation with fallback to a limited mode and an "Reiniciar como administrador" button).
2. Real off switch: "Salir por completo", "Apagar y salir" (stops Game Boost, ETW, crosshair, removes the startup task, optional restore-all), and an NSIS uninstall hook that kills the app, removes the scheduled task and offers to undo the changes.
3. No background cost while playing: monitor polling (nvidia-smi, WMI/PowerShell) only while the window is visible and no fullscreen game is in front; ETW FPS session only started on demand (FPS page, measuring, or a fullscreen candidate), stopped after idle.
4. Laptop-aware tweaks (battery detected): High performance plan instead of Ultimate, AC-only processor/USB/PCIe settings, power throttling off not recommended. DSCP 46 per game becomes opt-in (`gameDscp`, default off). HAGS and "true exclusive fullscreen" stop being default-recommended.
5. Every tweak gets a longer explanation: what it changes exactly, who it helps, the cost.
6. **Profiles page**: general profiles (Seguro, Competitivo, Máximo, Portátil) and per-game profiles (Fortnite, VALORANT, CS2, Apex, Warzone/CoD, League of Legends, Minecraft, GTA V, Rainbow Six, Overwatch 2, Rust, Roblox…). A profile lists every step it will do (Windows tweaks, per-game GPU/fullscreen/priority, Game Boost options) and in-game advice, each advice with its source link. Applying and restoring a profile is one action.
7. **PC analysis + memory**: first run (and "Re-analizar") reads CPU/GPU(s)/RAM/disk/laptop/Windows build/network type, saves a PC profile in SQLite, recommends a profile with reasons, and notices when hardware changes.
8. Adding games: `.exe`, `.lnk`, folder, drag & drop, pick from open apps; file dialog parented to the app window (it could hide behind it before); always report what happened; infer Steam/Epic launcher for manually added games so Play works.
9. New welcome (analysis step) and tour; UI polish; docs/README/version 0.5.2.

## Non-goals / anti-goals
- Nothing that lowers performance for "safety" and nothing irreversible. No kernel drivers, no injection, no touching anti-cheat processes.
- No in-game config file editing (INI/CFG) in this release; in-game settings are advice with sources.
- No new third-party dependencies.

## Constraints
- Rust + Tauri 2 backend, React 19 + Vite UI, SQLite; Windows only; bilingual ES/EN.
- Registry/engine format of saved changes must stay compatible (old saved rows stay restorable).
- Cannot run system tweaks on the dev machine during testing: verify with `cargo test`, `cargo check`, and the browser mock for the UI.
- Anti-cheat games (VALORANT/Vanguard, Fortnite/EAC, Apex/EAC, CoD/Ricochet, R6/BattlEye): no `Image File Execution Options` write (no vendor statement found that it is safe); priority is applied at runtime by Game Boost instead.

## Approaches considered
- A. Patch bugs only. Rejected: does not deliver profiles, analysis or off switch.
- B. Incremental refactor on the existing architecture (new modules `advisor.rs`, `profiles.rs`, `power.rs` pieces; new UI page). **Chosen.**
- C. Rewrite. Rejected: risk, and the engine/restore design is sound.

## Research (sources used for profile advice)
Epic Fortnite FPS help; Intel Fortnite guide; EA Apex help (+fps_max, lowest settings; -high is community-only and "less stable"); Riot League FPS troubleshooting (cap, vsync off, GPU profile conflicts); CS2 guides csdb.gg / refrag.gg (minimal launch options, most CS:GO ones dead); Valorant has no launch options; Microsoft notes Ultimate Performance is not for battery systems; Minecraft GC/heap guides (4–6 GB heap). Vendor-marketing figures are not used.

## Left to the builder
Exact wording of explanations; UI layout of the Profiles page; unit tests for the advisor rules and profile resolution.

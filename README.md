<p align="center"><img src="assets/logo.png" width="120" alt="Bear Performance"></p>

<h1 align="center">Bear Performance</h1>
<p align="center">Optimizador de Windows para gaming · Windows optimization for gaming<br>by <b>Bear Client</b> · MIT</p>

---

**ES** — Bear Performance ajusta Windows para jugar: plan de energía, input lag, GPU, red, servicios,
limpieza, memoria en espera y un Game Boost que prepara el PC al abrir un juego. Sin cuentas, sin
anuncios y sin telemetría.

**EN** — Bear Performance tunes Windows for gaming: power plan, input lag, GPU, network, services,
cleanup, standby memory and a Game Boost that gets the PC ready when a game opens. No accounts, no
ads and no telemetry.

## Todo es reversible / Everything is reversible

Cada cambio lee el valor anterior, lo aplica, lo vuelve a leer para comprobar que Windows lo aceptó
y lo guarda para poder deshacerlo exacto desde **Restauración**. Si un paso falla, se deshace lo
que ya se había escrito.

Every change reads the previous value, applies it, reads it back to check Windows took it, and
stores it so **Restore** can put it back exactly. If a step fails, what was already written is undone.

## Stack

- **Rust + Tauri 2** (`src-tauri/`): registry (winreg), powercfg, PowerShell only where Windows has
  no API (DNS, restore points, CIM inventory) and direct Win32/NT calls for memory lists, the 0.5 ms
  timer and process priorities.
- **React 19 + Vite** (`ui/`).
- SQLite (rusqlite, bundled) for saved changes and settings.

| Path | What it is |
|---|---|
| `src-tauri/src/catalog.rs` | Declarative tweak catalog (`ops` with `kind`: `reg`, `service`, `plan`, `powerSetting`, `dxFlag`, `nic`, `tcpInterfaces`, `displayValue`, `dns`) |
| `src-tauri/src/engine.rs` | Apply → verify → undo engine |
| `src-tauri/src/sys.rs` | The only layer that touches the registry, powercfg and PowerShell |
| `src-tauri/src/native.rs` | Win32/NT calls (standby list, timer, priorities, counters) |
| `src-tauri/src/boost.rs` | Game Boost watcher thread |
| `src-tauri/src/updates.rs` | Manual update check from GitHub Releases (SHA-256 checked) |
| `ui/src/pages/` | One file per screen |

## Descargar / Download

Descarga el instalador de la última versión en [Releases](https://github.com/Saayk/bear-performance/releases/latest).
Ajustes → «Buscar actualizaciones» comprueba si hay una nueva (solo cuando pulsas el botón).

Get the installer from [Releases](https://github.com/Saayk/bear-performance/releases/latest).
Settings → "Check for updates" looks for a new one (only when you press it).

## Desarrollo / Development

Requires Windows 10/11, Rust (MSVC toolchain), Node.js 22+ and WebView2.

```powershell
npm install
npm run dev      # app window (runs as your user: system changes need an elevated terminal)
npm run dev:ui   # UI only in a browser, with sample data
npm run build    # release build + NSIS installer (asks for administrator)
cd src-tauri; cargo test
```

## Publicar una versión / Releasing

```powershell
git tag v0.4.0
git push origin v0.4.0
```

GitHub Actions compila el instalador y lo publica en Releases; la versión sale de la etiqueta.
GitHub Actions builds the installer and publishes it to Releases; the version comes from the tag.

## Licencia / License

[MIT](LICENSE) © 2026 Bear Client

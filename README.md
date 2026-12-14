<p align="center"><img src="assets/logo.svg" width="90" alt="Bear Performance"></p>

<h1 align="center">Bear Performance</h1>
<p align="center">Optimizador de Windows para gaming · Windows optimization for gaming<br>by <b>Bear Client</b> · desarrollado por / developed by <b>Saayk</b> · MIT</p>
<p align="center"><a href="https://discord.gg/bearclient">Discord</a> · <a href="https://github.com/Saayk/bear-performance/releases/latest">Descargar / Download</a></p>

---

**ES** — Bear Performance ajusta Windows para jugar: plan de energía, input lag, GPU, red, servicios,
limpieza, memoria en espera y un Game Boost que prepara el PC al abrir un juego. Sin cuentas, sin
anuncios y sin telemetría.

**EN** — Bear Performance tunes Windows for gaming: power plan, input lag, GPU, network, services,
cleanup, standby memory and a Game Boost that gets the PC ready when a game opens. No accounts, no
ads and no telemetry.

## Novedades 0.5.0 / What's new

- **Mira / Crosshair**: 42 formas, 12 colores más uno libre, tamaño, grosor, hueco, opacidad, borde y ajuste fino de posición. Se dibuja en el centro exacto del monitor donde juegas, encima de todo, como una capa de Windows (no se inyecta en el juego). Funciona en ventana y pantalla completa sin bordes.
  42 shapes, 12 colours plus a custom one, size, thickness, gap, opacity, outline and fine position. Drawn in the exact centre of the monitor you play on, above everything, as a Windows layer (nothing is injected into the game). Works in windowed and borderless full screen.
- **Detección de juegos / Game spotting**: lo que dibuja a pantalla completa como un juego durante unos segundos se añade solo a Juegos con Game Boost (navegadores, vídeo, Discord y OBS nunca cuentan).
  Whatever draws full screen like a game for a few seconds is added to Games with Game Boost by itself (browsers, video, Discord and OBS never count).
- **Inicio rápido / Quick start**: «Jugar» aplica el modo extremo (las optimizaciones que falten, con una confirmación), optimiza el juego, pone Game Boost al máximo, libera RAM y abre el juego por su launcher (Steam, Epic, Riot) como usuario normal. Todo se deshace desde Restaurar.
  "Play" applies extreme mode (any missing optimization, after one confirmation), optimizes the game, turns Game Boost all the way up, frees RAM and opens the game through its launcher (Steam, Epic, Riot) as the normal user. Everything can be undone from Restore.

## Novedades 0.4.0

- **Medidor de FPS / FPS meter**: cuenta los fotogramas de cualquier juego (DirectX/Vulkan vía ETW, sin inyectarse) con FPS medios, 1% y 0,1% mínimos.
  Counts frames of any game (DirectX/Vulkan through ETW, no injection) with average, 1% and 0.1% lows.
- **Prueba con y sin Bear Performance / A/B test**: mide el juego con Game Boost apagado y encendido y muestra la ganancia; historial guardado.
  Measures the game with Game Boost off and on and shows the gain; history is saved.
- **Game Boost ajustable / Tunable Game Boost**: temporizador 0,5 o 1 ms, umbral de RAM libre, y pausa de Windows Search, Windows Update, BITS y Delivery Optimization mientras juegas (se reanudan al salir).
- **5 optimizaciones nuevas / 5 new tweaks** (33 en total): Integridad de memoria, Widgets, Edge en segundo plano, indexador de búsqueda y transparencias de Windows.
- **Actualización automática / Auto-update** desde GitHub Releases, con SHA-256 comprobado; se puede apagar en Ajustes.
- **Interfaz nueva / New UI**: pestañas arriba, tema plateado, animaciones y transparencia Mica en Windows 11.
- **Arreglos / Fixes**: uso de GPU en AMD e Intel, temperatura falsa de la placa, limpieza de la caché de Windows Update con el servicio detenido.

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
| `src-tauri/src/fps.rs` | FPS meter (ETW real-time session on DXGI/D3D9 Present events) |
| `src-tauri/src/updates.rs` | Auto-update from GitHub Releases (SHA-256 checked) |
| `ui/src/pages/` | One file per screen |

## Descargar / Download

Descarga el instalador de la última versión en [Releases](https://github.com/Saayk/bear-performance/releases/latest).
Después se actualiza sola; puedes apagarlo en Ajustes → «Actualizar automáticamente».

Get the installer from [Releases](https://github.com/Saayk/bear-performance/releases/latest).
After that it updates itself; turn it off in Settings → "Update automatically".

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

[MIT](LICENSE) © 2026 **Bear Client** y **Saayk**.

¿Te sirve? Dale una ⭐ al repo y únete al [Discord de Bear Client](https://discord.gg/bearclient).
Find it useful? Star the repo and join the [Bear Client Discord](https://discord.gg/bearclient).

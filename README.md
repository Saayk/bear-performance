<p align="center"><img src="assets/logo.svg" width="90" alt="Bear Performance"></p>

<h1 align="center">Bear Performance</h1>
<p align="center">Optimizador de Windows para gaming · Windows optimization for gaming<br>by <b>Bear Client</b> · desarrollado por / developed by <b>Saayk</b> · MIT</p>
<p align="center"><a href="https://discord.gg/bearclient">Discord</a> · <a href="https://github.com/Saayk/bear-performance/releases/latest">Descargar / Download</a></p>

---

**ES** — Bear Performance ajusta desde un solo sitio los gráficos del juego, la tarjeta gráfica, el
procesador y Windows, y te guía por la BIOS. Cada pestaña explica qué hace y para qué sirve. Sin
cuentas, sin anuncios y sin telemetría.

**EN** — Bear Performance tunes the game's graphics, the graphics card, the processor and Windows from
one place, and guides you through the BIOS. Every tab explains what it does and what it is for. No
accounts, no ads and no telemetry.

## 2.0.1

- **Logo nuevo / New logo**: el rayo plateado sustituye al rojo en la app, la barra de tareas, la bandeja y el instalador.
  The silver bolt replaces the red one in the app, the taskbar, the tray and the installer.
- **Icono más nítido / Sharper icon**: la bandeja usa un icono dibujado para tamaños pequeños y se ve bien en barras claras y oscuras.
  The tray uses an icon drawn for small sizes and reads well on light and dark taskbars.

## 2.0.0

- **Modo Galáctico / Galactic Mode**: un botón ajusta a la vez el juego, la gráfica, el procesador y Windows, en tres niveles. Antes enseña cada cambio y puedes quitar lo que no quieras. Otro botón lo deja todo como estaba.
  One button tunes the game, the graphics card, the processor and Windows together, in three levels. It shows every change first and you can leave out what you do not want. Another button puts everything back.
- **Qué frena tu PC / What holds your PC back**: al medir FPS dice si el límite es la gráfica, el procesador, un solo núcleo o la memoria.
  Measuring FPS also tells you whether the limit is the graphics card, the processor, a single core or the memory.
- **Gráficos del juego / Game graphics**: baja sombras, efectos, distancia y resolución en el archivo del propio juego, con copia previa. No toca juegos que guardan sus gráficos en el servidor o los protegen.
  Lowers shadows, effects, distance and resolution in the game's own file, with a backup. Games that keep graphics on their server or protect them are left alone.
- **Tarjeta gráfica / Graphics card**: velocidad, memoria y consumo en NVIDIA, dentro de los límites del driver. Cada prueba se deshace sola a los 20 segundos si no la confirmas. En AMD e Intel solo cambia las opciones de Windows.
  Clock, memory and power on NVIDIA, within the driver's limits. Every trial undoes itself after 20 seconds unless you confirm it. On AMD and Intel it only changes the Windows options.
- **Procesador / Processor**: turbo, ahorro de energía, refrigeración y velocidad máxima. No sube el voltaje.
  Turbo, energy saving, cooling and top speed. It does not raise the voltage.
- **BIOS**: detecta RAM por debajo de su velocidad, un solo canal o Resizable BAR apagado, da los pasos para tu marca y reinicia dentro de la BIOS. El cambio lo haces tú: ninguna app puede escribir la BIOS de un PC normal con seguridad.
  Spots RAM below its speed, single channel or Resizable BAR off, gives the steps for your brand and restarts into the BIOS. You make the change: no app can safely write a home PC's BIOS.
- **Comunidad / Community**: exporta tu configuración como un código corto e importa la de otros. Primero ves todo lo que hace, y un código nunca puede aplicar ajustes delicados. Los códigos públicos son issues de este repositorio: sin servidor propio y sin cuentas en la app.
  Export your configuration as a short code and import other people's. You see everything it does first, and a code can never apply delicate settings. Public codes are issues in this repository: no server of ours and no accounts in the app.
- **Más pestañas / More tabs**: Apps de fábrica, Arreglos, Procesos, Al encender, Memoria RAM y «Qué hace cada cosa», un buscador con la explicación de cada pestaña, ajuste y palabra rara.
  Built-in apps, Repairs, Processes, At startup, RAM and "What everything does", a search with an explanation of every tab, setting and odd word.
- **Cerrar apps al jugar / Close apps while playing**: eliges cuáles; se vuelven a abrir al salir del juego (las de la Tienda las abres tú).
  You choose which; they open again when you leave the game (Store apps you open yourself).
- **Diseño nuevo / New design**: plata azulado, más espacio y un menú por grupos que se abren al pulsarlos.
  Bluish silver, more room and a menu in groups that open when clicked.
- **Administrador obligatorio / Administrator required**: Windows no deja hacer estos ajustes sin él.
  Windows does not allow these changes without it.

Los FPS que enseña la app son siempre medidos, nunca estimados. Cuánto ganas depende de tu PC y del juego.
The FPS the app shows are always measured, never estimated. How much you gain depends on your PC and the game.

## 0.6.0

- **Internet**: los ajustes de red que podían empeorar la conexión (Nagle, límite de red, ahorro del adaptador) ya no se recomiendan ni van en los perfiles. Botón «Reparar internet». Un DNS solo se cambia si responde desde tu conexión, y nunca en una VPN. Las actualizaciones no se descargan mientras juegas.
  Network settings that could worsen the connection are no longer recommended or part of any profile. "Repair internet" button. DNS is only changed when it answers from your connection, and never on a VPN. Updates are not downloaded while you play.
- **FPS**: «Jugar» ya no activa todo el catálogo. Game Boost ya no vacía la memoria en espera por defecto (causaba tirones), usa una prioridad que no ahoga al resto del sistema y la devuelve al terminar. Los Ryzen X3D de dos chiplets conservan el plan equilibrado.
  "Play" no longer turns on the whole catalog. Game Boost no longer purges standby memory by default (it caused stutter), uses a priority that does not starve the rest of the system and puts it back. Dual-chiplet Ryzen X3D keep the balanced plan.
- **Aviso para quien viene de versiones anteriores / For existing users**: Inicio ofrece deshacer esos ajustes con un clic.
  Home offers to undo those settings in one click.
- **Abrir y cerrar / Opening and closing**: una base de datos dañada o un icono de bandeja que falla ya no impiden abrir; si no puede arrancar, lo dice y deja `crash.log`. Cerrar termina siempre en menos de 10 segundos.
  A damaged database or a failing tray icon no longer keep it from opening; if it cannot start it says so and leaves `crash.log`. Closing always ends within 10 seconds.
- **Más simple / Simpler**: de 14 secciones a 6, un solo botón «Optimizar» y bienvenida de un paso.
  From 14 sections to 6, a single "Optimize" button and a one-step welcome.

## 0.5.3

- **Arreglo «Acceso denegado» aunque seas administrador / "Access denied" fix**: algunas claves del sistema (el indexador de búsqueda, servicios de Xbox…) rechazaban la escritura directa en el registro. Ahora Bear Performance pide solo el permiso mínimo y, para servicios, usa el Administrador de servicios de Windows. Si Windows aun así protege un ajuste, el aviso dice cuál y por qué, y ya no te manda a «abrir como administrador» si lo eres.
  Some system keys (search indexer, Xbox services…) refused direct registry writes. Bear Performance now asks for the minimum access and changes services through the Windows Service Control Manager. If Windows still protects a setting, the message names it and why, and no longer tells an administrator to "run as administrator".

## Novedades 0.5.2 / What's new

- **Perfiles / Profiles**: cuatro perfiles generales (Seguro, Competitivo, Máximo, Portátil) y uno por juego (Fortnite, VALORANT, CS2, Apex, Call of Duty/Warzone, League of Legends, Minecraft, GTA V, Rainbow Six Siege, Overwatch 2, Rust y Roblox). Cada uno explica, optimización por optimización, qué hace en tu PC; los consejos de dentro del juego citan la guía de la que salen. Todo se deshace con un clic.
  Four general profiles (Safe, Competitive, Maximum, Laptop) and one per game. Each explains, optimization by optimization, what it does to your PC; in-game tips cite the guide they come from. Everything undoes in one click.
- **Análisis del PC / PC analysis**: al empezar lee tu hardware (CPU, GPU, RAM, discos, red, portátil o sobremesa), lo guarda como memoria de tu PC, te dice qué perfil te conviene y por qué, y avisa si cambias de hardware.
  On first start it reads your hardware, saves it as your PC's memory, tells you which profile suits it and why, and warns if your hardware changes.
- **Cada optimización explicada / Every optimization explained**: «¿Qué hace exactamente?» dice qué cambia, a quién ayuda y qué cuesta.
- **Apagar y desinstalar / Turn off and uninstall**: botón de apagado (cerrar, apagar Game Boost/mira/inicio, o deshacer todo y salir). Cerrar la ventana cierra la app salvo que actives la bandeja. El desinstalador quita la tarea de inicio y ofrece restaurar tu PC.
  Power button (quit, turn off Game Boost/crosshair/startup, or undo everything and quit). Closing the window quits unless the tray is on. The uninstaller removes the startup task and offers to restore your PC.
- **Arranque como administrador / Admin start**: ya no exige administrador para abrir; si hace falta, pide permiso y, si lo rechazas, la app sigue abierta con un aviso y un botón para reintentarlo.
  No longer requires administrator just to open; if needed it asks, and if you decline the app stays open with a notice and a retry button.
- **Menos ping y menos tirones / Less ping and stutter**: los lectores de temperatura y GPU solo corren mientras miras la pestaña y no durante un juego; el medidor de FPS solo se enciende al usarlo; la prioridad de red por juego (DSCP) pasa a ser opcional; Ultimate Performance ya no se usa en portátiles; HAGS, pantalla completa exclusiva y QoS ya no están en lo recomendado; los juegos con anti-cheat no reciben cambios de registro.
  Temperature and GPU readers only run while you look at the tab and not during a game; the FPS meter only turns on when used; per-game network priority (DSCP) is now optional; Ultimate Performance is no longer used on laptops; HAGS, exclusive fullscreen and QoS are no longer recommended; anti-cheat games get no registry changes.
- **Juegos / Games**: añade un .exe, un acceso directo (.lnk), la carpeta del juego, arrástralo o elige una app abierta; avisa si ya estaba o si no es un .exe; los juegos añadidos a mano arrancan por Steam/Epic/Riot. El selector de archivos ya no se esconde detrás de la ventana.
  Add an .exe, a shortcut (.lnk), the game folder, drag it in or pick an open app; it says if it was already there or is not an .exe; manually added games start through Steam/Epic/Riot. The file picker no longer hides behind the window.
- **Actualizador arreglado / Updater fixed**: busca versiones aunque PowerShell o la API de GitHub fallen (TLS 1.2, curl y la página de releases como respaldo), descarga con respaldo, cierra copias que bloqueen archivos, comprueba que la versión nueva quedó instalada y, si la instalación silenciosa falla, abre el instalador en vez de reabrir la versión vieja sin avisar. Deja un registro en `%TEMP%\BearPerformance-update\update.log`. Salir a propósito ya no reabre la app.
  It finds new versions even when PowerShell or GitHub's API fail (TLS 1.2, curl and the releases page as fallbacks), downloads with a fallback, closes copies that lock files, checks that the new version is installed and, if the silent install fails, opens the installer instead of reopening the old version unnoticed. Writes a log to `%TEMP%\BearPerformance-update\update.log`. Quitting on purpose no longer reopens the app.
- **Bienvenida y tour nuevos / New welcome and tour**.

## Novedades 0.5.0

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
| `src-tauri/src/bottleneck.rs` | What limits the FPS while measuring |
| `src-tauri/src/galactic.rs` | Galactic Mode: plan, apply and undo across the parts below |
| `src-tauri/src/gameconfig.rs` | The games' own graphics files (backup, edit, restore) |
| `src-tauri/src/gpu.rs`, `nvidia.rs` | Graphics card trials with auto-undo, over NVIDIA's NVML and NVAPI |
| `src-tauri/src/cpu.rs` | Processor turbo, energy, cooling and top speed |
| `src-tauri/src/bios.rs` | BIOS checks and steps per brand |
| `src-tauri/src/codes.rs`, `community.rs` | Configuration codes and the public list on GitHub |
| `src-tauri/src/debloat.rs`, `fixes.rs` | Built-in apps and one-click repairs |
| `src-tauri/src/commands.rs` | Commands behind the 2.0 tabs |
| `src-tauri/src/updates.rs` | Auto-update from GitHub Releases (SHA-256 checked) |
| `ui/src/pages/` | One file per tab |
| `ui/src/guide.js` | What each tab does, why, and the glossary (ES/EN) |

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

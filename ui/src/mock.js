// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Sample data for previewing the UI in a normal browser (never used inside the app).
const GB = 1024 ** 3
let prefs = { admin: true, adminRequired: true, version: '2.0.1', boostClose: ['chrome'], language: 'es', interval: 1500, motion: true, tray: false, notifications: true, startup: false, boost: true, boostPriority: true, boostBackground: true, boostTimer: true, boostStandby: false, boostPlan: true, autoClean: false, restorePoint: true, transparency: true, autoUpdate: true, boostServices: true, boostTimerMs: 5000, boostFreeMb: 1024, onboarded: true, autoDetect: true, gameDscp: false, crosshair: true, crosshairStyle: 'cross-gap', crosshairColor: '#00ff66', crosshairSize: 28, crosshairThickness: 2, crosshairGap: 4, crosshairOpacity: 100, crosshairOutline: true, crosshairFullscreenOnly: false, crosshairX: 0, crosshairY: 0, effects: true }
const T = (id, group, risk, recommended, reboot, es, en, state = 'off', detail = null, effects = []) => ({ id, group, risk, recommended, reboot, es, en, state, detail, effects, applied_at: state === 'applied' ? '2026-12-12T15:00:00.000Z' : null })
const tweaks = [
  T('power-plan', 'power', 'safe', true, 'none', ['Plan de máximo rendimiento', 'Activa «Rendimiento máximo»: la CPU no baja de frecuencia entre fotograma y fotograma.'], ['Maximum performance power plan', 'Switches to Ultimate performance.'], 'applied', ['Qué cambia: activa un plan de energía de alto rendimiento. Ayuda a: cualquier PC; la CPU deja de bajar de frecuencia entre fotogramas. En contra: algo más de consumo y calor.', 'What it changes: switches to a high performance power plan. Helps: any PC; the CPU stops downclocking between frames. Cost: a little more power and heat.'], ['fps', 'smooth']),
  T('game-mode', 'system', 'safe', true, 'none', ['Modo Juego de Windows', 'Windows da prioridad al juego en primer plano.'], ['Windows Game Mode', 'Windows prioritizes the foreground game.'], 'native'),
  T('game-dvr', 'system', 'safe', true, 'relogin', ['Apagar la grabación en segundo plano (Game DVR)', 'La Xbox Game Bar deja de grabar en segundo plano.'], ['Turn off background recording', 'Game Bar stops recording.'], 'off', ['Qué cambia: apaga la grabación en segundo plano de la Xbox Game Bar. Ayuda a: quien no la usa. En contra: no habrá «grabar los últimos 30 s».', 'What it changes: turns off Game Bar background recording. Helps: anyone who does not use it. Cost: no "record the last 30 s".'], ['fps', 'smooth']),
  T('mouse-precision', 'input', 'safe', true, 'relogin', ['Ratón 1:1 (sin aceleración)', 'Apaga «Mejorar precisión del puntero».'], ['1:1 mouse', 'Turns off pointer acceleration.']),
  T('hags', 'gpu', 'safe', false, 'restart', ['Programación de GPU acelerada por hardware', 'La tarjeta gráfica gestiona su propia memoria de vídeo.'], ['HAGS', 'The GPU manages its own memory.']),
  T('nagle', 'network', 'advanced', false, 'restart', ['Paquetes sin espera (Nagle off)', 'Cada paquete pequeño sale al momento.'], ['Nagle off', 'Small packets leave immediately.']),
  T('sysmain', 'services', 'advanced', false, 'restart', ['SysMain (Superfetch) apagado', 'Evita que Windows precargue apps en RAM.'], ['SysMain off', 'Stops preloading apps.']),
  T('gpu-ulps', 'gpu', 'advanced', false, 'restart', ['AMD Radeon: sin ULPS', 'Solo se aplica si el driver AMD lo tiene.'], ['AMD: no ULPS', 'Only with AMD drivers.'], 'unsupported')
]
const groups = [{ id: 'power', es: 'Energía y CPU', en: 'Power and CPU' }, { id: 'input', es: 'Input lag', en: 'Input lag' }, { id: 'gpu', es: 'Gráficos', en: 'Graphics' }, { id: 'network', es: 'Red y ping', en: 'Network and ping' }, { id: 'system', es: 'Windows', en: 'Windows' }, { id: 'services', es: 'Servicios en segundo plano', en: 'Background services' }]
let t0 = 0
let review = ['nagle', 'game:C:\\Games\\cs2.exe']
const games = { games: [{ path: 'C:\\Games\\cs2.exe', name: 'Counter-Strike 2', added: '2026-12-10T10:00:00.000Z', optimized: true, launcher: 'steam', plays: 14, played: new Date(Date.now() - 3 * 3600e3).toISOString() }, { path: 'D:\\Riot\\VALORANT.exe', name: 'VALORANT', added: '2026-12-11T10:00:00.000Z', optimized: false, launcher: 'riot', plays: 0, played: null }], boost: { running: true, session: null, purges: 0, lastGame: 'cs2' } }

const pcProfile = {
  specs: { cpu: 'AMD Ryzen 7 7800X3D', cores: 16, ramGb: 32, gpus: ['NVIDIA GeForce RTX 4070'], laptop: false, ssd: true, hdd: false, wifiOnly: false, winBuild: 26100, hvci: true },
  tier: 'high', profile: 'competitivo', gpuKind: 'nvidia', boostFreeMb: 512, fingerprint: 'mock', changed: false, first: true, analyzedAt: '2026-12-17T10:00:00.000Z',
  reasons: [
    { es: 'Tu PC es potente (16 hilos, 32 GB de RAM, gráfica dedicada): lo que más se gana es en latencia y en los mínimos de FPS, no en la media. Por eso el perfil se centra en input lag y prioridad.', en: 'Your PC is powerful (16 threads, 32 GB RAM, dedicated graphics): the gains are in latency and FPS lows, not the average. So the profile focuses on input lag and priority.', tweaks: ['mouse-precision'] },
    { es: 'NVIDIA: en los juegos que lo tengan activa NVIDIA Reflex (en «Activado + Boost») y mantén el driver Game Ready al día.', en: 'NVIDIA: in games that have it, turn NVIDIA Reflex on ("On + Boost") and keep the Game Ready driver up to date.', tweaks: [] }
  ]
}
const profiles = [
  { id: 'competitivo', kind: 'general', name: 'Competitivo / Competitive', es: 'Para shooters y juegos online: latencia baja y mínimos de FPS estables.', en: 'For shooters and online games: low latency and steady FPS lows.', tweaks: ['power-plan', 'game-dvr', 'mouse-precision'], optional: ['hags'], effects: ['fps', 'smooth', 'latency', 'ping'], advice: [], games: [], antiCheat: false, applied: false, appliedIds: null, suggested: true },
  { id: 'seguro', kind: 'general', name: 'Seguro / Safe', es: 'Lo imprescindible, sin riesgo.', en: 'The essentials, no risk.', tweaks: ['power-plan', 'game-dvr'], optional: [], effects: ['fps', 'smooth'], advice: [], games: [], antiCheat: false, applied: false, appliedIds: null, suggested: false },
  { id: 'valorant', kind: 'game', name: 'VALORANT', es: 'VALORANT depende sobre todo de la CPU. Perfil de latencia; sin cambios de registro sobre su ejecutable por Vanguard.', en: 'VALORANT is mostly CPU-bound. A latency profile; no registry changes on its executable because of Vanguard.', tweaks: ['power-plan', 'game-dvr', 'mouse-precision'], optional: ['hags'], effects: ['fps', 'latency'], advice: [{ es: 'Limita los FPS en vez de dejarlos sin límite si tienes tirones; V-Sync desactivado.', en: 'Cap FPS instead of leaving them unlimited if you get stutter; V-Sync off.', source: 'https://support.riotgames.com/riot/performance/optimize-graphics-settings-for-better-fps-windows-and-mac' }], games: [{ path: 'D:\\Riot\\VALORANT.exe', name: 'VALORANT' }], antiCheat: true, applied: false, appliedIds: null, suggested: false }
]

const plan = (level) => [
  ...(level === 'equilibrado' ? [] : [['Resolution (width)', 'Resolución (ancho)', '1920', '1280'], ['Resolution (height)', 'Resolución (alto)', '1080', '720']]),
  ['Shadows', 'Sombras', '3', '0'], ['Effects', 'Efectos', '2', '0'], ['View distance', 'Distancia de dibujado', '3', '1'], ['Vertical sync', 'Sincronización vertical', 'True', 'False'], ['Film grain', 'Grano de película', '1.000000', '0.000000']
].map(([en, es, old, now], i) => ({ section: 'ScalabilityGroups', key: 'k' + i, old, new: now, es, en, why: ['Es de lo que más carga la gráfica.', 'One of the heaviest things for the card.'] }))
const mode = (id, boost, saving, cooling, top) => ({ id, boost, saving, cooling, top })
let cpu = { model: 'AMD Ryzen 7 7800X3D', threads: 16, laptop: false, now: { boost: 2, saving: 25, cooling: 1, top: 100 }, applied: false, mode: null, modes: [mode('rapido', 2, 0, 1, 100), mode('equilibrado', 2, 25, 1, 100), mode('fresco', 0, 60, 1, 99)] }
let card = { core: 0, vram: 0, power: 100 }
let tried = null
let saved = null
const range = (now, min, max) => ({ now, min, max })
const bios = (id, state, title, now, what, gain, risk) => ({ id, state, title, now, what, gain, risk, steps: state === 'ok' ? [] : [['Pulsa F7 para pasar al modo avanzado.', 'Press F7 to switch to advanced mode.'], ['Entra en Ai Tweaker y pon «Ai Overclock Tuner» en XMP, DOCP o EXPO.', 'Open Ai Tweaker and set "Ai Overclock Tuner" to XMP, DOCP or EXPO.'], ['Pulsa F10 y acepta para guardar y salir.', 'Press F10 and accept to save and exit.']] })
const code = (game, level, mode, list) => ({ code: 'BEAR2-7KQ4M9TZ-X2', game, level, cpu: mode, tweaks: list, skipped: [], newer: false })
let galactic = null
let apps = [['bing-news', 'Noticias', 'News', 'Titulares de MSN.', 'MSN headlines.'], ['solitaire', 'Solitario', 'Solitaire', 'Juegos de cartas con anuncios.', 'Card games with ads.'], ['clipchamp', 'Clipchamp', 'Clipchamp', 'Editor de vídeo.', 'Video editor.'], ['people', 'Contactos', 'People', 'Agenda de contactos.', 'Address book.']].map(([id, es, en, w, x]) => ({ id, name: [es, en], what: [w, x], here: id !== 'people' }))
const appView = () => ({ installed: apps.filter((a) => a.here), removed: apps.filter((a) => !a.here) })
const report = () => ({ applied: ['game-dvr', 'mouse-precision'], failed: [], reboot: 'restart', restorePoint: 'created' })

const data = {
  game_settings: () => [{ id: 'fortnite', name: 'Fortnite', path: 'C:\\Users\\me\\AppData\\Local\\FortniteGame\\Saved\\Config\\WindowsClient\\GameUserSettings.ini', exes: ['FortniteClient-Win64-Shipping'], level: null }, { id: 'minecraft', name: 'Minecraft Java', path: 'C:\\Users\\me\\AppData\\Roaming\\.minecraft\\options.txt', exes: ['javaw'], level: 'rendimiento' }],
  game_plan: ({ level }) => plan(level),
  apply_game_settings: () => true,
  restore_game_settings: () => null,
  gpu_status: () => ({
    nvidia: { name: 'NVIDIA GeForce RTX 4070', temp: 61, usage: 97, fan: 42, core_mhz: 2745, vram_mhz: 10501, watts: 187.4, vram_total: 12 * GB, vram_used: 7.1 * GB, rebar: true, core: range(card.core, -500, 200), vram: range(card.vram, -1000, 1500), power: range(card.power, 50, 110) },
    presets: [{ id: 'suave', core: 75, vram: 300, power: 100 }, { id: 'medio', core: 125, vram: 600, power: 105 }, { id: 'fresca', core: 0, vram: 0, power: 80 }], saved, trial: null, unstable: null, cards: ['NVIDIA GeForce RTX 4070'] }),
  gpu_try: (v) => { tried = v; return { seconds: 20 } },
  gpu_keep: ({ start }) => { card = tried; saved = { ...tried, start, at: '2026-12-20T10:00:00.000Z' }; return null },
  gpu_cancel: () => null,
  gpu_factory: () => { card = { core: 0, vram: 0, power: 100 }; saved = null; return null },
  cpu_status: () => cpu,
  cpu_apply: ({ mode, tune }) => (cpu = { ...cpu, applied: true, mode, now: tune ?? cpu.modes.find((m) => m.id === mode) }),
  cpu_restore: () => (cpu = { ...cpu, applied: false, mode: null, now: { boost: 2, saving: 25, cooling: 1, top: 100 } }),
  bios_status: () => ({
    memory: {}, bios: { version: '1807', date: '2024-02-20' }, board: { Manufacturer: 'ASUSTeK', Product: 'ROG STRIX B650-A' }, gpus: [], secureBoot: true, uefi: true, cpu: 'AMD Ryzen 7 7800X3D', laptop: false, rebar: true, ready: true, improved: ['rebar'],
    items: [
      bios('ram', 'improve', ['Velocidad de la RAM (XMP / EXPO)', 'RAM speed (XMP / EXPO)'], ['Va a 4800 y tus módulos dan 6000.', 'It runs at 4800 and your sticks reach 6000.'], ['Activa el perfil de fábrica de tu memoria.', 'Turns on your memory\'s factory profile.'], ['Más FPS y menos tirones cuando manda el procesador.', 'More FPS and less stutter when the processor decides.'], ['Si el PC no arranca, la placa vuelve sola a la velocidad anterior.', 'If the PC does not start, the board goes back by itself.']),
      bios('dual', 'ok', ['Doble canal', 'Dual channel'], ['Dos módulos trabajando a la vez.', 'Two sticks working together.'], ['La memoria trabaja por parejas.', 'Memory works in pairs.'], ['Ya lo tienes.', 'You already have it.'], ['Ninguno.', 'None.']),
      bios('rebar', 'ok', ['Resizable BAR', 'Resizable BAR'], ['Activado.', 'On.'], ['El procesador ve toda la memoria de la gráfica.', 'The processor sees all the card\'s memory.'], ['Más FPS en algunos juegos.', 'More FPS in some games.'], ['Ninguno.', 'None.']),
      bios('pbo', 'info', ['Precision Boost Overdrive', 'Precision Boost Overdrive'], ['Windows no puede ver si está activo.', 'Windows cannot see whether it is on.'], ['Deja que el procesador suba más si está fresco.', 'Lets the processor go higher when cool.'], ['Un poco más de velocidad.', 'A little more speed.'], ['Más calor.', 'More heat.'])
    ]
  }),
  bios_restart: () => true,
  galactic_status: () => ({ active: galactic, before: { game: 'cs2', stats: { avg: 71, low1: 38 }, label: 'manual', created: '2026-12-12T15:59:00.000Z' }, after: galactic && { game: 'cs2', stats: { avg: 128, low1: 84 }, label: 'manual', created: '2026-12-20T15:59:00.000Z' }, limits: { game: 'cs2', limits: { kind: 'gpu', cpu: 42, core: 63, gpu: 98, ram: 71 } }, tier: 'low', changes: 2 }),
  galactic_plan: ({ game, level }) => {
    const rows = (group) => tweaks.filter((x) => (group === 'gpu') === (x.group === 'gpu') && x.state !== 'unsupported' && x.risk === 'safe').map((x) => ({ id: x.id, es: x.es[0], en: x.en[0], why: [x.es[1], x.en[1]], done: x.state !== 'off' }))
    return [...(game ? [{ id: 'game', name: game === 'fortnite' ? 'Fortnite' : 'Minecraft Java', items: plan(level) }] : []), { id: 'gpu', items: rows('gpu') }, { id: 'cpu', mode: level === 'equilibrado' ? 'equilibrado' : 'rapido', items: [] }, { id: 'windows', items: rows('') }, { id: 'play', items: [] }]
  },
  galactic_apply: ({ game, level }) => { galactic = { at: new Date().toISOString(), game, gameName: game && 'Fortnite', exes: [], level, tweaks: [], cpu: 'rapido', config: !!game, boostWas: true }; return report() },
  galactic_undo: () => { galactic = null; return { failed: [] } },
  code_export: ({ game }) => code(game, game && 'rendimiento', 'rapido', ['power-plan', 'game-dvr', 'mouse-precision']),
  code_read: ({ text }) => { if (!/^BEAR2-/i.test(text.trim())) throw new Error('code-invalid'); return { ...code('fortnite', 'galactico', 'rapido', ['power-plan', 'game-dvr', 'hags']), skipped: ['nagle'], gameHere: true } },
  code_apply: report,
  code_active: () => true,
  code_undo: () => ({ failed: [] }),
  community: () => ({ error: null, starters: [{ title: ['PC humilde a tope', 'Low-end PC, all out'], by: 'Bear Performance', own: true, preview: code(null, null, 'rapido', ['power-plan', 'game-dvr']) }, { title: ['Fortnite competitivo', 'Competitive Fortnite'], by: 'Bear Performance', own: true, preview: { ...code('fortnite', 'rendimiento', 'rapido', ['power-plan', 'mouse-precision']), code: 'BEAR2-B' } }], shared: [{ title: ['Fortnite a 144 con GTX 1650', 'Fortnite at 144 with a GTX 1650'], by: 'ejemplo', own: false, pc: 'GTX 1650, i5-10400F, 16 GB RAM', likes: 34, number: 12, created: '2026-12-20T10:00:00Z', preview: code('fortnite', 'galactico', 'rapido', ['power-plan', 'game-dvr', 'mouse-precision', 'hags']) }] }),
  community_publish: () => null,
  community_open: () => null,
  builtin_apps: appView,
  remove_apps: ({ ids }) => { apps = apps.map((a) => (ids.includes(a.id) ? { ...a, here: false } : a)); return { ...appView(), failed: [] } },
  bring_back_app: ({ id }) => { apps = apps.map((a) => (a.id === id ? { ...a, here: true } : a)); return true },
  fixes_list: () => [
    { id: 'system-files', icon: 'shield', window: true, es: ['Reparar Windows', 'Descarga y sustituye los archivos de Windows que estén dañados (DISM y SFC).', 'Windows se cierra solo, da errores raros o los juegos no abren.', 'Tarda entre 10 y 30 minutos. Puedes seguir usando el PC.'], en: ['Repair Windows', 'Downloads and replaces damaged Windows files (DISM and SFC).', 'Windows crashes, shows odd errors or games will not open.', 'Takes 10 to 30 minutes.'] },
    { id: 'disk-check', icon: 'disk', window: true, es: ['Buscar errores en el disco', 'Revisa el disco de Windows y arregla lo que se pueda sin reiniciar.', 'Archivos que desaparecen, juegos dañados o cargas eternas.', 'Tarda unos minutos.'], en: ['Check the disk for errors', 'Checks the Windows disk.', 'Missing files or endless loading.', 'Takes a few minutes.'] },
    { id: 'audio', icon: 'speaker', window: false, es: ['Recuperar el sonido', 'Reinicia el servicio de sonido de Windows.', 'Te quedas sin sonido o el micrófono deja de ir.', 'El sonido se corta un par de segundos.'], en: ['Bring the sound back', 'Restarts the Windows sound service.', 'You lose sound.', 'Sound cuts out for a couple of seconds.'] },
    { id: 'gaming-services', icon: 'gamepad', window: false, es: ['Arreglar los juegos de Xbox', 'Reinicia los servicios de juego de Microsoft.', 'Un juego de Game Pass no arranca.', 'Cierra antes los juegos de Xbox.'], en: ['Fix Xbox games', 'Restarts Microsoft\'s gaming services.', 'A Game Pass game will not start.', 'Close Xbox games first.'] },
    { id: 'printer', icon: 'printer', window: false, es: ['Vaciar la cola de impresión', 'Borra los documentos atascados.', 'La impresora no imprime.', 'Pierdes los documentos en espera.'], en: ['Clear the print queue', 'Deletes stuck documents.', 'The printer does nothing.', 'You lose waiting documents.'] }
  ],
  run_fix: ({ id }) => (id === 'system-files' ? 'opened' : 'done'),
  closable_apps: () => [{ id: 'chrome', name: 'Google Chrome', open: true, store: false }, { id: 'discord', name: 'Discord', open: true, store: false }, { id: 'spotify', name: 'Spotify', open: true, store: true }, { id: 'teams', name: 'Microsoft Teams', open: false, store: true }],
  preferences: () => prefs,
  save_preferences: ({ settings }) => (prefs = { ...prefs, ...settings }),
  snapshot: () => { t0 += 1; return { cpu: 18 + 14 * Math.abs(Math.sin(t0 / 4)), gpu: 35 + 20 * Math.abs(Math.cos(t0 / 5)), ram: 54 + 3 * Math.sin(t0 / 7), ramTotal: 32 * GB, ramUsed: 17.4 * GB, cpuTemperature: null, gpuTemperature: 61, gpuModel: 'NVIDIA GeForce RTX 4070', uptime: 13820 } },
  hardware: () => ({ cpuModel: 'AMD Ryzen 7 7800X3D 8-Core Processor', ramBytes: 32 * GB, cores: 16, gpus: [{ Name: 'NVIDIA GeForce RTX 4070', DriverVersion: '32.0.15.6614' }], system: [{ Caption: 'Microsoft Windows 11 Pro', Version: '10.0.26100', BuildNumber: '26100' }], volumes: [{ DeviceID: 'C:', Size: 1000 * GB, FreeSpace: 412 * GB }], boards: [{ Manufacturer: 'ASUSTeK', Product: 'ROG STRIX B650E-F' }], bios: [{ Manufacturer: 'AMI', SMBIOSBIOSVersion: '3040' }], memory: [{ Manufacturer: 'G.Skill', Capacity: 16 * GB, ConfiguredClockSpeed: 6000 }, { Manufacturer: 'G.Skill', Capacity: 16 * GB, ConfiguredClockSpeed: 6000 }], disks: [{ FriendlyName: 'Samsung SSD 990 PRO 1TB', MediaType: 'SSD', Size: 1000 * GB, HealthStatus: 'Healthy' }], adapters: [{ Name: 'Ethernet', InterfaceDescription: 'Realtek Gaming 2.5GbE', Status: 'Up', LinkSpeed: '2.5 Gbps' }] }),
  tweaks: () => ({ laptop: false, review, tweaks, groups, changes: [{ id: 'power-plan', applied_at: '2026-12-12T15:00:00.000Z', reboot: 'none', count: 1 }, { id: 'game:C:\\Games\\cs2.exe', applied_at: '2026-12-12T15:10:00.000Z', reboot: 'none', count: 14 }] }),
  fix_old_changes: () => { const n = review.length; review = []; return { restored: n, failed: [] } },
  keep_old_changes: () => { review = []; return null },
  repair_network: () => ({ restored: 1, failed: [], prefs }),
  apply_tweaks: ({ ids }) => ({ applied: tweaks.filter((x) => ids.includes(x.id)).map((x) => { x.state = 'applied'; return x.id }), failed: [], reboot: 'restart', restorePoint: 'created' }),
  restore_tweak: () => true,
  restore_all: () => ({ failed: [] }),
  clean_scan: () => ({ categories: [
    { id: 'user-temp', risk: 'safe', es: ['Temporales de tu usuario', 'Archivos que los programas dejan en %TEMP%.'], en: ['Your temporary files', 'Files in %TEMP%.'], bytes: 1.3 * GB, files: 4210 },
    { id: 'windows-temp', risk: 'safe', es: ['Temporales de Windows', 'Restos de instalaciones.'], en: ['Windows temporary files', 'Installer leftovers.'], bytes: 220 * 1024 ** 2, files: 310 },
    { id: 'recycle', risk: 'safe', es: ['Papelera de reciclaje', 'Vacía la papelera.'], en: ['Recycle Bin', 'Empties the bin.'], bytes: 0, files: 0 },
    { id: 'browser-cache', risk: 'safe', es: ['Caché de navegadores', 'No borra contraseñas ni historial.'], en: ['Browser cache', 'Passwords stay.'], bytes: 2.1 * GB, files: 12000 },
    { id: 'shader-cache', risk: 'advanced', es: ['Caché de shaders de la GPU', 'Úsalo tras actualizar drivers.'], en: ['GPU shader cache', 'After driver updates.'], bytes: 870 * 1024 ** 2, files: 90 }
  ], history: [{ id: 1, created: '2026-12-01T12:00:00.000Z', bytes: 3.2 * GB, categories: ['user-temp', 'browser-cache'], automatic: false }] }),
  clean: () => ({ freed: 3.4 * GB, done: [], history: [] }),
  startup_list: () => [{ id: 'HKCU:Discord', name: 'Discord', command: 'C:\\Users\\me\\AppData\\Local\\Discord\\Update.exe --processStart Discord.exe', scope: 'HKCU', enabled: true }, { id: 'HKCU:Steam', name: 'Steam', command: '"C:\\Program Files (x86)\\Steam\\steam.exe" -silent', scope: 'HKCU', enabled: false }],
  startup_toggle: ({ id, enabled }) => data.startup_list().map((r) => r.id === id ? { ...r, enabled } : r),
  gateway: () => ({ gateway: '192.168.1.1', sent: 8, latency: [1, 1, 2, 1, 1, 1, 3, 1] }),
  dns_benchmark: () => ({ rows: [{ id: 'current', name: 'Actual', servers: ['192.168.1.1'], median: 18.2, failed: 0, total: 20 }, { id: 'cloudflare', name: 'Cloudflare', servers: ['1.1.1.1', '1.0.0.1'], median: 9.1, failed: 0, total: 20 }, { id: 'google', name: 'Google', servers: ['8.8.8.8', '8.8.4.4'], median: 14.7, failed: 0, total: 20 }, { id: 'quad9', name: 'Quad9', servers: ['9.9.9.9'], median: 21.3, failed: 1, total: 20 }], best: 'cloudflare', current: ['192.168.1.1'], adapters: [{ name: 'Ethernet', dns: ['192.168.1.1'] }] }),
  dns_apply: () => true,
  memory: () => ({ free: 9.2 * GB, standby: 11.8 * GB, modified: 0.3 * GB, total: 32 * GB }),
  check_update: () => ({ current: '0.3.0', latest: '0.4.0', newer: true, notes: '- Ejemplo de notas de la versión', asset: { name: 'Bear Performance_0.4.0_x64-setup.exe', size: 3.9e6 } }),
  install_update: () => null,
  update_status: () => ({ ready: null, current: '0.4.0' }),
  open_link: () => null,
  fps_live: () => { t0 += 1; return { running: true, apps: [{ pid: 4412, exe: 'cs2.exe', name: 'cs2', fps: Math.round(238 + 14 * Math.sin(t0 / 2)), foreground: true }, { pid: 9120, exe: 'brave.exe', name: 'brave', fps: 60, foreground: false }] } },
  fps_measure: () => ({ id: 9, game: 'cs2', stats: { frames: 7200, seconds: 30, avg: 241.3, low1: 168.2, low01: 121.5 } }),
  fps_compare: () => ({ game: 'cs2', off: { frames: 6600, seconds: 30, avg: 219.4, low1: 131.7, low01: 88.2 }, on: { frames: 7200, seconds: 30, avg: 241.3, low1: 168.2, low01: 121.5 } }),
  fps_history: () => [{ id: 3, created: '2026-12-12T16:00:00.000Z', game: 'cs2', label: 'on', stats: { avg: 241.3, low1: 168.2, low01: 121.5, seconds: 30 } }, { id: 2, created: '2026-12-12T15:59:00.000Z', game: 'cs2', label: 'off', stats: { avg: 219.4, low1: 131.7, low01: 88.2, seconds: 30 } }],
  fps_clear: () => [],
  purge_standby: () => ({ status: 0, freed: 6.1 * GB }),
  games_list: () => games,
  add_game: () => ({ ...games, result: { status: 'added', name: 'Fortnite', path: 'C:\\Games\\Fortnite.exe' } }),
  add_game_folder: () => ({ ...games, result: { status: 'duplicate', name: 'cs2', path: 'C:\\Games\\cs2.exe' } }),
  add_game_paths: ({ paths }) => ({ ...games, addedCount: paths.length, result: { status: 'added', name: 'Juego', path: paths[0] } }),
  running_apps: () => [{ pid: 4412, name: 'cs2', title: 'Counter-Strike 2', path: 'C:\\Games\\cs2.exe', listed: true }, { pid: 6020, name: 'FortniteClient-Win64-Shipping', title: 'Fortnite', path: 'C:\\Games\\Fortnite\\FortniteClient-Win64-Shipping.exe', listed: false }],
  relaunch_admin: () => null, quit_app: () => null, shutdown_app: () => null, open_source: () => null,
  analyze_pc: () => pcProfile,
  pc_profile: () => pcProfile,
  profiles_list: () => profiles,
  apply_profile: ({ id }) => { profiles.find((p) => p.id === id).applied = true; return { applied: ['game-dvr', 'mouse-precision'], failed: [], reboot: 'relogin' } },
  restore_profile: ({ id }) => { profiles.find((p) => p.id === id).applied = false; return { failed: [] } },
  detect_games: () => ({ ...games, found: 2, added: 0 }),
  optimize_game: () => games,
  optimize_all_games: () => ({ ...games, failed: [] }),
  restore_game: () => games,
  remove_game: () => games,
  quick_play: () => ({ ...games, launched: true, report: { applied: [], failed: [], reboot: 'none' } }),
  crosshair_config: () => ({ on: true, style: prefs.crosshairStyle, color: prefs.crosshairColor, size: prefs.crosshairSize, thickness: prefs.crosshairThickness, gap: prefs.crosshairGap, opacity: prefs.crosshairOpacity, outline: prefs.crosshairOutline }),
  processes: () => [{ Name: 'cs2.exe', ProcessId: 4412, WorkingSetSize: 3.1 * GB, Cpu: 31.5, Priority: 13 }, { Name: 'chrome.exe', ProcessId: 9120, WorkingSetSize: 0.8 * GB, Cpu: 2.1, Priority: 8 }, { Name: 'Discord.exe', ProcessId: 7720, WorkingSetSize: 0.4 * GB, Cpu: 0.6, Priority: 8 }],
  drivers: () => [{ DeviceName: 'NVIDIA GeForce RTX 4070', DriverVersion: '32.0.15.6614', DriverProviderName: 'NVIDIA' }],
  device_issues: () => [],
  export_report: () => true
}

export default async function mock(command, args) {
  await new Promise((r) => setTimeout(r, command === 'snapshot' ? 10 : 250))
  if (!data[command]) throw new Error('mock: ' + command)
  return structuredClone(data[command](args ?? {}))
}

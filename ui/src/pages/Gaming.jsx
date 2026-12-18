// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useEffect, useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, Switch, errorText, useApp, useCommand, useT, useToast } from '../ui.jsx'

export default function Gaming() {
  const t = useT()
  const toast = useToast()
  const { prefs, savePrefs } = useApp()
  const { data, setData, loading, reload } = useCommand('games_list')
  const [busy, setBusy] = useState('')
  // Keep the live session status fresh while this page is open.
  useEffect(() => { const id = setInterval(reload, 4000); return () => clearInterval(id) }, [reload])

  const [apps, setApps] = useState(null)
  const [drag, setDrag] = useState(false)

  const added = (view) => {
    const r = view?.result
    if (!r || r.status === 'cancelled') return
    const name = r.name ?? r.path?.split('\\').pop()
    const text = {
      added: t(`${name} añadido a tus juegos.`, `${name} added to your games.`),
      duplicate: t(`${name} ya estaba en tu lista.`, `${name} was already in your list.`),
      'not-exe': t('Eso no es un programa (.exe). Elige el .exe del juego, su acceso directo o su carpeta.', 'That is not a program (.exe). Pick the game\'s .exe, its shortcut or its folder.'),
      missing: t('No encuentro ese archivo. Puede que el acceso directo apunte a algo que ya no existe.', 'I cannot find that file. The shortcut may point to something that no longer exists.'),
      'no-exe-in-folder': t('No encontré un .exe de juego en esa carpeta.', 'I found no game .exe in that folder.')
    }[r.status]
    if (text) toast(text, r.status === 'added' || r.status === 'duplicate' ? 'ok' : 'bad')
    if (view.addedCount > 1) toast(t(`${view.addedCount} juegos añadidos.`, `${view.addedCount} games added.`), 'ok')
  }

  async function dropped(e) {
    e.preventDefault()
    setDrag(false)
    // Browsers only give file names; inside the app Tauri exposes the full paths below.
    toast(t('Arrastra desde el Explorador de Windows o usa «Añadir .exe».', 'Drag from Windows Explorer or use "Add .exe".'), 'info')
  }

  async function openApps() {
    try { setApps(await call('running_apps')) } catch (e) { toast(errorText(e, t), 'bad') }
  }

  async function run(key, command, args, done) {
    setBusy(key)
    try {
      const view = await call(command, args)
      setData(view)
      done?.(view)
    } catch (e) {
      toast(errorText(e, t), 'bad')
    } finally {
      setBusy('')
    }
  }

  const options = [
    ['boostPriority', 'Prioridad alta para el juego', 'High priority for the game', 'El juego recibe CPU antes que el resto de programas.', 'The game gets CPU before other programs.'],
    ['boostBackground', 'Bajar apps de fondo', 'Lower background apps', 'Navegadores, Discord, OneDrive… pasan a prioridad baja mientras juegas.', 'Browsers, Discord, OneDrive… drop to low priority while you play.'],
    ['boostTimer', 'Temporizador de 0,5 ms', '0.5 ms timer', 'Frame pacing más estable. Necesita el tweak «Resolución de temporizador global» en Windows 11.', 'Steadier frame pacing. Needs the "Global timer resolution" tweak on Windows 11.'],
    ['boostStandby', 'Vaciar memoria en espera', 'Purge standby memory', 'Si la RAM libre baja de 1 GB, libera la lista standby (como ISLC).', 'When free RAM drops under 1 GB, empties the standby list (like ISLC).'],
    ['boostPlan', 'Plan de máximo rendimiento al jugar', 'Max performance plan while playing', 'Vuelve a tu plan de energía al salir.', 'Back to your power plan afterwards.'],
    ['boostServices', 'Pausar servicios en segundo plano', 'Pause background services', 'Windows Search, Windows Update, BITS y Optimización de distribución se detienen mientras juegas y vuelven al salir: menos uso de disco y de red.', 'Windows Search, Windows Update, BITS and Delivery Optimization stop while you play and come back afterwards: less disk and network use.']
  ]
  useEffect(() => {
    let off
    import('@tauri-apps/api/webview').then(({ getCurrentWebview }) => getCurrentWebview().onDragDropEvent(async (event) => {
      const p = event.payload
      if (p.type === 'over' || p.type === 'enter') setDrag(true)
      else if (p.type === 'leave') setDrag(false)
      else if (p.type === 'drop') {
        setDrag(false)
        try { const view = await call('add_game_paths', { paths: p.paths }); setData(view); added(view) } catch (e) { toast(errorText(e, t), 'bad') }
      }
    })).then((u) => { off = u }).catch(() => undefined)
    return () => off?.()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])
  const session = data?.boost?.session
  const top = data?.games?.[0]

  async function play(game) {
    setBusy('play:' + game.path)
    try {
      const view = await call('quick_play', { path: game.path })
      if (view === false) return
      setData(view)
      if (view.prefs) savePrefs(view.prefs)
      const restart = view.report?.reboot && view.report.reboot !== 'none'
      if (!view.launched) toast(t(`Todo listo, pero no pude abrir ${game.name}: ábrelo tú y Game Boost lo toma al instante.`, `All set, but ${game.name} could not be opened: start it yourself and Game Boost takes over at once.`), 'bad')
      else toast(t(`Abriendo ${game.name} en modo extremo.`, `Opening ${game.name} in extreme mode.`) + (restart ? t(' Algunos cambios rinden del todo tras reiniciar.', ' Some changes work fully after a restart.') : ''), 'ok')
    } catch (e) {
      toast(errorText(e, t), 'bad')
    } finally {
      setBusy('')
    }
  }

  const ago = (iso) => {
    if (!iso) return t('Sin jugar todavía', 'Not played yet')
    const min = Math.max(1, Math.round((Date.now() - Date.parse(iso)) / 60000))
    const [n, es, en] = min < 60 ? [min, 'min', 'min'] : min < 1440 ? [Math.round(min / 60), 'h', 'h'] : [Math.round(min / 1440), 'd', 'd']
    return t(`Jugado hace ${n} ${es}`, `Played ${n} ${en} ago`)
  }
  const launcher = { steam: 'Steam', epic: 'Epic Games', riot: 'Riot', exe: '.exe' }

  return (
    <div className="page">
      <PageHead title={t('Juegos y Boost', 'Games & Boost')} text={t('Game Boost detecta tus juegos al abrirlos y prepara el PC; al cerrarlos todo vuelve a como estaba.', 'Game Boost spots your games when they open and gets the PC ready; when they close everything goes back.')} />

      <div className="card quick">
        <div className="spread">
          <div>
            <span className="tag">{t('Inicio rápido · modo extremo', 'Quick start · extreme mode')}</span>
            <div className="quick-game">{top ? top.name : t('Abre un juego y aparecerá aquí', 'Open a game and it shows up here')}</div>
            <p className="sub">{top ? `${ago(top.played)}${top.plays ? t(` · ${top.plays} partidas`, ` · ${top.plays} sessions`) : ''} · ${launcher[top.launcher] ?? '.exe'}` : t('Bear Performance reconoce los juegos que abres y los añade solo.', 'Bear Performance recognises the games you open and adds them by itself.')}</p>
            <div className="quick-steps">
              {[['Modo extremo', 'Extreme mode'], ['Optimización del juego', 'Game optimizations'], ['Game Boost al máximo', 'Full Game Boost'], ['RAM liberada', 'RAM freed']].map(([es, en]) => <span key={es} className="pill info"><Icon name="check" />{t(es, en)}</span>)}
            </div>
          </div>
          {top && (
            <button className="btn play big" disabled={!!busy} onClick={() => play(top)}>
              {busy === 'play:' + top.path ? <Spinner /> : <Icon name="play" />}{t('Jugar', 'Play')}
            </button>
          )}
        </div>
        <div className="settings-row" style={{ marginTop: 12 }}>
          <div><strong>{t('Detectar los juegos que abras', 'Spot the games you open')}</strong><span>{t('Si algo dibuja a pantalla completa como un juego durante unos segundos, se añade a tus juegos con Game Boost. Navegadores, vídeo, Discord y OBS nunca cuentan.', 'Anything that draws full screen like a game for a few seconds is added to your games with Game Boost. Browsers, video, Discord and OBS never count.')}</span></div>
          <Switch label={t('Detectar los juegos que abras', 'Spot the games you open')} checked={prefs.autoDetect} onChange={(v) => savePrefs({ ...prefs, autoDetect: v })} />
        </div>
      </div>

      <div className="card">
        <div className="spread">
          <div>
            <h3>Game Boost</h3>
            <p className="sub">
              {session ? t(`Jugando a ${session.game}. ${session.lowered} apps de fondo en prioridad baja.`, `Playing ${session.game}. ${session.lowered} background apps at low priority.`)
                : prefs.boost ? t('Activo. Esperando a que abras un juego.', 'On. Waiting for a game to start.') : t('Apagado.', 'Off.')}
            </p>
          </div>
          <div className="row">
            {session && <span className="pill ok">{t('En partida', 'In game')}</span>}
            <Switch label="Game Boost" checked={prefs.boost} onChange={(v) => savePrefs({ ...prefs, boost: v })} />
          </div>
        </div>
        <div style={{ marginTop: 10 }}>
          {options.map(([key, es, en, des, den]) => (
            <div className="settings-row" key={key}>
              <div><strong>{t(es, en)}</strong><span>{t(des, den)}</span></div>
              <Switch label={t(es, en)} checked={prefs[key]} onChange={(v) => savePrefs({ ...prefs, [key]: v })} />
            </div>
          ))}
          <div className="settings-row">
            <div><strong>{t('Resolución del temporizador', 'Timer resolution')}</strong><span>{t('0,5 ms da el frame pacing más estable; 1 ms gasta algo menos de CPU.', '0.5 ms gives the steadiest frame pacing; 1 ms uses a little less CPU.')}</span></div>
            <select value={prefs.boostTimerMs} disabled={!prefs.boostTimer} onChange={(e) => savePrefs({ ...prefs, boostTimerMs: Number(e.target.value) })}>
              <option value={5000}>0,5 ms</option>
              <option value={10000}>1 ms</option>
            </select>
          </div>
          <div className="settings-row">
            <div><strong>{t('Vaciar la RAM en espera cuando la libre baje de', 'Purge standby RAM when free memory drops under')}</strong><span>{t('Más alto si tu juego tironea con mucha RAM ocupada; 1 GB va bien en casi todos los PC.', 'Higher if your game stutters with RAM nearly full; 1 GB suits almost every PC.')}</span></div>
            <select value={prefs.boostFreeMb} disabled={!prefs.boostStandby} onChange={(e) => savePrefs({ ...prefs, boostFreeMb: Number(e.target.value) })}>
              {[512, 1024, 2048, 4096].map((mb) => <option key={mb} value={mb}>{mb >= 1024 ? mb / 1024 + ' GB' : mb + ' MB'}</option>)}
            </select>
          </div>
        </div>
      </div>

      {prefs.boost && !prefs.tray && <div className="notice warn">{t('Game Boost solo funciona mientras Bear Performance está abierto: ahora cerrar la ventana cierra la app. Si quieres que siga vigilando tus juegos, minimízala en vez de cerrarla o activa «Seguir en la bandeja al cerrar» en Ajustes.', 'Game Boost only works while Bear Performance is open: closing the window now closes the app. To keep it watching your games, minimize instead of closing or turn on "Keep running in the tray when closed" in Settings.')}</div>}

      {apps && (
        <div className="card">
          <div className="card-head"><div><h3>{t('Apps abiertas', 'Open apps')}</h3><p className="sub">{t('Abre tu juego y elígelo aquí para añadirlo.', 'Open your game and pick it here to add it.')}</p></div><button className="btn ghost" onClick={() => setApps(null)}>{t('Cerrar', 'Close')}</button></div>
          {!apps.length ? <div className="empty">{t('No veo ninguna app candidata. Abre el juego y vuelve a pulsar.', 'I see no candidate app. Open the game and press again.')}</div> : (
            <div className="list">{apps.map((a) => (
              <div className="list-row" key={a.path}>
                <div className="grow"><strong>{a.name}</strong><span className="mono">{a.title} · {a.path}</span></div>
                {a.listed ? <span className="pill ok">{t('Ya añadido', 'Already added')}</span> : <button className="btn" onClick={() => run('app:' + a.path, 'add_game_paths', { paths: [a.path] }, (v) => { added(v); openApps() })}><Icon name="plus" />{t('Añadir', 'Add')}</button>}
              </div>
            ))}</div>
          )}
        </div>
      )}

      <div className={'card' + (drag ? ' dropping' : '')} onDragOver={(e) => { e.preventDefault(); setDrag(true) }} onDragLeave={() => setDrag(false)} onDrop={dropped}>
        <div className="card-head">
          <div>
            <h3>{t('Tus juegos', 'Your games')}</h3>
            <p className="sub">{t('Optimizar un juego: GPU de alto rendimiento y sin optimizaciones de pantalla completa; prioridad alta de CPU solo en juegos sin anti-cheat (Game Boost la da en vivo a los demás). La prioridad de red (DSCP) es opcional en Ajustes. Puedes añadir un .exe, un acceso directo, la carpeta del juego, arrastrarlo aquí o elegir una app abierta.', 'Optimizing a game: high-performance GPU and no fullscreen optimizations; high CPU priority only for games without anti-cheat (Game Boost gives it live to the others). Network priority (DSCP) is optional in Settings. You can add an .exe, a shortcut, the game folder, drag it here or pick an open app.')}</p>
          </div>
          <div className="row">
            <button className="btn" disabled={!!busy} onClick={() => run('detect', 'detect_games', undefined, (v) => toast(t(`${v.found} juegos encontrados, ${v.added} nuevos.`, `${v.found} games found, ${v.added} new.`), 'ok'))}>
              {busy === 'detect' ? <Spinner /> : <Icon name="search" />}{t('Buscar juegos', 'Find games')}
            </button>
            <button className="btn" disabled={!!busy} onClick={() => run('add', 'add_game', undefined, added)}>{busy === 'add' ? <Spinner /> : <Icon name="plus" />}{t('Añadir .exe', 'Add .exe')}</button>
            <button className="btn" disabled={!!busy} onClick={() => run('folder', 'add_game_folder', undefined, added)}>{busy === 'folder' ? <Spinner /> : <Icon name="plus" />}{t('Añadir carpeta', 'Add folder')}</button>
            <button className="btn" disabled={!!busy} onClick={openApps}><Icon name="search" />{t('Elegir una app abierta', 'Pick an open app')}</button>
            <button className="btn primary" disabled={!!busy || !data?.games?.some((g) => !g.optimized)} onClick={() => run('all', 'optimize_all_games', undefined, (v) => v.failed?.length && toast(t('No se pudo con: ', 'Failed for: ') + v.failed.join(', '), 'bad'))}>
              {busy === 'all' ? <Spinner /> : <Icon name="bolt" />}{t('Optimizar todos', 'Optimize all')}
            </button>
          </div>
        </div>
        {loading && !data ? <div className="skeleton" style={{ height: 90 }} />
          : !data?.games?.length ? <div className="empty">{t('Aún no hay juegos. Pulsa «Buscar juegos» para encontrar los de Steam, Epic y Riot.', 'No games yet. Press "Find games" to pick up Steam, Epic and Riot games.')}</div>
            : (
              <div className="list">
                {data.games.map((g) => (
                  <div className="list-row" key={g.path}>
                    <div className="grow"><strong>{g.name}</strong><span className="mono">{ago(g.played)} · {launcher[g.launcher] ?? '.exe'} · {g.path}</span></div>
                    {g.optimized ? <span className="pill ok">{t('Optimizado', 'Optimized')}</span> : <span className="pill">{t('Sin optimizar', 'Not optimized')}</span>}
                    {g.optimized
                      ? <button className="btn" disabled={!!busy} onClick={() => run(g.path, 'restore_game', { path: g.path })}><Icon name="undo" />{t('Restaurar', 'Restore')}</button>
                      : <button className="btn" disabled={!!busy} onClick={() => run(g.path, 'optimize_game', { path: g.path })}>{busy === g.path ? <Spinner /> : <Icon name="bolt" />}{t('Optimizar', 'Optimize')}</button>}
                    <button className="btn play" disabled={!!busy} onClick={() => play(g)}>{busy === 'play:' + g.path ? <Spinner /> : <Icon name="play" />}{t('Jugar', 'Play')}</button>
                    <button className="btn ghost danger" aria-label={t('Quitar', 'Remove')} title={t('Quitar de la lista', 'Remove from list')} disabled={!!busy} onClick={() => run(g.path, 'remove_game', { path: g.path })}><Icon name="trash" /></button>
                  </div>
                ))}
              </div>
            )}
      </div>
    </div>
  )
}

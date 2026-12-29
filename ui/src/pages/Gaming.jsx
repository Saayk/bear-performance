// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useEffect, useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, Switch, errorText, useApp, useCommand, useT, useToast } from '../ui.jsx'

/** Programs to close when a game starts and open again when it ends. */
function CloseApps() {
  const t = useT()
  const { prefs, savePrefs } = useApp()
  const { data } = useCommand('closable_apps')
  const [all, setAll] = useState(false)
  const chosen = prefs.boostClose ?? []
  const flip = (id) => savePrefs({ ...prefs, boostClose: chosen.includes(id) ? chosen.filter((x) => x !== id) : [...chosen, id] })
  const rows = (data ?? []).filter((a) => all || a.open || chosen.includes(a.id))
  return (
    <div className="card">
      <h3>{t('Cerrar apps al jugar', 'Close apps while playing')}</h3>
      <p className="sub">{t('Marca las que quieras. Se cierran al empezar el juego y se abren otra vez al salir. Si una te pregunta por algo sin guardar, se queda abierta.', 'Tick the ones you want. They close when the game starts and open again when you exit. If one asks about unsaved work, it stays open.')}</p>
      <div className="pick-list">
        {rows.map((a) => (
          <label key={a.id} className={'pick' + (chosen.includes(a.id) ? ' on' : '')}>
            <input type="checkbox" className="check" checked={chosen.includes(a.id)} onChange={() => flip(a.id)} />
            <span><strong>{a.name}</strong>{a.store ? t('Es de la Tienda: se cierra, pero tendrás que abrirla tú.', 'From the Store: it closes, but you will have to open it.') : a.open ? t('Abierta ahora', 'Open now') : t('Cerrada ahora', 'Closed now')}</span>
          </label>
        ))}
      </div>
      {data && !rows.length && <p className="muted small">{t('Ahora mismo no hay ninguna abierta.', 'None of them is open right now.')}</p>}
      {!all && <button className="more" onClick={() => setAll(true)}><Icon name="chevron" />{t('Ver todas las que se pueden cerrar', 'See every one that can be closed')}</button>}
    </div>
  )
}

export default function Gaming() {
  const t = useT()
  const toast = useToast()
  const { prefs, savePrefs } = useApp()
  const { data, setData, loading, reload } = useCommand('games_list')
  const [busy, setBusy] = useState('')
  // Keep the live session status fresh while this page is open.
  useEffect(() => { const id = setInterval(() => { if (document.visibilityState === 'visible') reload() }, 4000); return () => clearInterval(id) }, [reload])

  const [apps, setApps] = useState(null)
  const [more, setMore] = useState(false)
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
    ['boostPriority', 'Más prioridad para el juego', 'More priority for the game', 'El juego recibe CPU antes que el resto de programas.', 'The game gets CPU before other programs.'],
    ['boostBackground', 'Bajar apps de fondo', 'Lower background apps', 'Navegadores, Discord, OneDrive… pasan a prioridad baja mientras juegas.', 'Browsers, Discord, OneDrive… drop to low priority while you play.'],
    ['boostTimer', 'Temporizador de 0,5 ms', '0.5 ms timer', 'Fotogramas más regulares en Windows 10. En Windows 11 apenas cambia.', 'Steadier frames on Windows 10. On Windows 11 it barely changes.'],
    ['boostStandby', 'Vaciar memoria en espera', 'Purge standby memory', 'Normalmente no hace falta y puede causar tirones: Windows ya libera esa memoria solo.', 'Usually not needed and it can cause stutter: Windows already frees that memory by itself.'],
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
      if (!view.launched) toast(t(`Todo listo, pero no pude abrir ${game.name}: ábrelo tú y Game Boost lo toma al instante.`, `All set, but ${game.name} could not be opened: start it yourself and Game Boost takes over at once.`), 'bad')
      else toast(t(`Abriendo ${game.name} con Game Boost.`, `Opening ${game.name} with Game Boost.`), 'ok')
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
      <PageHead />

      <div className="card quick">
        <div className="spread">
          <div>
            <span className="tag">{t('Último juego', 'Last game')}</span>
            <div className="quick-game">{top ? top.name : t('Abre un juego y aparecerá aquí', 'Open a game and it shows up here')}</div>
            <p className="sub">{top ? `${ago(top.played)}${top.plays ? t(` · ${top.plays} partidas`, ` · ${top.plays} sessions`) : ''} · ${launcher[top.launcher] ?? '.exe'}` : t('Bear Performance reconoce los juegos que abres y los añade solo.', 'Bear Performance recognises the games you open and adds them by itself.')}</p>
          </div>
          {top && (
            <button className="btn play big" disabled={!!busy} onClick={() => play(top)}>
              {busy === 'play:' + top.path ? <Spinner /> : <Icon name="play" />}{t('Jugar', 'Play')}
            </button>
          )}
        </div>
        <div className="settings-row" style={{ marginTop: 12 }}>
          <div><strong>{t('Detectar los juegos que abras', 'Spot the games you open')}</strong><span>{t('Los que se abren a pantalla completa se añaden solos a la lista.', 'The ones that open full screen are added to the list by themselves.')}</span></div>
          <Switch label={t('Detectar los juegos que abras', 'Spot the games you open')} checked={prefs.autoDetect} onChange={(v) => savePrefs({ ...prefs, autoDetect: v })} />
        </div>
      </div>

      <div className="card">
        <div className="spread">
          <div>
            <h3>Game Boost</h3>
            <p className="sub" aria-live="polite">
              {session ? t(`Jugando a ${session.game}. ${session.lowered} apps de fondo en prioridad baja`, `Playing ${session.game}. ${session.lowered} background apps at low priority`) + (session.closed ? t(` y ${session.closed} cerradas.`, ` and ${session.closed} closed.`) : '.')
                : prefs.boost ? t('Activo. Esperando a que abras un juego.', 'On. Waiting for a game to start.') : t('Apagado.', 'Off.')}
            </p>
          </div>
          <div className="row">
            {session && <span className="pill ok">{t('En partida', 'In game')}</span>}
            <Switch label="Game Boost" checked={prefs.boost} onChange={(v) => savePrefs({ ...prefs, boost: v })} />
          </div>
        </div>
        <button className="more" aria-expanded={more} onClick={() => setMore(!more)}><Icon name="chevron" style={{ transform: more ? 'rotate(180deg)' : 'none' }} />{t('Opciones', 'Options')}</button>
        {more && <div style={{ marginTop: 10 }}>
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
            <div><strong>{t('Vaciar la RAM en espera cuando la libre baje de', 'Purge standby RAM when free memory drops under')}</strong><span>{t('Cuanto más bajo, menos veces se vacía.', 'The lower, the less often it is purged.')}</span></div>
            <select value={prefs.boostFreeMb} disabled={!prefs.boostStandby} onChange={(e) => savePrefs({ ...prefs, boostFreeMb: Number(e.target.value) })}>
              {[512, 1024, 2048, 4096].map((mb) => <option key={mb} value={mb}>{mb >= 1024 ? mb / 1024 + ' GB' : mb + ' MB'}</option>)}
            </select>
          </div>
        </div>}
      </div>

      {prefs.boost && <CloseApps />}

      {prefs.boost && !prefs.tray && <div className="notice">{t('Game Boost funciona mientras Bear Performance está abierto: minimízalo en vez de cerrarlo.', 'Game Boost works while Bear Performance is open: minimize it instead of closing it.')}</div>}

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
            <p className="sub">{t('«Optimizar» le asigna la gráfica potente. También puedes arrastrar aquí el juego.', '"Optimize" assigns it the powerful graphics card. You can also drag the game here.')}</p>
          </div>
          <div className="row wrap" style={{ justifyContent: 'flex-end' }}>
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

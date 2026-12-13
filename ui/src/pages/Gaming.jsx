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
  const session = data?.boost?.session

  return (
    <div className="page">
      <PageHead title={t('Juegos y Boost', 'Games & Boost')} text={t('Game Boost detecta tus juegos al abrirlos y prepara el PC; al cerrarlos todo vuelve a como estaba.', 'Game Boost spots your games when they open and gets the PC ready; when they close everything goes back.')} />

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

      <div className="card">
        <div className="card-head">
          <div>
            <h3>{t('Tus juegos', 'Your games')}</h3>
            <p className="sub">{t('Optimizar un juego: GPU de alto rendimiento, sin optimizaciones de pantalla completa, prioridad alta y tráfico de red prioritario (DSCP 46).', 'Optimizing a game: high-performance GPU, no fullscreen optimizations, high priority and priority network traffic (DSCP 46).')}</p>
          </div>
          <div className="row">
            <button className="btn" disabled={!!busy} onClick={() => run('detect', 'detect_games', undefined, (v) => toast(t(`${v.found} juegos encontrados, ${v.added} nuevos.`, `${v.found} games found, ${v.added} new.`), 'ok'))}>
              {busy === 'detect' ? <Spinner /> : <Icon name="search" />}{t('Buscar juegos', 'Find games')}
            </button>
            <button className="btn" disabled={!!busy} onClick={() => run('add', 'add_game')}><Icon name="plus" />{t('Añadir .exe', 'Add .exe')}</button>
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
                    <div className="grow"><strong>{g.name}</strong><span className="mono">{g.path}</span></div>
                    {g.optimized ? <span className="pill ok">{t('Optimizado', 'Optimized')}</span> : <span className="pill">{t('Sin optimizar', 'Not optimized')}</span>}
                    {g.optimized
                      ? <button className="btn" disabled={!!busy} onClick={() => run(g.path, 'restore_game', { path: g.path })}><Icon name="undo" />{t('Restaurar', 'Restore')}</button>
                      : <button className="btn" disabled={!!busy} onClick={() => run(g.path, 'optimize_game', { path: g.path })}>{busy === g.path ? <Spinner /> : <Icon name="bolt" />}{t('Optimizar', 'Optimize')}</button>}
                    <button className="btn ghost danger" aria-label={t('Quitar', 'Remove')} title={t('Quitar de la lista', 'Remove from list')} disabled={!!busy} onClick={() => run(g.path, 'remove_game', { path: g.path })}><Icon name="trash" /></button>
                  </div>
                ))}
              </div>
            )}
      </div>
    </div>
  )
}

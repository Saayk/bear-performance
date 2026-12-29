// Bear Performance — by Bear Client · developed by Saayk · MIT License
// The graphics inside each game's own settings file, by levels, with a copy of the original.
import { useEffect, useState } from 'react'
import { call } from '../api.js'
import { Change, GAMES, Icon, LEVELS, Levels, PageHead, Spinner, errorText, useAction, useCommand, useT, useToast } from '../ui.jsx'

export default function GameSettings() {
  const t = useT()
  const toast = useToast()
  const games = useCommand('game_settings')
  const [id, setId] = useState('')
  const [level, setLevel] = useState('rendimiento')
  const [busy, run] = useAction()
  const list = games.data ?? []
  const game = list.find((g) => g.id === id)

  const choose = (g) => { setId(g.id); setLevel(g.level || 'rendimiento') }
  useEffect(() => { if (!id && games.data?.length) choose(games.data[0]) }, [games.data, id])

  const plan = useCommand(id ? 'game_plan' : null, { id, level }, [id, level])
  const items = plan.loading ? null : plan.data

  const apply = () => run('apply', async () => {
    if (await call('apply_game_settings', { id, level }) === false) return
    toast(t(`Listo: ${game.name} queda en ${LEVELS[level][0]}. Ábrelo y compruébalo.`, `Done: ${game.name} is now at ${LEVELS[level][1]}. Open it and check.`), 'ok')
    await games.reload()
  })
  const restore = () => run('restore', async () => {
    await call('restore_game_settings', { id })
    toast(t(`${game.name} vuelve a sus gráficos de antes.`, `${game.name} is back to its previous graphics.`), 'ok')
    await Promise.all([games.reload(), plan.reload()])
  })

  return (
    <div className="page">
      <PageHead><button className="btn ghost" disabled={games.loading} onClick={games.reload}><Icon name="refresh" />{t('Buscar otra vez', 'Look again')}</button></PageHead>
      {games.error && <div className="notice warn">{errorText(games.error, t)}</div>}
      {!games.data && !games.error && <div className="card"><div className="skeleton" style={{ height: 200 }} /></div>}
      {games.data && !list.length && <div className="card"><h3>{t('No encontré ningún juego compatible', 'I found no compatible game')}</h3><p className="sub">{t('Los juegos crean su archivo de ajustes la primera vez que se abren. Abre el tuyo, ciérralo y pulsa «Buscar otra vez».', 'Games create their settings file the first time they open. Open yours, close it and press "Look again".')}</p></div>}
      {game && (
        <div className="gal">
          <div className="col">
            <div className="card list">
              {list.map((g) => (
                <button key={g.id} className="app-chip" aria-pressed={g.id === id} onClick={() => choose(g)}>
                  <span className="grow">{g.name}</span>
                  {g.level && <span className="pill ok">{t(LEVELS[g.level]?.[0], LEVELS[g.level]?.[1])}</span>}
                </button>
              ))}
            </div>
            <Levels value={level} onChange={setLevel} />
          </div>
          <div className="col">
            <div className="card plan">
              <h3>{game.name}</h3>
              <p className="sub mono">{game.path}</p>
              {plan.error ? <div className="notice warn">{errorText(plan.error, t)}</div>
                : !items ? <div className="skeleton" style={{ height: 180, marginTop: 12 }} />
                  : !items.length ? <div className="empty">{t('Ya está tan bajo como este nivel, o más. Prueba uno más fuerte.', 'Already as low as this level, or lower. Try a stronger one.')}</div>
                    : items.map((i) => <Change key={i.section + i.key} item={i} />)}
            </div>
            <div className="act">
              <span className="muted small grow">{t('Cierra el juego antes de aplicar.', 'Close the game before applying.')}</span>
              {game.level != null && <button className="btn big" disabled={!!busy} onClick={restore}>{busy === 'restore' ? <Spinner /> : <Icon name="undo" />}{t('Volver a como estaba', 'Put it back')}</button>}
              <button className="btn go big" disabled={!!busy || !items?.length} onClick={apply}>{busy === 'apply' ? <Spinner /> : <Icon name="bolt" />}{t('Aplicar', 'Apply')}</button>
            </div>
          </div>
        </div>
      )}
      <div className="card">
        <h3>{t('Juegos compatibles', 'Compatible games')}</h3>
        <p className="sub">{Object.values(GAMES).join(' · ')}</p>
        <p className="sub" style={{ marginTop: 8 }}>{t('VALORANT, League of Legends y otros guardan sus gráficos en su servidor o los protegen, así que ahí no se tocan: mira los consejos en Perfiles.', 'VALORANT, League of Legends and others keep their graphics on their server or protect them, so they are left alone: see the tips in Profiles.')}</p>
      </div>
    </div>
  )
}

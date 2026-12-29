// Bear Performance — by Bear Client · developed by Saayk · MIT License
// One button for the game, the graphics card, the processor and Windows, showing everything it will do.
import { useEffect, useState } from 'react'
import { call } from '../api.js'
import { CPU_MODES, Change, Icon, LEVELS, Levels, PageHead, Spinner, Switch, applyReport, date, errorText, failureText, useAction, useApp, useCommand, useT, useToast } from '../ui.jsx'

const PARTS = {
  game: ['gamesettings', 'Juego', 'Game', 'Baja los gráficos en el propio juego. Es lo que más FPS da.', 'Lowers the graphics in the game itself. It gives the most FPS.'],
  gpu: ['gpu', 'Gráfica', 'Graphics card', 'Que la tarjeta no se duerma ni gaste en adornos del escritorio.', 'So the card does not doze off or spend effort on desktop effects.'],
  cpu: ['cpu', 'Procesador', 'Processor', 'Cuánto se apura en subir de velocidad.', 'How eagerly it speeds up.'],
  windows: ['optimize', 'Windows', 'Windows', 'Menos cosas en segundo plano y más prioridad para el juego.', 'Fewer background things and more priority for the game.'],
  play: ['gaming', 'Al jugar', 'While playing', 'Enciende Game Boost: al abrir un juego le da prioridad y pausa lo que estorba. Se apaga solo al cerrarlo.', 'Turns Game Boost on: when a game opens it gets priority and what is in the way is paused. It stops when the game closes.']
}

/** The picture of a frame: how much less the card has to draw. */
function Pixels({ items }) {
  const t = useT()
  const side = (word) => items.find((i) => i.en === `Resolution (${word})`)
  const w = side('width')
  const h = side('height')
  if (!w || !h) return null
  const share = (Number(w.new) * Number(h.new)) / (Number(w.old) * Number(h.old))
  const pct = (a) => `${(100 * Number(a.new)) / Number(a.old)}%`
  return (
    <div className="card">
      <h3>{t('Lo que dibuja tu gráfica', 'What your card draws')}</h3>
      <p className="sub">{t(`${Math.round(100 * (1 - share))} % menos píxeles por fotograma`, `${Math.round(100 * (1 - share))}% fewer pixels per frame`)}</p>
      <div className="px"><span>{w.old} × {h.old}</span><div style={{ width: pct(w), height: pct(h) }}>{w.new} × {h.new}</div></div>
    </div>
  )
}

function Part({ group, skip, setSkip, level }) {
  const t = useT()
  const [open, setOpen] = useState(group.id === 'game')
  const [icon, es, en, des, den] = PARTS[group.id]
  const own = ['game', 'cpu', 'play'].includes(group.id)
  const ids = own ? [group.id] : group.items.filter((i) => !i.done).map((i) => i.id)
  const on = own ? !skip.has(group.id) : !ids.length || ids.some((id) => !skip.has(id))
  const flip = (list, off) => setSkip((s) => { const n = new Set(s); list.forEach((id) => (off ? n.add(id) : n.delete(id))); return n })
  const mode = CPU_MODES[group.mode]
  const count = group.items.length
  const left = own ? count : ids.filter((id) => !skip.has(id)).length
  return (
    <section className={'part' + (on ? '' : ' off')}>
      <header>
        <Icon name={icon} />
        <div>
          <strong>{t(es, en)}{group.id === 'game' ? `: ${group.name}` : ''}</strong>
          <p>{mode ? `${t('Modo', 'Mode')} ${t(mode[0], mode[1])}. ${t(mode[2], mode[3])}` : t(des, den)}</p>
        </div>
        <Switch label={t(es, en)} checked={on && !group.error} disabled={!!group.error || (!own && !ids.length)} onChange={(v) => flip(ids, !v)} />
      </header>
      {group.error ? <p className="notice warn">{errorText(group.error, t)}</p>
        : group.id === 'game' && !count ? <p className="muted small">{t(`Ya está tan bajo como el nivel ${LEVELS[level][0]} o más.`, `Already as low as the ${LEVELS[level][1]} level, or lower.`)}</p>
          : count > 0 && <>
            <button className="more" aria-expanded={open} onClick={() => setOpen(!open)}>
              <Icon name="chevron" style={{ transform: open ? 'rotate(180deg)' : 'none' }} />
              {own ? t(`Ver los ${count} cambios`, `See the ${count} changes`) : left ? t(`${left} por activar de ${count}: ver cuáles y para qué`, `${left} to turn on out of ${count}: see which and why`) : t(`Ver los ${count} ajustes`, `See the ${count} settings`)}
            </button>
            {open && group.items.map((i) => (own ? <Change key={i.section + i.key} item={i} />
              : <Change key={i.id} item={i} checked={i.done || !skip.has(i.id)} onCheck={() => flip([i.id], !skip.has(i.id))} />))}
          </>}
    </section>
  )
}

export default function Galactic() {
  const t = useT()
  const toast = useToast()
  const { prefs, navigate } = useApp()
  const status = useCommand('galactic_status')
  const games = useCommand('game_settings')
  const tweaks = useCommand('tweaks')
  const [game, setGame] = useState() // undefined until the games are known; '' means none
  const [level, setLevel] = useState('rendimiento')
  const [skip, setSkip] = useState(() => new Set())
  const [busy, run] = useAction()
  const active = status.data?.active

  useEffect(() => {
    if (game !== undefined || !games.data || !status.data) return
    const wanted = active?.game ?? games.data[0]?.id ?? ''
    setGame(games.data.some((g) => g.id === wanted) ? wanted : '')
    // A weak PC starts at the top level; the user can always choose another.
    setLevel(active?.level ?? (status.data.tier === 'low' ? 'galactico' : 'rendimiento'))
  }, [games.data, status.data, active, game])
  useEffect(() => { if (games.error) setGame('') }, [games.error])

  const plan = useCommand(game === undefined ? null : 'galactic_plan', { game: game || null, level }, [game, level])
  const refresh = () => Promise.all([status.reload(), plan.reload(), tweaks.reload()])

  const activate = () => run('on', async () => {
    const report = await call('galactic_apply', { game: game || null, level, skip: [...skip] })
    if (!applyReport(report, tweaks.data?.tweaks, prefs.language, t, toast)) return
    await refresh()
  })
  const deactivate = () => run('off', async () => {
    const r = await call('galactic_undo')
    if (r === false) return
    toast(r.failed.length ? r.failed.map((f) => failureText(f, tweaks.data?.tweaks, prefs.language, t)).join(' · ') : t('Modo Galáctico desactivado. Todo está como antes.', 'Galactic Mode is off. Everything is as before.'), r.failed.length ? 'bad' : 'ok')
    await refresh()
  })

  const groups = plan.data ?? []
  return (
    <div className="page">
      <PageHead />
      {active && (
        <div className="card spread active-mode">
          <div>
            <h3>{t('Modo Galáctico activado', 'Galactic Mode is on')}</h3>
            <p className="sub">{active.gameName ? `${active.gameName} · ` : ''}{t('Nivel', 'Level')} {t(LEVELS[active.level]?.[0], LEVELS[active.level]?.[1])} · {date(active.at, prefs.language)}. {status.data.after ? '' : t('Mide tus FPS para ver cuánto ganaste.', 'Measure your FPS to see what you gained.')}</p>
          </div>
          <div className="row">
            <button className="btn" onClick={() => navigate('fps')}><Icon name="fps" />{t('Medir FPS', 'Measure FPS')}</button>
            <button className="btn" disabled={!!busy} onClick={deactivate}>{busy === 'off' ? <Spinner /> : <Icon name="undo" />}{t('Desactivar', 'Turn off')}</button>
          </div>
        </div>
      )}
      <div className="gal">
        <div className="col">
          <div className="card">
            <h3>{t('1. Tu juego', '1. Your game')}</h3>
            <p className="sub">{t('Para bajar también sus gráficos.', 'To lower its graphics too.')}</p>
            <select className="wide" value={game ?? ''} disabled={!games.data} onChange={(e) => setGame(e.target.value)} aria-label={t('Tu juego', 'Your game')}>
              {(games.data ?? []).map((g) => <option key={g.id} value={g.id}>{g.name}</option>)}
              <option value="">{t('Todos: solo ajustar el PC', 'All of them: only tune the PC')}</option>
            </select>
            {games.data?.length === 0 && <p className="muted small">{t('No encontré ajustes de juegos compatibles. Abre el juego una vez y vuelve aquí.', 'I found no settings of compatible games. Open the game once and come back.')} <button className="link" onClick={() => navigate('gamesettings')}>{t('Ver cuáles', 'See which')}</button></p>}
          </div>
          <div className="card">
            <h3>{t('2. Cuánto quieres apretar', '2. How far to push')}</h3>
            <Levels value={level} onChange={setLevel} />
          </div>
          <Pixels items={groups.find((g) => g.id === 'game')?.items ?? []} />
        </div>
        <div className="col">
          <div className="card plan">
            <h3>{t('3. Qué va a hacer', '3. What it will do')}</h3>
            <p className="sub">{t('Quita lo que no quieras.', 'Turn off what you do not want.')}</p>
            {plan.error ? <div className="notice warn">{errorText(plan.error, t)}</div>
              : !plan.data ? <div className="skeleton" style={{ height: 260 }} />
                : groups.map((g) => <Part key={g.id + (g.name ?? '')} group={g} skip={skip} setSkip={setSkip} level={level} />)}
          </div>
          <div className="act">
            <span className="muted small grow">{t('Se guarda una copia de cada valor antes de empezar.', 'A copy of every value is saved before starting.')}</span>
            <button className="btn go big" disabled={!!busy || !plan.data || game === undefined} onClick={activate}>{busy === 'on' ? <Spinner /> : <Icon name="galactic" />}{busy === 'on' ? t('Aplicando…', 'Applying…') : active ? t('Aplicar cambios', 'Apply changes') : t('Activar', 'Turn on')}</button>
          </div>
        </div>
      </div>
    </div>
  )
}

// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Home: which part holds the games back, the way into Galactic Mode, and what is left to turn on.
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, Ring, Spinner, Switch, applyReport, date, errorText, pick, useApp, useCommand, useCountUp, useT, useToast } from '../ui.jsx'

/** One part of the PC as a tube that fills up. */
function Tube({ label, value, hot }) {
  const shown = useCountUp(value, 700)
  return (
    <div className={hot ? 'hot' : ''}>
      <b>{shown == null || value == null ? '—' : `${Math.round(shown)}%`}</b>
      <div className="tube"><i style={{ height: `${value ?? 0}%` }} /></div>
      <span>{label}</span>
    </div>
  )
}

/** What the last measurement says is full, in words. */
const LIMITS = {
  gpu: [['Tu gráfica es lo que te frena', 'Your graphics card is holding you back'], ['Va al máximo mientras el procesador espera. Bajar lo que dibuja en cada fotograma es lo que más FPS te da.', 'It runs flat out while the processor waits. Lowering what it draws in every frame gives you the most FPS.']],
  cpu: [['Tu procesador es lo que te frena', 'Your processor is holding you back'], ['La gráfica espera por él. Quitarle trabajo de fondo y bajar la distancia de dibujado es lo que más FPS te da.', 'The graphics card waits for it. Taking background work off it and lowering draw distance gives you the most FPS.']],
  ram: [['Te falta memoria RAM', 'You are short of RAM'], ['Está llena, y cuando pasa eso Windows usa el disco y el juego da tirones. Cierra apps al jugar.', 'It is full, and then Windows uses the drive and the game stutters. Close apps while playing.']],
  none: [['Nada va al límite', 'Nothing is at its limit'], ['Tu PC tiene margen: seguramente un límite de FPS o la sincronización vertical del juego es lo que manda.', 'Your PC has room to spare: an FPS limit or the game\'s vertical sync is probably what decides.']],
  unknown: [['No pude ver tu gráfica', 'I could not see your graphics card'], ['Windows no me dejó leer su uso, así que no sé qué te frena. Aun así puedo afinarlo todo.', 'Windows did not let me read its usage, so I cannot tell what holds you back. I can still tune everything.']]
}

/** Settings from older versions that can make things worse, with one button to undo them. */
function Review({ data, onDone }) {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const [busy, setBusy] = useState(false)
  const ids = data?.review ?? []
  if (!ids.length) return null
  const name = (id) => {
    if (id.startsWith('game:')) return id.slice(5).split('\\').pop()
    const x = data.tweaks.find((tw) => tw.id === id)
    return x ? pick(prefs.language, [x.es[0], x.en[0]]) : id
  }
  async function run(command) {
    setBusy(true)
    try {
      const r = await call(command)
      if (r?.failed?.length) toast(t(`${r.failed.length} ajustes no se pudieron deshacer: `, `${r.failed.length} settings could not be undone: `) + r.failed.map((f) => name(f.id)).join(', '), 'bad')
      else if (r?.restored) toast(t('Hecho. Reinicia el PC para que tenga efecto.', 'Done. Restart the PC for it to take effect.'), 'ok')
      await onDone()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy(false) }
  }
  return (
    <div className="card review">
      <div>
        <h3>{t('Hay ajustes de versiones antiguas que pueden ir en tu contra', 'Some settings from older versions may be working against you')}</h3>
        <p className="sub">{t('Pueden empeorar el internet, los FPS o la seguridad en algunos PC: ', 'On some PCs they can worsen internet, FPS or security: ')}{ids.map(name).join(', ')}.</p>
      </div>
      <div className="row">
        <button className="btn ghost" disabled={busy} onClick={() => run('keep_old_changes')}>{t('Dejarlos', 'Keep them')}</button>
        <button className="btn primary" disabled={busy} onClick={() => run('fix_old_changes')}>{busy ? <Spinner /> : <Icon name="undo" />}{t('Deshacerlos', 'Undo them')}</button>
      </div>
    </div>
  )
}

export default function Overview() {
  const t = useT()
  const toast = useToast()
  const { live, navigate, prefs, savePrefs } = useApp()
  const galactic = useCommand('galactic_status').data
  const tweaks = useCommand('tweaks')
  const [busy, setBusy] = useState(false)

  // Only what is recommended for this PC counts: advanced settings are a choice, not something missing.
  const wanted = (tweaks.data?.tweaks ?? []).filter((x) => x.recommended && x.state !== 'unsupported')
  const pending = wanted.filter((x) => x.state === 'off')
  const score = tweaks.data ? (wanted.length ? Math.round((100 * (wanted.length - pending.length)) / wanted.length) : 100) : null

  async function optimize() {
    setBusy(true)
    try {
      applyReport(await call('apply_tweaks', { ids: pending.map((x) => x.id) }), tweaks.data?.tweaks, prefs.language, t, toast)
      await tweaks.reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy(false) }
  }

  const failed = tweaks.error && !tweaks.data
  const measured = galactic?.limits
  const kind = measured?.limits.kind
  const [headline, reason] = LIMITS[kind] ?? [['Descubre qué frena tus juegos', 'Find out what holds your games back'], ['Mide una vez con el juego abierto y te digo qué pieza va al límite. O activa ya el Modo Galáctico: ajusta juego, gráfica, procesador y Windows de una vez.', 'Measure once with the game open and I will tell you which part is at its limit. Or turn Galactic Mode on now: it tunes game, card, processor and Windows at once.']]
  const tubes = measured
    ? [['gpu', t('Gráfica', 'Graphics'), measured.limits.gpu], ['cpu', t('Procesador', 'Processor'), measured.limits.cpu], ['cpu', t('Un núcleo', 'One core'), measured.limits.core], ['ram', t('Memoria', 'Memory'), measured.limits.ram]]
    : [['', t('Gráfica', 'Graphics'), live?.gpu], ['', t('Procesador', 'Processor'), live?.cpu], ['', t('Memoria', 'Memory'), live?.ram]]
  // The processor counts as full because of the whole or because of one core: only the fuller one turns red.
  const hot = (id, i) => id === kind && (id !== 'cpu' || (measured.limits.core >= measured.limits.cpu ? i === 2 : i === 1))
  const { active, before, after } = galactic ?? {}
  return (
    <div className="page">
      <Review data={tweaks.data} onDone={tweaks.reload} />

      <div className="card home">
        <div>
          <h3 className="big">{pick(prefs.language, headline)}</h3>
          <p>{pick(prefs.language, reason)}</p>
          <div className="row wrap">
            <button className="btn go big" onClick={() => navigate('galactic')}><Icon name="galactic" />{active ? t('Ver el Modo Galáctico', 'See Galactic Mode') : t('Activar Modo Galáctico', 'Turn on Galactic Mode')}</button>
            <button className="btn big" onClick={() => navigate('fps')}><Icon name="fps" />{measured ? t('Medir otra vez', 'Measure again') : t('Medir mi juego', 'Measure my game')}</button>
          </div>
        </div>
        <div>
          <div className="neck" style={{ gridTemplateColumns: `repeat(${tubes.length}, 1fr)` }}>{tubes.map(([id, label, value], i) => <Tube key={label} label={label} value={value} hot={!!measured && hot(id, i)} />)}</div>
          <p className="muted small neck-note">{measured ? t(`Medido jugando a ${measured.game}`, `Measured while playing ${measured.game}`) : t('Uso de tu PC ahora mismo, sin juego medido', 'Your PC\'s usage right now, no game measured')}</p>
        </div>
      </div>

      {active && (
        <div className="card result">
          <div>
            <span className="muted small">{after ? t(`FPS medidos en ${after.game}`, `FPS measured in ${after.game}`) : t('Modo Galáctico activado', 'Galactic Mode is on')}</span>
            {after ? <div className="ba">{before && <><b className="old">{Math.round(before.stats.avg)}</b><Icon name="arrow" /></>}<b className="metal">{Math.round(after.stats.avg)}</b></div> : <div className="ba"><b className="metal">{active.gameName || t('Todo el PC', 'The whole PC')}</b></div>}
          </div>
          <div>
            <h3>{after && before ? t(`Los peores momentos pasaron de ${Math.round(before.stats.low1)} a ${Math.round(after.stats.low1)} FPS`, `The worst moments went from ${Math.round(before.stats.low1)} to ${Math.round(after.stats.low1)} FPS`) : t('Mide para ver cuánto ganaste', 'Measure to see what you gained')}</h3>
            <p className="sub">{after ? t(`Medido el ${date(after.created, prefs.language)}, sin estimaciones.`, `Measured on ${date(after.created, prefs.language)}, no estimates.`) : t('Aquí solo salen FPS medidos de verdad en tu PC, nunca estimaciones.', 'Only FPS really measured on your PC show up here, never estimates.')}</p>
            {!after && <button className="btn" style={{ marginTop: 12 }} onClick={() => navigate('fps')}><Icon name="fps" />{t('Medir FPS', 'Measure FPS')}</button>}
          </div>
        </div>
      )}

      <div className="card hero">
        <Ring value={score} label={t('Listo', 'Ready')} />
        <div>
          <h3>{failed ? t('No pude leer los ajustes de Windows', 'I could not read the Windows settings') : score == null ? t('Comprobando tu PC…', 'Checking your PC…') : pending.length ? t('Tu PC se puede preparar mejor', 'Your PC can be set up better') : t('Tu PC está listo para jugar', 'Your PC is ready to play')}</h3>
          <p className="sub">
            {failed ? errorText(tweaks.error, t)
              : score == null ? t('Un momento.', 'One moment.')
                : pending.length ? (pending.length === 1 ? t('Falta 1 ajuste recomendado. Se puede deshacer.', '1 recommended setting is missing. It can be undone.') : t(`Faltan ${pending.length} ajustes recomendados. Todos se pueden deshacer.`, `${pending.length} recommended settings are missing. All of them can be undone.`))
                  : t('Todo lo recomendado para este PC está activo.', 'Everything recommended for this PC is on.')}
          </p>
        </div>
        <div className="actions">
          {failed ? <button className="btn big" onClick={tweaks.reload}><Icon name="refresh" />{t('Reintentar', 'Try again')}</button>
            : <button className="btn primary big" disabled={busy || !pending.length} onClick={optimize}>{busy ? <Spinner /> : <Icon name={score != null && !pending.length ? 'check' : 'bolt'} />}{busy ? t('Aplicando…', 'Applying…') : score != null && !pending.length ? t('Optimizado', 'Optimized') : t('Optimizar', 'Optimize')}</button>}
        </div>
      </div>

      <div className="card spread">
        <div>
          <h3>Game Boost</h3>
          <p className="sub">{t('Al abrir un juego le da prioridad y pausa lo que estorba. Al cerrarlo, todo vuelve a como estaba.', 'When a game opens it gets priority and what is in the way is paused. When it closes, everything goes back.')}</p>
        </div>
        <Switch label="Game Boost" checked={prefs.boost} onChange={(v) => savePrefs({ ...prefs, boost: v })} />
      </div>
    </div>
  )
}

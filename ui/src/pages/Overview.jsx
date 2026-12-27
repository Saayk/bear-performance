// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Home: one button that applies what is right for this PC, and what is going on right now.
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, Ring, Spark, Spinner, Switch, applyReport, bytes, errorText, pick, useApp, useCommand, useCountUp, useT, useToast } from '../ui.jsx'

function Metric({ icon, label, value, unit, values, foot }) {
  const shown = useCountUp(value, 700)
  return (
    <div className="card metric">
      <span className="label"><Icon name={icon} />{label}</span>
      <div className="num">{shown == null ? '—' : Math.round(shown)}<small>{value == null ? '' : unit}</small></div>
      <Spark values={values} />
      <div className="foot">{foot}</div>
    </div>
  )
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
  const { samples, live, navigate, prefs, savePrefs } = useApp()
  const tweaks = useCommand('tweaks')
  const mine = useCommand('pc_profile').data
  const [busy, setBusy] = useState(false)

  // Only what is recommended for this PC counts: advanced settings are a choice, not something missing.
  const wanted = (tweaks.data?.tweaks ?? []).filter((x) => x.recommended && x.state !== 'unsupported')
  const pending = wanted.filter((x) => x.state === 'off')
  const score = tweaks.data ? (wanted.length ? Math.round((100 * (wanted.length - pending.length)) / wanted.length) : 100) : null
  const temp = (v) => (v != null ? v + ' °C' : '')

  async function optimize() {
    setBusy(true)
    try {
      applyReport(await call('apply_tweaks', { ids: pending.map((x) => x.id) }), tweaks.data?.tweaks, prefs.language, t, toast)
      await tweaks.reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy(false) }
  }

  const failed = tweaks.error && !tweaks.data
  return (
    <div className="page">
      <Review data={tweaks.data} onDone={tweaks.reload} />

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
          <div className="row wrap links">
            <button className="link" onClick={() => navigate('optimize')}>{t('Ver los ajustes uno a uno', 'See the settings one by one')}</button>
            <button className="link" onClick={() => navigate('profiles')}>{t('Perfiles por juego', 'Profiles by game')}</button>
          </div>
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

      <div className="grid three">
        <Metric icon="cpu" label="CPU" value={live?.cpu} unit="%" values={samples.map((s) => s.cpu)} foot={<span>{temp(live?.cpuTemperature)}</span>} />
        <Metric icon="gpu" label="GPU" value={live?.gpu} unit="%" values={samples.map((s) => s.gpu)} foot={<span>{temp(live?.gpuTemperature)}</span>} />
        <Metric icon="ram" label="RAM" value={live?.ram} unit="%" values={samples.map((s) => s.ram)} foot={<span>{bytes(live?.ramUsed)} / {bytes(live?.ramTotal)}</span>} />
      </div>

      {mine?.reasons?.length > 0 && (
        <div className="card mypc">
          <h3>{t('Consejos para tu PC', 'Tips for your PC')}</h3>
          {mine.changed && <div className="notice warn" style={{ margin: '8px 0' }}>{t('Tu hardware cambió desde el último análisis. Vuelve a analizarlo en Ajustes.', 'Your hardware changed since the last analysis. Analyze it again in Settings.')}</div>}
          <ul className="reasons">{mine.reasons.slice(0, 3).map((r, i) => <li key={i}>{t(r.es, r.en)}</li>)}</ul>
        </div>
      )}
    </div>
  )
}

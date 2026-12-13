// Bear Performance — by Bear Client · developed by Saayk · MIT License
// FPS meter: live counter, single measurement and an A/B test with Game Boost off and on.
import { useEffect, useRef, useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spark, Spinner, date, errorText, useApp, useCommand, useCountUp, useT, useToast } from '../ui.jsx'

const fmt = (v) => (v == null ? '—' : Math.round(v))
const change = (a, b) => (a && b ? ((b - a) / a) * 100 : null)

function Delta({ from, to }) {
  const d = change(from, to)
  if (d == null) return <span className="muted">—</span>
  return <span className={'delta ' + (d >= 0 ? 'up' : 'down')}>{d >= 0 ? '+' : ''}{d.toFixed(1)}%</span>
}

function Compare({ result, t }) {
  const rows = [['avg', t('FPS medios', 'Average FPS')], ['low1', t('1% mínimos', '1% lows')], ['low01', t('0,1% mínimos', '0.1% lows')]]
  const top = Math.max(1, ...rows.flatMap(([k]) => [result.off[k] ?? 0, result.on[k] ?? 0]))
  return (
    <div className="card">
      <div className="card-head">
        <div>
          <h3>{t('Resultado', 'Result')}: {result.game}</h3>
          <p className="sub">{t('Gris: sin Bear Performance (Game Boost apagado). Plata: con Bear Performance.', 'Grey: without Bear Performance (Game Boost off). Silver: with Bear Performance.')}</p>
        </div>
        <div style={{ textAlign: 'right' }}>
          <div className="muted small">{t('FPS medios', 'Average FPS')}</div>
          <div style={{ fontSize: 26 }}><Delta from={result.off.avg} to={result.on.avg} /></div>
        </div>
      </div>
      <div className="compare">
        {rows.map(([k, label]) => [
          <span key={k + 'l'} className="muted small">{label}</span>,
          <div key={k + 'b'} style={{ display: 'grid', gap: 5 }}>
            <div className="bar off"><i style={{ width: (100 * (result.off[k] ?? 0)) / top + '%' }} /></div>
            <div className="bar"><i style={{ width: (100 * (result.on[k] ?? 0)) / top + '%' }} /></div>
          </div>,
          <span key={k + 'v'} className="mono" style={{ textAlign: 'right' }}>{fmt(result.off[k])} → <b>{fmt(result.on[k])}</b><br /><Delta from={result.off[k]} to={result.on[k]} /></span>
        ])}
      </div>
    </div>
  )
}

export default function Fps() {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const [live, setLive] = useState(null)
  const [error, setError] = useState(null)
  const [pid, setPid] = useState(null)
  const [trace, setTrace] = useState([])
  const [seconds, setSeconds] = useState(30)
  const [busy, setBusy] = useState(null) // { kind, total, left }
  const [result, setResult] = useState(null)
  const history = useCommand('fps_history')
  const timer = useRef()

  // Poll the live counter once a second.
  useEffect(() => {
    let alive = true
    const tick = async () => {
      try {
        const v = await call('fps_live')
        if (!alive) return
        setLive(v)
        setError(null)
      } catch (e) {
        if (alive) setError(e)
      }
    }
    tick()
    const id = setInterval(tick, 1000)
    return () => { alive = false; clearInterval(id) }
  }, [])

  const apps = live?.apps ?? []
  // Follow the game in front unless the user picked one.
  const chosen = apps.find((a) => a.pid === pid) ?? apps.find((a) => a.foreground) ?? apps[0]
  useEffect(() => {
    if (chosen) setTrace((list) => [...list.slice(-59), chosen.fps])
  }, [live]) // eslint-disable-line react-hooks/exhaustive-deps
  const shown = useCountUp(chosen?.fps ?? null, 600)

  function countdown(total) {
    clearInterval(timer.current)
    const started = Date.now()
    setBusy((b) => ({ ...b, total, left: total }))
    timer.current = setInterval(() => setBusy((b) => (b ? { ...b, left: Math.max(0, total - (Date.now() - started) / 1000) } : b)), 500)
  }

  async function run(kind) {
    if (!chosen) return
    setResult(null)
    setBusy({ kind })
    countdown(kind === 'compare' ? seconds * 2 + 7 : seconds)
    try {
      if (kind === 'compare') {
        setResult(await call('fps_compare', { pid: chosen.pid, seconds }))
      } else {
        const r = await call('fps_measure', { pid: chosen.pid, seconds })
        toast(t(`${r.game}: ${fmt(r.stats.avg)} FPS medios, ${fmt(r.stats.low1)} en el 1% más bajo.`, `${r.game}: ${fmt(r.stats.avg)} average FPS, ${fmt(r.stats.low1)} 1% low.`), 'ok')
      }
      history.reload()
    } catch (e) {
      toast(errorText(e, t), 'bad')
    } finally {
      clearInterval(timer.current)
      setBusy(null)
    }
  }
  useEffect(() => () => clearInterval(timer.current), [])

  const label = { off: t('Sin Bear Performance', 'Without Bear Performance'), on: t('Con Bear Performance', 'With Bear Performance'), manual: t('Medición', 'Measurement') }

  return (
    <div className="page">
      <PageHead title={t('Medidor de FPS', 'FPS meter')} text={t('Cuenta los fotogramas que tu juego entrega a Windows, sin inyectarse en él. Abre el juego, vuelve aquí y elige qué medir.', 'Counts the frames your game hands to Windows, without injecting into it. Start the game, come back here and pick what to measure.')} />

      {error && <div className="notice warn">{errorText(error, t)}</div>}

      <div className="card fps-live">
        <div>
          <div className="fps-big">{shown == null ? '—' : Math.round(shown)}<small>FPS</small></div>
          <div className="muted small" style={{ marginTop: 6 }}>{chosen ? chosen.name : t('Esperando a un juego…', 'Waiting for a game…')}</div>
        </div>
        <div>
          <Spark values={trace} max={Math.max(60, ...trace) * 1.15} />
          <div className="row wrap" style={{ marginTop: 12 }}>
            {apps.slice(0, 6).map((a) => (
              <button key={a.pid} className="app-chip" style={{ width: 'auto' }} aria-pressed={chosen?.pid === a.pid} onClick={() => setPid(a.pid)}>
                <span className="grow">{a.name}</span>
                <span className="mono muted">{fmt(a.fps)}</span>
              </button>
            ))}
            {!apps.length && !error && <span className="muted small">{t('Ningún programa está dibujando fotogramas ahora mismo.', 'No program is drawing frames right now.')}</span>}
          </div>
        </div>
      </div>

      <div className="card">
        <div className="spread">
          <div>
            <h3>{t('Prueba con y sin Bear Performance', 'Test with and without Bear Performance')}</h3>
            <p className="sub">{t('Mide tu juego con Game Boost apagado y después encendido, y te dice cuánto ganas. Sigue jugando en la misma zona durante toda la prueba para que sea justa.', 'Measures your game with Game Boost off and then on, and tells you the gain. Keep playing in the same spot during the whole test so it is fair.')}</p>
          </div>
          <div className="row">
            <select value={seconds} disabled={!!busy} onChange={(e) => setSeconds(Number(e.target.value))} aria-label={t('Duración', 'Duration')}>
              {[15, 30, 60].map((s) => <option key={s} value={s}>{s} s</option>)}
            </select>
            <button className="btn" disabled={!!busy || !chosen} onClick={() => run('measure')}>{busy?.kind === 'measure' ? <Spinner /> : <Icon name="fps" />}{t('Medir', 'Measure')}</button>
            <button className="btn primary" disabled={!!busy || !chosen} onClick={() => run('compare')}>{busy?.kind === 'compare' ? <Spinner /> : <Icon name="bolt" />}{t('Comparar', 'Compare')}</button>
          </div>
        </div>
        {busy?.total && (
          <div style={{ marginTop: 14 }}>
            <div className="progress"><i style={{ width: (100 * (1 - busy.left / busy.total)) + '%' }} /></div>
            <p className="muted small" style={{ margin: '8px 0 0' }}>
              {busy.kind === 'compare'
                ? (busy.total - busy.left < seconds + 2 ? t('Midiendo sin Bear Performance…', 'Measuring without Bear Performance…') : t('Midiendo con Bear Performance…', 'Measuring with Bear Performance…'))
                : t('Midiendo…', 'Measuring…')} {Math.ceil(busy.left)} s
            </p>
          </div>
        )}
        <p className="muted small" style={{ margin: '12px 0 0' }}>{t('Las optimizaciones de Windows ya aplicadas siguen activas en las dos mitades. Para medir también su efecto, haz una medición antes de aplicarlas y otra después.', 'Windows optimizations already applied stay on in both halves. To measure their effect too, take one measurement before applying them and another after.')}</p>
      </div>

      {result && <Compare result={result} t={t} />}

      <div className="card">
        <div className="card-head">
          <h3>{t('Historial', 'History')}</h3>
          {history.data?.length > 0 && <button className="btn ghost" onClick={async () => history.setData(await call('fps_clear'))}><Icon name="trash" />{t('Borrar', 'Clear')}</button>}
        </div>
        {!history.data?.length ? <div className="empty">{t('Aún no hay mediciones.', 'No measurements yet.')}</div> : (
          <div className="table-wrap">
            <table>
              <thead><tr><th>{t('Juego', 'Game')}</th><th>{t('Tipo', 'Type')}</th><th>{t('Fecha', 'Date')}</th><th className="num">{t('Medios', 'Average')}</th><th className="num">1%</th><th className="num">0,1%</th></tr></thead>
              <tbody>
                {history.data.map((r) => (
                  <tr key={r.id}>
                    <td>{r.game}</td>
                    <td>{r.label === 'on' ? <span className="pill grad">{label.on}</span> : r.label === 'off' ? <span className="pill">{label.off}</span> : <span className="pill info">{label.manual}</span>}</td>
                    <td className="muted">{date(r.created, prefs.language)}</td>
                    <td className="num">{fmt(r.stats?.avg)}</td>
                    <td className="num">{fmt(r.stats?.low1)}</td>
                    <td className="num">{fmt(r.stats?.low01)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  )
}

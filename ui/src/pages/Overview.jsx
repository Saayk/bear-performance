// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { call } from '../api.js'
import { useState } from 'react'
import { Icon, Ring, Spark, Spinner, bytes, uptime, useApp, useCommand, useCountUp, useT } from '../ui.jsx'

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

export default function Overview() {
  const t = useT()
  const { samples, live, navigate, prefs } = useApp()
  const tweaks = useCommand('tweaks')
  const hardware = useCommand('hardware')
  const memory = useCommand('pc_profile')
  const profiles = useCommand('profiles_list')
  const [analyzing, setAnalyzing] = useState(false)
  async function analyze() {
    setAnalyzing(true)
    try { memory.setData(await call('analyze_pc')); profiles.reload() } finally { setAnalyzing(false) }
  }
  const mine = memory.data
  const suggested = profiles.data?.find((p) => p.id === mine?.profile)
  const TIER = { low: ['Gama baja / media-baja', 'Entry to mid-low'], mid: ['Gama media', 'Mid-range'], high: ['Gama alta', 'High-end'] }

  const list = tweaks.data?.tweaks ?? []
  const supported = list.filter((x) => x.state !== 'unsupported')
  const active = supported.filter((x) => x.state === 'applied' || x.state === 'native')
  const pending = supported.filter((x) => x.state === 'off' && x.recommended)
  const score = supported.length ? Math.round((100 * active.length) / supported.length) : null
  const hw = hardware.data
  const gpuName = live?.gpuModel ?? hw?.gpus?.[0]?.Name
  const system = hw?.system?.[0]
  const temp = (v) => (v != null ? v + ' °C' : '')

  return (
    <div className="page">
      <div className="card hero">
        <Ring value={score} label={t('Optimizado', 'Optimized')} />
        <div>
          <h3>{score == null ? t('Analizando tu PC…', 'Analyzing your PC…') : pending.length ? t('Aún puedes ganar rendimiento', 'There is still performance to gain') : t('Tu PC está a tope', 'Your PC is fully tuned')}</h3>
          <p className="sub">
            {score == null ? t('Comprobando qué optimizaciones ya tiene Windows.', 'Checking which optimizations Windows already has.')
              : pending.length ? (pending.length === 1 ? t('1 optimización recomendada lista para aplicar. Se puede deshacer.', '1 recommended optimization ready to apply. It can be undone.') : t(`${pending.length} optimizaciones recomendadas listas para aplicar. Todas se pueden deshacer.`, `${pending.length} recommended optimizations ready to apply. All of them can be undone.`))
                : t('Todo lo recomendado está activo.', 'Everything recommended is on.')}
          </p>
        </div>
        <div className="actions">
          <button className="btn big" onClick={() => navigate('fps')}><Icon name="fps" />{t('Medir FPS', 'Measure FPS')}</button>
          <button className="btn primary big" onClick={() => navigate('optimize')}><Icon name="bolt" />{t('Optimizar', 'Optimize')}</button>
        </div>
      </div>

      <div className="grid three">
        <Metric icon="cpu" label="CPU" value={live?.cpu} unit="%" values={samples.map((s) => s.cpu)}
          foot={<><span>{temp(live?.cpuTemperature)}</span><span>{hw?.cores ? hw.cores + ' ' + t('hilos', 'threads') : ''}</span></>} />
        <Metric icon="gpu" label="GPU" value={live?.gpu} unit="%" values={samples.map((s) => s.gpu)}
          foot={<span>{temp(live?.gpuTemperature)}</span>} />
        <Metric icon="ram" label="RAM" value={live?.ram} unit="%" values={samples.map((s) => s.ram)}
          foot={<span>{bytes(live?.ramUsed)} / {bytes(live?.ramTotal)}</span>} />
      </div>

      <div className="card facts">
        <div><span>{t('Procesador', 'Processor')}</span><strong title={hw?.cpuModel}>{hw?.cpuModel ?? '—'}</strong></div>
        <div><span>{t('Gráfica', 'Graphics')}</span><strong title={gpuName}>{gpuName ?? '—'}</strong></div>
        <div><span>Windows</span><strong>{system ? system.Caption?.replace('Microsoft ', '') + ' · ' + system.BuildNumber : '—'}</strong></div>
        <div><span>{t('Encendido', 'Uptime')}</span><strong>{uptime(live?.uptime)}</strong></div>
      </div>

      <div className="card mypc">
        <div className="card-head">
          <div>
            <span className="tag">{t('Tu PC · memoria de Bear Performance', 'Your PC · Bear Performance memory')}</span>
            <h3>{mine ? t(TIER[mine.tier][0], TIER[mine.tier][1]) + (mine.specs.laptop ? t(' · portátil', ' · laptop') : '') : t('Aún no he analizado tu PC', 'I have not analyzed your PC yet')}</h3>
            <p className="sub">{mine ? t(`${mine.specs.cores} hilos · ${mine.specs.ramGb} GB de RAM · ${mine.specs.gpus.join(' + ') || 'GPU desconocida'}${mine.specs.ssd ? ' · SSD' : ''}${mine.specs.hdd ? ' · HDD' : ''}`, `${mine.specs.cores} threads · ${mine.specs.ramGb} GB RAM · ${mine.specs.gpus.join(' + ') || 'unknown GPU'}${mine.specs.ssd ? ' · SSD' : ''}${mine.specs.hdd ? ' · HDD' : ''}`) : t('Lo analizo para decirte qué configuración le sienta mejor y por qué.', 'I analyze it to tell you which setup suits it best and why.')}</p>
          </div>
          <div className="row">
            <button className="btn" disabled={analyzing} onClick={analyze}>{analyzing ? <Spinner /> : <Icon name="search" />}{mine ? t('Analizar de nuevo', 'Analyze again') : t('Analizar mi PC', 'Analyze my PC')}</button>
            {suggested && <button className="btn primary" onClick={() => navigate('profiles')}><Icon name="profiles" />{t('Perfil: ', 'Profile: ') + suggested.name}</button>}
          </div>
        </div>
        {mine?.changed && <div className="notice warn" style={{ marginBottom: 10 }}>{t('Tu hardware cambió desde el último análisis: revisa las recomendaciones.', 'Your hardware changed since the last analysis: check the recommendations.')}</div>}
        {mine && (
          <ul className="reasons">
            {mine.reasons.slice(0, 4).map((r, i) => <li key={i}>{t(r.es, r.en)}</li>)}
          </ul>
        )}
      </div>

      <div className="grid two">
        <button className="card metric" style={{ textAlign: 'left', cursor: 'pointer', color: 'inherit' }} onClick={() => navigate('gaming')}>
          <span className="label"><Icon name="gaming" />Game Boost</span>
          <strong style={{ fontSize: 15 }}>{prefs.boost ? t('Activo: prepara el PC cuando abres un juego', 'On: gets the PC ready when a game opens') : t('Apagado: actívalo para jugar con prioridad', 'Off: turn it on to play with priority')}</strong>
          <span className="muted small">{t('Prioridad, temporizador de 0,5 ms, RAM libre y servicios en pausa.', 'Priority, 0.5 ms timer, free RAM and paused services.')}</span>
        </button>
        <button className="card metric" style={{ textAlign: 'left', cursor: 'pointer', color: 'inherit' }} onClick={() => navigate('restore')}>
          <span className="label"><Icon name="restore" />{t('Todo reversible', 'Everything reversible')}</span>
          <strong style={{ fontSize: 15 }}>{tweaks.data ? t(`${tweaks.data.changes.length} cambios activos`, `${tweaks.data.changes.length} active changes`) : '…'}</strong>
          <span className="muted small">{t('Cada cambio guarda el valor anterior y se deshace con un clic.', 'Each change keeps the previous value and undoes in one click.')}</span>
        </button>
      </div>
    </div>
  )
}

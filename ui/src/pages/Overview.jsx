import { Icon, Spark, bytes, uptime, useApp, useCommand, useT } from '../ui.jsx'

function Metric({ label, value, unit, values, foot }) {
  return (
    <div className="metric">
      <span className="label">{label}</span>
      <div className="num">{value}<small>{unit}</small></div>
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
      <div className="hero">
        <div>
          <div className="score">{score ?? '—'}<small>%</small></div>
          <h3>
            {score == null ? t('Analizando tu PC…', 'Analyzing your PC…')
              : pending.length ? t(`${pending.length} mejoras recomendadas pendientes.`, `${pending.length} recommended improvements pending.`)
                : t('Todo lo recomendado está activo.', 'Everything recommended is on.')}
          </h3>
          <p className="muted small" style={{ margin: '4px 0 0' }}>
            {prefs.boost ? t('Game Boost activo', 'Game Boost on') : t('Game Boost apagado', 'Game Boost off')}
            {tweaks.data ? ' · ' + t(`${tweaks.data.changes.length} cambios reversibles`, `${tweaks.data.changes.length} reversible changes`) : ''}
          </p>
        </div>
        <div className="actions">
          <button className="btn" onClick={() => navigate('gaming')}>Game Boost</button>
          <button className="btn primary big" onClick={() => navigate('optimize')}><Icon name="bolt" />{t('Optimizar', 'Optimize')}</button>
        </div>
      </div>

      <div className="grid three">
        <Metric label="CPU" value={live?.cpu == null ? '—' : Math.round(live.cpu)} unit="%" values={samples.map((s) => s.cpu)}
          foot={<><span>{temp(live?.cpuTemperature)}</span><span>{hw?.cores ? hw.cores + ' ' + t('hilos', 'threads') : ''}</span></>} />
        <Metric label="GPU" value={live?.gpu == null ? '—' : Math.round(live.gpu)} unit={live?.gpu == null ? '' : '%'} values={samples.map((s) => s.gpu)}
          foot={<span>{temp(live?.gpuTemperature)}</span>} />
        <Metric label="RAM" value={live?.ram == null ? '—' : Math.round(live.ram)} unit="%" values={samples.map((s) => s.ram)}
          foot={<span>{bytes(live?.ramUsed)} / {bytes(live?.ramTotal)}</span>} />
      </div>

      <div className="card facts">
        <div><span>{t('Procesador', 'Processor')}</span><strong title={hw?.cpuModel}>{hw?.cpuModel ?? '—'}</strong></div>
        <div><span>{t('Gráfica', 'Graphics')}</span><strong title={gpuName}>{gpuName ?? '—'}</strong></div>
        <div><span>Windows</span><strong>{system ? system.Caption?.replace('Microsoft ', '') + ' · ' + system.BuildNumber : '—'}</strong></div>
        <div><span>{t('Encendido', 'Uptime')}</span><strong>{uptime(live?.uptime)}</strong></div>
      </div>
    </div>
  )
}

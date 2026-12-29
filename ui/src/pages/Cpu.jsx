// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Processor: how eagerly it speeds up, how much it saves and how it cools. Official Windows power settings.
import { useEffect, useState } from 'react'
import { call } from '../api.js'
import { CPU_MODES, Icon, PageHead, Related, Seg, Slide, Spinner, errorText, useAction, useCommand, useT, useToast } from '../ui.jsx'

export default function Cpu() {
  const t = useT()
  const toast = useToast()
  const { data, setData, error } = useCommand('cpu_status')
  const [busy, run] = useAction()
  const [v, setV] = useState(null)
  useEffect(() => {
    if (!data) return
    const n = data.now
    setV({ boost: Math.min(2, n.boost ?? 1), saving: Math.min(100, n.saving ?? 50), cooling: n.cooling ?? 1, top: Math.max(50, n.top ?? 100) })
  }, [data])

  const apply = (mode, tune = null) => run(mode, async () => {
    setData(await call('cpu_apply', { mode, tune }))
    toast(t('Procesador ajustado. Ya está activo.', 'Processor adjusted. It is already active.'), 'ok')
  })
  const restore = () => run('restore', async () => {
    setData(await call('cpu_restore'))
    toast(t('El procesador vuelve a como estaba.', 'The processor is back to how it was.'), 'ok')
  })

  return (
    <div className="page">
      <PageHead />
      {error && <div className="notice warn">{errorText(error, t)}</div>}
      {!v && !error && <div className="card"><div className="skeleton" style={{ height: 220 }} /></div>}
      {v && (
        <>
          <div className="card spread">
            <div>
              <h3>{data.model}</h3>
              <p className="sub">{t(`${data.threads} hilos`, `${data.threads} threads`)} · {data.applied ? t(`Modo ${CPU_MODES[data.mode]?.[0] ?? ''} puesto por Bear Performance`, `${CPU_MODES[data.mode]?.[1] ?? ''} mode set by Bear Performance`) : t('Con los valores de tu plan de energía de Windows', 'With the values of your Windows power plan')}</p>
            </div>
            {data.applied && <button className="btn" disabled={!!busy} onClick={restore}>{busy === 'restore' ? <Spinner /> : <Icon name="undo" />}{t('Volver a como estaba', 'Put it back')}</button>}
          </div>
          {data.laptop && <div className="notice">{t('Es un portátil: si se calienta mucho, «Equilibrado» o «Fresco» suelen dar FPS más estables que «Rápido».', 'This is a laptop: if it gets hot, "Balanced" or "Cool" usually give steadier FPS than "Fast".')}</div>}
          <div className="grid three">
            {data.modes.map((m) => {
              const [es, en, des, den] = CPU_MODES[m.id]
              const on = data.applied && data.mode === m.id
              return (
                <button key={m.id} className="card tool" aria-pressed={on} disabled={!!busy} onClick={() => apply(m.id)}>
                  <strong>{t(es, en)}{busy === m.id ? <Spinner /> : on ? <Icon name="check" /> : null}</strong><span>{t(des, den)}</span>
                </button>
              )
            })}
          </div>
          <div className="card">
            <h3>{t('A tu medida', 'Your own way')}</h3>
            <div className="settings-row">
              <div><strong>Turbo</strong><span>{t('Deja que el procesador pase de su velocidad normal cuando hay trabajo. Sin turbo va más fresco y más lento.', 'Lets the processor go above its normal speed under load. Without turbo it runs cooler and slower.')}</span></div>
              <Seg value={v.boost} onChange={(boost) => setV({ ...v, boost })} options={[[0, t('Apagado', 'Off')], [1, t('Normal', 'Normal')], [2, t('Agresivo', 'Aggressive')]]} />
            </div>
            <div className="settings-row">
              <div><strong>{t('Refrigeración', 'Cooling')}</strong><span>{t('Primero ventilador: sube el ruido antes que bajar la velocidad. Silencioso: baja la velocidad antes de hacer ruido.', 'Fan first: more noise before slowing down. Quiet: slows down before making noise.')}</span></div>
              <Seg value={v.cooling} onChange={(cooling) => setV({ ...v, cooling })} options={[[0, t('Silencioso', 'Quiet')], [1, t('Primero ventilador', 'Fan first')]]} />
            </div>
            <Slide label={t('Ahorro de energía', 'Power saving')} shown={`${v.saving} %`} min={0} max={100} step={5} value={v.saving} onChange={(saving) => setV({ ...v, saving })} hint={t('En 0 % sube de velocidad al instante. Más alto, tarda más en reaccionar y gasta menos.', 'At 0% it speeds up at once. Higher, it reacts later and uses less.')} />
            <Slide label={t('Velocidad máxima', 'Top speed')} shown={`${v.top} %`} min={50} max={100} step={1} value={v.top} onChange={(top) => setV({ ...v, top })} hint={t('Deja 100 % para jugar. En un portátil que se ahoga de calor, 99 % quita el turbo y baja mucho la temperatura.', 'Leave 100% to play. On a laptop that overheats, 99% drops the turbo and lowers the temperature a lot.')} />
            <div className="act">
              <span className="muted small grow">{t('Son ajustes oficiales de Windows, dentro de los límites de tu procesador.', 'These are official Windows settings, within your processor\'s limits.')}</span>
              <button className="btn go" disabled={!!busy} onClick={() => apply('propio', v)}>{busy === 'propio' ? <Spinner /> : <Icon name="check" />}{t('Aplicar mis valores', 'Apply my values')}</button>
            </div>
          </div>
        </>
      )}
      <Related title={t('Más ajustes de energía y procesador', 'More power and processor settings')} filter={(x) => x.group === 'power'} />
    </div>
  )
}

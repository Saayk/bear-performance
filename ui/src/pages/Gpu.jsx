// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Graphics card: speed, memory and power with a timed trial (NVIDIA), and the settings around it.
import { useEffect, useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Related, Slide, Spinner, Switch, bytes, errorText, useAction, useCommand, useT, useToast } from '../ui.jsx'

const PRESETS = {
  suave: ['Un empujón', 'A nudge', 'Casi cualquier gráfica lo aguanta.', 'Almost any card holds it.'],
  medio: ['Más FPS', 'More FPS', 'Un paso más. Si ves cosas raras, deshaz.', 'One step further. If anything looks odd, undo.'],
  fresca: ['Fresca y silenciosa', 'Cool and quiet', 'Gasta un 20 % menos. Pierde pocos FPS.', 'Uses 20% less power. Loses few FPS.']
}

const signed = (n) => (n > 0 ? '+' : '') + n

/** "Does everything look right?": the card goes back by itself when the time runs out. */
function Trial({ left, onKeep, onCancel, busy }) {
  const t = useT()
  const [seconds, setSeconds] = useState(left)
  const [start, setStart] = useState(false)
  useEffect(() => {
    const end = Date.now() + left * 1000
    const id = setInterval(() => {
      const s = Math.max(0, Math.ceil((end - Date.now()) / 1000))
      setSeconds(s)
      if (!s) { clearInterval(id); onCancel(true) }
    }, 250)
    return () => clearInterval(id)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [left])
  return (
    <div className="welcome" role="alertdialog" aria-modal="true" aria-label={t('Prueba en marcha', 'Trial running')}>
      <div className="welcome-card">
        <h2>{t('¿Se ve todo bien?', 'Does everything look fine?')}</h2>
        <div className="count-big">{seconds}</div>
        <p>{t('Si ves rayas, parpadeos o colores raros, pulsa «Deshacer». Si no respondes, se deshace solo.', 'If you see lines, flicker or odd colours, press "Undo". If you do not answer, it undoes itself.')}</p>
        <label className="opt spread"><span>{t('Aplicar siempre al encender el PC', 'Apply every time the PC starts')}</span><Switch label={t('Aplicar siempre al encender el PC', 'Apply every time the PC starts')} checked={start} onChange={setStart} /></label>
        <div className="row" style={{ justifyContent: 'center' }}>
          <button className="btn big" disabled={!!busy} onClick={() => onCancel(false)}><Icon name="undo" />{t('Deshacer', 'Undo')}</button>
          <button className="btn go big" disabled={!!busy} onClick={() => onKeep(start)}>{busy === 'keep' ? <Spinner /> : <Icon name="check" />}{t('Se ve bien, dejarlo', 'Looks fine, keep it')}</button>
        </div>
      </div>
    </div>
  )
}

function Tuning({ status, reload }) {
  const t = useT()
  const toast = useToast()
  const [busy, run] = useAction()
  const card = status.nvidia
  const now = { core: card.core?.now ?? 0, vram: card.vram?.now ?? 0, power: card.power?.now ?? 100 }
  const [v, setV] = useState(now)
  const [trial, setTrial] = useState(status.trial?.left ?? 0)
  const limit = (range, n) => (range ? Math.min(range.max, Math.max(range.min, n)) : n)
  const changed = v.core !== now.core || v.vram !== now.vram || v.power !== now.power
  const none = !card.core && !card.vram && !card.power

  const attempt = () => run('try', async () => {
    const r = await call('gpu_try', v)
    if (r === false) return
    setTrial(r.seconds)
  })
  const keep = (start) => run('keep', async () => {
    try { await call('gpu_keep', { start }); toast(t('Guardado.', 'Saved.'), 'ok') } finally { setTrial(0); await reload() }
  })
  const cancel = async (over) => {
    if (!over) await call('gpu_cancel').catch(() => undefined)
    setTrial(0)
    toast(t('La gráfica vuelve a como estaba.', 'The card is back to how it was.'), 'info')
    await reload()
  }
  const factory = () => run('factory', async () => {
    await call('gpu_factory')
    toast(t('Gráfica en valores de fábrica.', 'Card back at factory values.'), 'ok')
    await reload()
  })

  if (none) return <div className="notice">{t('El driver de esta gráfica no deja cambiar su velocidad ni su consumo. Es normal en muchos portátiles.', 'This card\'s driver does not allow changing its speed or power. That is normal on many laptops.')}</div>
  return (
    <>
      <div className="grid three">
        {status.presets.map((p) => {
          const [es, en, des, den] = PRESETS[p.id]
          const values = { core: limit(card.core, p.core), vram: limit(card.vram, p.vram), power: limit(card.power, p.power) }
          return (
            <button key={p.id} className="card tool" aria-pressed={v.core === values.core && v.vram === values.vram && v.power === values.power} onClick={() => setV(values)}>
              <strong>{t(es, en)}</strong><span>{t(des, den)}</span>
              <span className="mono">{p.core || p.vram ? `${signed(values.core)} / ${signed(values.vram)} MHz` : `${values.power} %`}</span>
            </button>
          )
        })}
      </div>
      <div className="card">
        {card.core && <Slide label={t('Velocidad del núcleo', 'Core speed')} shown={`${signed(v.core)} MHz`} min={card.core.min} max={card.core.max} step={5} value={v.core} onChange={(core) => setV({ ...v, core })} hint={t('Lo que más FPS da. Sube de poco en poco: también sube el calor.', 'Gives the most FPS. Go up little by little: heat goes up too.')} />}
        {card.vram && <Slide label={t('Velocidad de la memoria', 'Memory speed')} shown={`${signed(v.vram)} MHz`} min={card.vram.min} max={card.vram.max} step={25} value={v.vram} onChange={(vram) => setV({ ...v, vram })} hint={t('Ayuda sobre todo en resoluciones altas y gráficas con memoria lenta.', 'Helps mostly at high resolutions and on cards with slow memory.')} />}
        {card.power && <Slide label={t('Límite de energía', 'Power limit')} shown={`${v.power} %`} min={card.power.min} max={card.power.max} step={1} value={v.power} onChange={(power) => setV({ ...v, power })} hint={t('Cuánta luz puede gastar, dentro de lo que permite el fabricante. Menos es más fresca y silenciosa.', 'How much power it may use, within what the maker allows. Less is cooler and quieter.')} />}
        <div className="act">
          <span className="muted small grow">{t('Si algo se cuelga, al reiniciar el PC vuelve sola a los valores de fábrica.', 'If anything hangs, restarting the PC brings the factory values back.')}</span>
          <button className="btn" disabled={!!busy || (!status.saved && !now.core && !now.vram && now.power === 100)} onClick={factory}>{busy === 'factory' ? <Spinner /> : <Icon name="undo" />}{t('Valores de fábrica', 'Factory values')}</button>
          <button className="btn go" disabled={!!busy || !changed} onClick={attempt}>{busy === 'try' ? <Spinner /> : <Icon name="play" />}{t('Probar 20 segundos', 'Try for 20 seconds')}</button>
        </div>
      </div>
      {trial > 0 && <Trial left={trial} busy={busy} onKeep={keep} onCancel={cancel} />}
    </>
  )
}

const AMD = [
  ['Abre AMD Software (clic derecho en el escritorio) y entra en Rendimiento > Ajuste.', 'Open AMD Software (right-click the desktop) and go to Performance > Tuning.'],
  ['En «Control de ajuste automático» elige «Overclock de GPU» para más FPS o «Undervolt de GPU» para menos calor. La propia AMD busca el valor seguro.', 'Under "Automatic tuning" pick "Overclock GPU" for more FPS or "Undervolt GPU" for less heat. AMD itself finds the safe value.'],
  ['En Juegos > Gráficos, activa Radeon Anti-Lag. HYPR-RX enciende también el escalado (más FPS, algo menos de nitidez).', 'In Gaming > Graphics, turn on Radeon Anti-Lag. HYPR-RX also turns on upscaling (more FPS, slightly less sharp).']
]
const INTEL = [
  ['Abre Intel Graphics Software (o Arc Control) desde el menú Inicio.', 'Open Intel Graphics Software (or Arc Control) from the Start menu.'],
  ['En las Arc, el apartado Rendimiento permite subir el límite de energía. En las integradas no hay ajuste de velocidad.', 'On Arc cards, the Performance section can raise the power limit. Integrated ones have no speed setting.'],
  ['Con gráfica integrada, lo que más sube los FPS es tener dos módulos de RAM a su velocidad: míralo en la pestaña BIOS.', 'With integrated graphics, two RAM sticks at full speed raise FPS the most: check the BIOS tab.']
]

export default function Gpu() {
  const t = useT()
  const { data, error, reload } = useCommand('gpu_status')
  const nvidia = !!data?.nvidia
  // Temperature and speed move all the time; reading them is cheap on NVIDIA.
  useEffect(() => {
    if (!nvidia) return undefined
    const id = setInterval(() => { if (document.visibilityState === 'visible') reload() }, 3000)
    return () => clearInterval(id)
  }, [nvidia, reload])

  const n = data?.nvidia
  const names = data?.cards ?? []
  const tips = names.some((c) => /amd|radeon/i.test(c)) ? AMD : names.some((c) => /intel/i.test(c)) ? INTEL : null
  return (
    <div className="page">
      <PageHead />
      {error && <div className="notice warn">{errorText(error, t)}</div>}
      {!data && !error && <div className="card"><div className="skeleton" style={{ height: 180 }} /></div>}
      {data?.unstable && <div className="notice warn">{t('Tu ajuste guardado se quitó: Windows o el driver fallaron después de ponerlo. Prueba valores más bajos.', 'Your saved setting was removed: Windows or the driver failed after it was set. Try lower values.')}</div>}
      {n && (
        <>
          <div className="card stats">
            <h3>{n.name}</h3>
            <dl>
              {[[t('Temperatura', 'Temperature'), n.temp, ' °C'], [t('Uso', 'Usage'), n.usage, ' %'], [t('Núcleo', 'Core'), n.core_mhz, ' MHz'], [t('Memoria', 'Memory'), n.vram_mhz, ' MHz'], [t('Consumo', 'Power'), n.watts && Math.round(n.watts), ' W'], [t('Ventilador', 'Fan'), n.fan, ' %']].filter((x) => x[1] != null).map(([k, v, u]) => <div key={k}><dt>{k}</dt><dd>{v}{u}</dd></div>)}
              {n.vram_total && <div><dt>{t('Memoria usada', 'Memory used')}</dt><dd>{bytes(n.vram_used)} / {bytes(n.vram_total, 0)}</dd></div>}
            </dl>
          </div>
          <Tuning status={data} reload={reload} />
        </>
      )}
      {data && !n && (
        <div className="card">
          <h3>{names.join(' · ') || t('No reconocí tu gráfica', 'I did not recognise your card')}</h3>
          <p className="sub">{t('Bear Performance solo puede cambiar la velocidad de las gráficas NVIDIA. En la tuya se hace desde el programa de su fabricante, y es igual de fácil:', 'Bear Performance can only change the speed of NVIDIA cards. On yours it is done from its maker\'s own program, and it is just as easy:')}</p>
          {tips && <ol className="st">{tips.map(([es, en]) => <li key={en}><span>{t(es, en)}</span></li>)}</ol>}
        </div>
      )}
      <Related title={t('Ajustes de Windows para la gráfica', 'Windows settings for the graphics card')} filter={(x) => x.group === 'gpu'} />
    </div>
  )
}

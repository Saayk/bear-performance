// Bear Performance — by Bear Client · developed by Saayk · MIT License
// What the motherboard has turned off, with the steps for its brand, and the way into the BIOS.
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, errorText, pick, useAction, useApp, useCommand, useT } from '../ui.jsx'

/** The keys to press, drawn as keys. */
const keys = (text) => text.split(/(\bF\d+\b)/).map((s, i) => (i % 2 ? <kbd key={i}>{s}</kbd> : s))

export default function Bios() {
  const t = useT()
  const { prefs } = useApp()
  const say = (pair) => pick(prefs.language, pair)
  const { data, error, loading, reload } = useCommand('bios_status')
  const [chosen, setChosen] = useState('')
  const [busy, run] = useAction()
  const items = data?.items ?? []
  const item = items.find((i) => i.id === chosen) ?? items.find((i) => i.state === 'improve') ?? items.find((i) => i.steps.length) ?? items[0]
  const label = { ok: ['ok', t('Bien', 'Good')], improve: ['bad', t('Se puede mejorar', 'Can be better')], info: ['info', t('Opcional', 'Optional')], unknown: ['', t('No lo sé leer', 'Cannot tell')] }
  const pending = items.filter((i) => i.state === 'improve').length

  return (
    <div className="page">
      <PageHead><button className="btn ghost" disabled={loading} onClick={reload}><Icon name="refresh" />{t('Revisar otra vez', 'Check again')}</button></PageHead>
      {error && <div className="notice warn">{errorText(error, t)}</div>}
      {!data && !error && <div className="card"><div className="skeleton" style={{ height: 300 }} /></div>}
      {data?.improved?.length > 0 && <div className="notice ok">{t('Tu visita a la BIOS funcionó. Ahora está activo: ', 'Your visit to the BIOS worked. Now on: ')}{data.improved.map((id) => say(items.find((i) => i.id === id)?.title)).join(', ')}.</div>}
      {data && (
        <div className="bios">
          <div className="card">
            <h3>{pending ? (pending === 1 ? t('Tu BIOS tiene 1 mejora pendiente', 'Your BIOS has 1 improvement waiting') : t(`Tu BIOS tiene ${pending} mejoras pendientes`, `Your BIOS has ${pending} improvements waiting`)) : t('No veo nada que mejorar', 'I see nothing to improve')}</h3>
            <p className="sub">{[data.board?.Manufacturer, data.board?.Product].filter(Boolean).join(' ')} · BIOS {data.bios?.version ?? '—'}{data.bios?.date ? ` (${String(data.bios.date).slice(0, 10)})` : ''}</p>
            {items.map((i) => (
              <button key={i.id} className="bi" aria-pressed={item?.id === i.id} onClick={() => setChosen(i.id)}>
                <div><strong>{say(i.title)}</strong><p>{say(i.now)}</p></div>
                <span className={'pill ' + label[i.state][0]}>{label[i.state][1]}</span>
              </button>
            ))}
          </div>
          {item && (
            <div className="card steps">
              <h3>{say(item.title)}</h3>
              <p className="sub">{say(item.what)}</p>
              <dl className="facts-2">
                <dt>{t('Qué ganas', 'What you gain')}</dt><dd>{say(item.gain)}</dd>
                <dt>{t('Riesgo', 'Risk')}</dt><dd>{say(item.risk)}</dd>
              </dl>
              {item.steps.length > 0 && item.state !== 'ok' && (
                <>
                  <ol className="st">{item.steps.map((s) => <li key={s[1]}><span>{keys(say(s))}</span></li>)}</ol>
                  <button className="btn go big" disabled={!!busy || !data.uefi} onClick={() => run('bios', () => call('bios_restart'))}>{busy ? <Spinner /> : <Icon name="refresh" />}{t('Reiniciar y entrar en la BIOS', 'Restart and enter the BIOS')}</button>
                  <p className="muted small">{data.uefi ? t('Hazle una foto a los pasos con el móvil antes de reiniciar. Los nombres pueden variar un poco según el modelo.', 'Take a photo of the steps with your phone before restarting. Names can vary a little by model.')
                    : t('Este PC es antiguo y Windows no puede entrar solo: reinicia y pulsa Supr o F2 varias veces.', 'This PC is old and Windows cannot enter by itself: restart and press Del or F2 repeatedly.')}</p>
                </>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  )
}

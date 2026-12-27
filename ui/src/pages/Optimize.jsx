// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useMemo, useState } from 'react'
import { call } from '../api.js'
import { Effects, Icon, PageHead, Spinner, Switch, applyReport, errorText, pick, useApp, useCommand, useT, useToast } from '../ui.jsx'

const REBOOT = { none: null, relogin: ['Al cerrar sesión', 'After sign-out'], restart: ['Tras reiniciar', 'After restart'] }

export default function Optimize() {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const { data, loading, reload } = useCommand('tweaks')
  const [details, setDetails] = useState(() => new Set())
  const flip = (id) => setDetails((s) => { const n = new Set(s); n.has(id) ? n.delete(id) : n.add(id); return n })
  const [selected, setSelected] = useState(() => new Set())
  const [busy, setBusy] = useState(false)
  const [advanced, setAdvanced] = useState(false)

  const tweaks = data?.tweaks ?? []
  const open = (x) => x.state === 'off'
  const recommended = useMemo(() => tweaks.filter((x) => open(x) && x.recommended).map((x) => x.id), [tweaks])
  // Off by default: what is not recommended here. Anything already applied always shows, so it can be found.
  const shown = tweaks.filter((x) => (advanced ? true : x.state !== 'unsupported' && (x.recommended || x.state === 'applied')))

  const toggle = (id) => setSelected((s) => {
    const next = new Set(s)
    next.has(id) ? next.delete(id) : next.add(id)
    return next
  })

  async function apply(ids) {
    if (!ids.length) return
    setBusy(true)
    try {
      const report = await call('apply_tweaks', { ids })
      if (!applyReport(report, data?.tweaks, prefs.language, t, toast)) return
      setSelected(new Set())
      await reload()
    } catch (e) {
      toast(errorText(e, t), 'bad')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="page">
      <PageHead title={t('Ajustes uno a uno', 'Settings one by one')} text={t('Marca los que quieras. Cada uno guarda el valor anterior y se puede deshacer.', 'Tick the ones you want. Each keeps its previous value and can be undone.')}>
        <button className="btn ghost" onClick={reload} disabled={loading}><Icon name="refresh" />{t('Comprobar', 'Check')}</button>
        <button className="btn primary" disabled={busy || loading || !recommended.length} onClick={() => apply(recommended)}>
          {busy ? <Spinner /> : <Icon name={recommended.length ? 'bolt' : 'check'} />}{recommended.length ? t(`Aplicar recomendados (${recommended.length})`, `Apply recommended (${recommended.length})`) : t('Recomendados aplicados', 'Recommended applied')}
        </button>
      </PageHead>

      {data?.laptop && <div className="notice">{t('Es un portátil: juega con el cargador puesto. Los ajustes de energía no afectan a la batería.', 'This is a laptop: play plugged in. Power settings do not affect the battery.')}</div>}
      <label className="spread more-switch">
        <span>{t('Mostrar también los avanzados: ayudan en unos PC y empeoran otros', 'Show the advanced ones too: they help some PCs and make others worse')}</span>
        <Switch label={t('Mostrar avanzados', 'Show advanced')} checked={advanced} onChange={(v) => { setAdvanced(v); if (!v) setSelected(new Set()) }} />
      </label>

      {loading && !data && <div className="card"><div className="skeleton" style={{ height: 220 }} /></div>}

      {(data?.groups ?? []).map((g) => {
        const items = shown.filter((x) => x.group === g.id)
        if (!items.length) return null
        return (
          <section key={g.id} className="grid" style={{ gap: 10 }}>
            <div className="group-title"><h4>{pick(prefs.language, [g.es, g.en])}</h4><span className="line" /></div>
            {items.map((x) => {
              const selectable = x.state === 'off'
              const isOn = selected.has(x.id)
              return (
                <div key={x.id} className={'tweak' + (selectable ? ' selectable' : ' done') + (isOn ? ' selected' : '')} onClick={selectable ? () => toggle(x.id) : undefined}>
                  <div className="lead">
                    {selectable ? <input type="checkbox" className="check" checked={isOn} onChange={() => toggle(x.id)} onClick={(e) => e.stopPropagation()} aria-label={pick(prefs.language, [x.es[0], x.en[0]])} />
                      : x.state === 'unsupported' ? null : <Icon name="check" />}
                  </div>
                  <div>
                    <strong>{pick(prefs.language, [x.es[0], x.en[0]])}</strong>
                    <p>{pick(prefs.language, [x.es[1], x.en[1]])}</p>
                    {x.detail && (
                      <>
                        <button className="more" aria-expanded={details.has(x.id)} onClick={(e) => { e.stopPropagation(); flip(x.id) }}>
                          <Icon name="chevron" style={{ transform: details.has(x.id) ? 'rotate(180deg)' : 'none' }} />{t('¿Qué hace exactamente?', 'What exactly does it do?')}
                        </button>
                        {details.has(x.id) && <div className="detail" onClick={(e) => e.stopPropagation()}><p>{pick(prefs.language, x.detail)}</p><div className="meta"><Effects list={x.effects} /></div></div>}
                      </>
                    )}
                  </div>
                  <div className="meta">
                    {x.state === 'applied' && <span className="pill ok">{t('Aplicado', 'Applied')}</span>}
                    {x.state === 'native' && <span className="pill info">{t('Ya activo en Windows', 'Already on in Windows')}</span>}
                    {x.state === 'unsupported' && <span className="pill">{t('No aplica a este PC', 'Not for this PC')}</span>}
                    {x.risk === 'advanced' && <span className="pill warn">{t('Avanzado', 'Advanced')}</span>}
                    {x.recommended && x.state === 'off' && <span className="pill grad">{t('Recomendado', 'Recommended')}</span>}
                    {REBOOT[x.reboot] && x.state === 'off' && <span className="pill">{t(...REBOOT[x.reboot])}</span>}
                  </div>
                </div>
              )
            })}
          </section>
        )
      })}

      {selected.size > 0 && (
        <div className="actionbar">
          <span className="count">{t(`${selected.size} seleccionadas`, `${selected.size} selected`)}</span>
          <button className="btn ghost" onClick={() => setSelected(new Set())}>{t('Quitar selección', 'Clear')}</button>
          <button className="btn primary" disabled={busy} onClick={() => apply([...selected])}>{busy ? <Spinner /> : <Icon name="bolt" />}{t('Aplicar selección', 'Apply selection')}</button>
        </div>
      )}
    </div>
  )
}

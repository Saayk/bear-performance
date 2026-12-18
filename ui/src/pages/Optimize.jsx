// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useMemo, useState } from 'react'
import { call } from '../api.js'
import { Effects, Icon, PageHead, Spinner, errorText, failureText, pick, useApp, useCommand, useT, useToast } from '../ui.jsx'

const REBOOT = { none: null, relogin: ['Al cerrar sesión', 'After sign-out'], restart: ['Tras reiniciar', 'After restart'] }

export default function Optimize() {
  const t = useT()
  const toast = useToast()
  const { prefs, navigate } = useApp()
  const { data, loading, reload } = useCommand('tweaks')
  const [details, setDetails] = useState(() => new Set())
  const flip = (id) => setDetails((s) => { const n = new Set(s); n.has(id) ? n.delete(id) : n.add(id); return n })
  const [selected, setSelected] = useState(() => new Set())
  const [busy, setBusy] = useState(false)

  const tweaks = data?.tweaks ?? []
  const open = (x) => x.state === 'off'
  const recommended = useMemo(() => tweaks.filter((x) => open(x) && x.recommended).map((x) => x.id), [tweaks])
  const extreme = useMemo(() => tweaks.filter(open).map((x) => x.id), [tweaks])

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
      if (report === false) return
      const ok = report.applied.length
      const failed = report.failed.length
      const reboot = report.reboot === 'restart' ? t(' Reinicia el PC para que todo tenga efecto.', ' Restart the PC for everything to take effect.') : report.reboot === 'relogin' ? t(' Cierra sesión y vuelve a entrar para terminar.', ' Sign out and back in to finish.') : ''
      toast(t(`${ok} optimizaciones aplicadas.`, `${ok} optimizations applied.`) + (failed ? t(` ${failed} no se pudieron aplicar.`, ` ${failed} could not be applied.`) : '') + reboot, failed ? 'bad' : 'ok')
      report.failed.forEach((f) => toast(failureText(f, data?.tweaks, prefs.language, t), 'bad'))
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
      <PageHead title={t('Optimizar', 'Optimize')} text={t('Cada cambio guarda el valor anterior y se comprueba después de aplicarlo. Todo se puede deshacer desde Restauración.', 'Every change saves the previous value and is checked after it is applied. Everything can be undone from Restore.')}>
        <button className="btn ghost" onClick={reload} disabled={loading}><Icon name="refresh" />{t('Volver a comprobar', 'Check again')}</button>
      </PageHead>

      {data?.laptop && <div className="notice">{t('Detectamos un portátil: usamos el plan «Alto rendimiento», los ajustes de núcleos, USB y PCIe solo con el cargador puesto, y no recomendamos el estrangulamiento de energía. Para jugar, enchúfalo.', 'We detected a laptop: we use the "High performance" plan, core, USB and PCIe settings only when plugged in, and we do not recommend the power throttling tweak. To play, plug it in.')}</div>}
      <div className="notice info-line"><Icon name="profiles" />{t('¿Prefieres algo hecho a medida? Los perfiles agrupan optimizaciones para tu PC o para juegos como Fortnite, VALORANT o CS2.', 'Prefer something tailored? Profiles bundle optimizations for your PC or for games like Fortnite, VALORANT or CS2.')}<button className="link" onClick={() => navigate('profiles')}>{t('Ver perfiles', 'See profiles')}</button></div>

      <div className="presets">
        <div className="card preset">
          <span className="tag">{t('Recomendado', 'Recommended')}</span>
          <h3>{t('Optimización segura', 'Safe optimization')}</h3>
          <p className="sub">{t('Todo lo seguro y probado. Ideal para cualquier PC.', 'Everything safe and proven. Right for any PC.')}</p>
          <div><button className="btn primary" disabled={busy || loading || !recommended.length} onClick={() => apply(recommended)}>
            {busy ? <Spinner /> : <Icon name="bolt" />}{recommended.length ? t(`Aplicar ${recommended.length}`, `Apply ${recommended.length}`) : t('Ya está todo aplicado', 'Everything is applied')}
          </button></div>
        </div>
        <div className="card preset extreme">
          <span className="tag">{t('Avanzado', 'Advanced')}</span>
          <h3>{t('Perfil extremo', 'Extreme profile')}</h3>
          <p className="sub">{t('Lo recomendado más los ajustes avanzados: servicios en manual, efectos visuales fuera y todos los núcleos despiertos.', 'Recommended plus the advanced settings: services on demand, visual effects off and every core awake.')}</p>
          <div><button className="btn" disabled={busy || loading || !extreme.length} onClick={() => apply(extreme)}>{t(`Aplicar ${extreme.length}`, `Apply ${extreme.length}`)}</button></div>
        </div>
      </div>

      {loading && !data && <div className="card"><div className="skeleton" style={{ height: 220 }} /></div>}

      {(data?.groups ?? []).map((g) => {
        const items = tweaks.filter((x) => x.group === g.id)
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

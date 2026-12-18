// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Optimization profiles: general ones and one per game, each explaining everything it does.
import { useMemo, useState } from 'react'
import { call } from '../api.js'
import { Effects, Icon, PageHead, Spinner, errorText, failureText, pick, useApp, useCommand, useT, useToast } from '../ui.jsx'

export default function Profiles() {
  const t = useT()
  const toast = useToast()
  const { prefs, navigate } = useApp()
  const list = useCommand('profiles_list')
  const tweaks = useCommand('tweaks')
  const [open, setOpen] = useState('')
  const [extra, setExtra] = useState({})
  const [busy, setBusy] = useState('')

  const byId = useMemo(() => Object.fromEntries((tweaks.data?.tweaks ?? []).map((x) => [x.id, x])), [tweaks.data])
  const profiles = list.data ?? []
  const general = profiles.filter((p) => p.kind === 'general')
  const games = profiles.filter((p) => p.kind === 'game')

  async function apply(p) {
    setBusy(p.id)
    try {
      const report = await call('apply_profile', { id: p.id, extra: extra[p.id] ?? [] })
      if (report === false) return
      const note = report.reboot === 'restart' ? t(' Reinicia el PC para que todo tenga efecto.', ' Restart the PC for everything to take effect.') : report.reboot === 'relogin' ? t(' Cierra sesión y vuelve a entrar para terminar.', ' Sign out and back in to finish.') : ''
      toast(t(`Perfil «${p.name}» aplicado: ${report.applied.length} optimizaciones nuevas.`, `Profile "${p.name}" applied: ${report.applied.length} new optimizations.`) + (report.failed.length ? t(` ${report.failed.length} no se pudieron aplicar.`, ` ${report.failed.length} could not be applied.`) : '') + note, report.failed.length ? 'bad' : 'ok')
      report.failed.forEach((f) => toast(failureText(f, tweaks.data?.tweaks, prefs.language, t), 'bad'))
      await Promise.all([list.reload(), tweaks.reload()])
    } catch (e) {
      toast(errorText(e, t), 'bad')
    } finally {
      setBusy('')
    }
  }

  async function undo(p) {
    setBusy(p.id)
    try {
      const report = await call('restore_profile', { id: p.id })
      if (report === false) return
      toast(report.failed.length ? failureText(report.failed[0], tweaks.data?.tweaks, prefs.language, t) : t(`Perfil «${p.name}» deshecho.`, `Profile "${p.name}" undone.`), report.failed.length ? 'bad' : 'ok')
      await Promise.all([list.reload(), tweaks.reload()])
    } catch (e) {
      toast(errorText(e, t), 'bad')
    } finally {
      setBusy('')
    }
  }

  const tick = (p, id) => setExtra((s) => {
    const now = new Set(s[p.id] ?? [])
    now.has(id) ? now.delete(id) : now.add(id)
    return { ...s, [p.id]: [...now] }
  })

  const row = (id, p, optional) => {
    const x = byId[id]
    if (!x) return null
    const done = x.state === 'applied' || x.state === 'native'
    return (
      <div className="prof-tweak" key={id}>
        {optional ? <input type="checkbox" className="check" disabled={done || x.state === 'unsupported'} checked={done || (extra[p.id] ?? []).includes(id)} onChange={() => tick(p, id)} aria-label={pick(prefs.language, x.es)} />
          : <span className="dot">{done ? <Icon name="check" /> : null}</span>}
        <div>
          <strong>{pick(prefs.language, [x.es[0], x.en[0]])}</strong>
          <p>{pick(prefs.language, x.detail ?? [x.es[1], x.en[1]])}</p>
          <div className="meta"><Effects list={x.effects} />{x.state === 'unsupported' && <span className="pill">{t('No aplica a este PC', 'Not for this PC')}</span>}{x.risk === 'advanced' && <span className="pill warn">{t('Avanzado', 'Advanced')}</span>}</div>
        </div>
      </div>
    )
  }

  const card = (p) => {
    const isOpen = open === p.id
    const pending = p.tweaks.filter((id) => byId[id]?.state === 'off').length
    return (
      <div key={p.id} className={'card profile' + (p.suggested ? ' suggested' : '') + (p.applied ? ' applied' : '')}>
        <div className="spread">
          <div className="grow">
            <div className="row" style={{ gap: 8, flexWrap: 'wrap' }}>
              <h3>{p.name}</h3>
              {p.suggested && <span className="pill grad">{t('Para tu PC', 'For your PC')}</span>}
              {p.applied && <span className="pill ok">{t('Aplicado', 'Applied')}</span>}
              {p.antiCheat && <span className="pill info" title={t('Sin cambios de registro sobre su ejecutable por el anti-cheat', 'No registry changes on its executable because of its anti-cheat')}>{t('Compatible con anti-cheat', 'Anti-cheat friendly')}</span>}
            </div>
            <p className="sub">{pick(prefs.language, [p.es, p.en])}</p>
            <div className="meta"><Effects list={p.effects} />{p.games.length > 0 && <span className="pill info"><Icon name="gaming" />{p.games.map((g) => g.name).join(', ')}</span>}</div>
          </div>
          <div className="row">
            <button className="btn ghost" onClick={() => setOpen(isOpen ? '' : p.id)}>{isOpen ? t('Ocultar', 'Hide') : t('Qué hace', 'What it does')}</button>
            {p.applied
              ? <button className="btn" disabled={!!busy} onClick={() => undo(p)}>{busy === p.id ? <Spinner /> : <Icon name="undo" />}{t('Deshacer', 'Undo')}</button>
              : <button className="btn primary" disabled={!!busy || list.loading} onClick={() => apply(p)}>{busy === p.id ? <Spinner /> : <Icon name="bolt" />}{pending ? t(`Aplicar (${pending})`, `Apply (${pending})`) : t('Aplicar', 'Apply')}</button>}
          </div>
        </div>
        {isOpen && (
          <div className="prof-body">
            <div className="notice">{t('Todo lo de abajo se guarda con el valor anterior y se deshace con «Deshacer» o desde Restauración. Nada baja el rendimiento: solo se quitan frenos.', 'Everything below is saved with its previous value and is undone with "Undo" or from Restore. Nothing lowers performance: only brakes are removed.')}</div>
            <h4>{t('Qué hará en tu PC', 'What it will do to your PC')}</h4>
            {p.tweaks.map((id) => row(id, p))}
            {p.optional.length > 0 && (<>
              <h4>{t('Opcional: lo eliges tú', 'Optional: your choice')}</h4>
              <p className="muted small">{t('Pueden ayudar o no según tu PC, o tienen un coste. No se aplican si no los marcas.', 'They may or may not help on your PC, or they have a cost. They are not applied unless you tick them.')}</p>
              {p.optional.map((id) => row(id, p, true))}
            </>)}
            {p.advice.length > 0 && (<>
              <h4>{t('Dentro del juego (lo ajustas tú)', 'Inside the game (you set these)')}</h4>
              <p className="muted small">{t('Bear Performance nunca edita los archivos de configuración de un juego. Estos consejos vienen de guías publicadas; abre la fuente si quieres verla.', 'Bear Performance never edits a game\'s own configuration files. These tips come from published guides; open the source to read it.')}</p>
              {p.advice.map((a) => (
                <div className="advice" key={a.source + a.en}>
                  <p>{pick(prefs.language, [a.es, a.en])}</p>
                  <button className="link" onClick={() => call('open_source', { url: a.source }).catch(() => window.open(a.source, '_blank'))}>{t('Fuente', 'Source')}: {new URL(a.source).hostname.replace('www.', '')}</button>
                </div>
              ))}
            </>)}
            {p.kind === 'game' && !p.games.length && <div className="notice">{t('Añade el juego en «Juegos» y este perfil también le fijará la gráfica de alto rendimiento y quitará las optimizaciones de pantalla completa.', 'Add the game under "Games" and this profile will also pin its high-performance GPU and remove fullscreen optimizations.')}<button className="link" onClick={() => navigate('gaming')}>{t('Ir a Juegos', 'Go to Games')}</button></div>}
          </div>
        )}
      </div>
    )
  }

  return (
    <div className="page">
      <PageHead title={t('Perfiles', 'Profiles')} text={t('Un perfil agrupa optimizaciones y te explica todo lo que hace. Elige uno general o uno para tu juego. Todo se puede deshacer.', 'A profile bundles optimizations and explains everything it does. Pick a general one or one for your game. Everything can be undone.')}>
        <button className="btn ghost" onClick={() => { list.reload(); tweaks.reload() }} disabled={list.loading}><Icon name="refresh" />{t('Actualizar', 'Refresh')}</button>
      </PageHead>
      {(list.loading && !list.data) && <div className="card"><div className="skeleton" style={{ height: 180 }} /></div>}
      <div className="group-title"><h4>{t('Generales', 'General')}</h4><span className="line" /></div>
      {general.map(card)}
      <div className="group-title"><h4>{t('Por juego', 'By game')}</h4><span className="line" /></div>
      {games.map(card)}
    </div>
  )
}

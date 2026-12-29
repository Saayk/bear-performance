// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Configurations as codes: use one, share yours, and the ones people have published on GitHub.
import { useEffect, useMemo, useState } from 'react'
import { call } from '../api.js'
import { CPU_MODES, GAMES, Icon, LEVELS, PageHead, Seg, Spinner, applyReport, changeName, errorText, failureText, pick, useAction, useApp, useCommand, useT, useToast } from '../ui.jsx'

/** What a configuration holds, in words. */
function Contents({ config, tweaks }) {
  const t = useT()
  const { prefs } = useApp()
  const byId = useMemo(() => Object.fromEntries((tweaks ?? []).map((x) => [x.id, x])), [tweaks])
  const level = LEVELS[config.level]
  const mode = CPU_MODES[config.cpu]
  return (
    <div className="contents">
      {config.game && <div className="change"><div><strong>{t('Gráficos de', 'Graphics of')} {GAMES[config.game] ?? config.game}</strong><p>{config.gameHere === false ? t('No encontré ese juego en tu PC: esta parte se salta.', 'I did not find that game on your PC: this part is skipped.') : level && t(level[2], level[3])}</p></div><span className="pill">{level && t(level[0], level[1])}</span></div>}
      {mode && <div className="change"><div><strong>{t('Procesador', 'Processor')}</strong><p>{t(mode[2], mode[3])}</p></div><span className="pill">{t(mode[0], mode[1])}</span></div>}
      {config.tweaks.map((id) => {
        const x = byId[id]
        return (
          <div className="change" key={id}>
            <div><strong>{x ? pick(prefs.language, [x.es[0], x.en[0]]) : id}</strong>{x && <p>{pick(prefs.language, [x.es[1], x.en[1]])}</p>}</div>
            {x && x.state !== 'off' && <span className={'pill' + (x.state === 'unsupported' ? '' : ' ok')}>{x.state === 'unsupported' ? t('No aplica a este PC', 'Not for this PC') : t('Ya activo', 'Already on')}</span>}
          </div>
        )
      })}
      {config.skipped?.length > 0 && <div className="notice">{t('Por seguridad no se aplicará: ', 'For safety this will not be applied: ')}{config.skipped.map((id) => changeName(id, tweaks, prefs.language, t) || id).join(', ')}.</div>}
      {config.newer && <div className="notice">{t('Este código viene de una versión más nueva: puede faltar algo. Actualiza Bear Performance.', 'This code comes from a newer version: something may be missing. Update Bear Performance.')}</div>}
    </div>
  )
}

function UseCode({ tweaks, onApplied }) {
  const t = useT()
  const [text, setText] = useState('')
  const [config, setConfig] = useState(null)
  const [busy, run] = useAction()
  const read = (code) => run('read', async () => { setConfig(null); setConfig(await call('code_read', { text: code })) })
  return (
    <div className="card">
      <h3>{t('Pega el código', 'Paste the code')}</h3>
      <p className="sub">{t('Primero verás todo lo que hace. No cambia nada hasta que pulses «Aplicar».', 'You first see everything it does. Nothing changes until you press "Apply".')}</p>
      <div className="row" style={{ marginTop: 12 }}>
        <input type="text" className="code grow" spellCheck="false" value={text} placeholder="BEAR2-…" aria-label={t('Código', 'Code')} onChange={(e) => { setText(e.target.value); setConfig(null) }} onKeyDown={(e) => { if (e.key === 'Enter' && text.trim()) read(text) }} />
        <button className="btn primary" disabled={!!busy || !text.trim()} onClick={() => read(text)}>{busy === 'read' ? <Spinner /> : <Icon name="search" />}{t('Ver qué hace', 'See what it does')}</button>
      </div>
      {config && <><Contents config={config} tweaks={tweaks} /><Apply code={config.code} tweaks={tweaks} onApplied={onApplied} /></>}
    </div>
  )
}

function Apply({ code, tweaks, onApplied }) {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const [busy, run] = useAction()
  const apply = () => run('apply', async () => {
    if (applyReport(await call('code_apply', { text: code }), tweaks, prefs.language, t, toast)) await onApplied()
  })
  return <div className="act"><span className="muted small grow">{t('Todo se puede deshacer.', 'All of it can be undone.')}</span><button className="btn go" disabled={!!busy} onClick={apply}>{busy ? <Spinner /> : <Icon name="bolt" />}{t('Aplicar en mi PC', 'Apply to my PC')}</button></div>
}

function Share({ tweaks }) {
  const t = useT()
  const toast = useToast()
  const games = useCommand('game_settings')
  const ready = (games.data ?? []).filter((g) => g.level)
  const [game, setGame] = useState()
  const first = games.error ? '' : games.data && (games.data.find((g) => g.level)?.id ?? '')
  useEffect(() => { if (first !== undefined) setGame((g) => g ?? first) }, [first])
  const mine = useCommand(game === undefined ? null : 'code_export', { game: game || null }, [game])
  const hardware = useCommand('hardware').data
  const [title, setTitle] = useState('')
  const [pc, setPc] = useState(null)
  const [busy, run] = useAction()
  const parts = hardware && [hardware.gpus?.[0]?.Name, hardware.cpuModel?.replace(/\s+\d+-Core Processor/i, ''), hardware.ramBytes && `${Math.round(hardware.ramBytes / 1024 ** 3)} GB RAM`].filter(Boolean).join(', ')
  const config = mine.data
  const empty = config && !config.game && !config.cpu && !config.tweaks.length

  const copy = async () => {
    try { await navigator.clipboard.writeText(config.code); toast(t('Código copiado.', 'Code copied.'), 'ok') } catch { toast(t('No pude copiarlo: selecciónalo y pulsa Ctrl+C.', 'Could not copy it: select it and press Ctrl+C.'), 'bad') }
  }
  const publish = () => run('publish', async () => {
    await call('community_publish', { title, pc: pc ?? parts ?? '', code: config.code })
    toast(t('Se abrió GitHub con todo escrito. Pulsa el botón verde de allí para publicarlo.', 'GitHub opened with everything written. Press the green button there to publish it.'), 'ok')
  })

  if (mine.error) return <div className="notice warn">{errorText(mine.error, t)}</div>
  if (!config) return <div className="card"><div className="skeleton" style={{ height: 160 }} /></div>
  if (empty) return <div className="card"><h3>{t('Todavía no tienes nada que compartir', 'You have nothing to share yet')}</h3><p className="sub">{t('Activa el Modo Galáctico, un perfil o algún ajuste, y aquí aparecerá tu código.', 'Turn on Galactic Mode, a profile or some setting, and your code shows up here.')}</p></div>
  return (
    <>
      <div className="card">
        <div className="card-head"><div><h3>{t('Tu código', 'Your code')}</h3><p className="sub">{t('Mándaselo a quien quieras. Solo guarda qué ajustes tienes activos: ningún dato tuyo.', 'Send it to anyone. It only holds which settings you have on: none of your data.')}</p></div>
          {ready.length > 0 && <select value={game ?? ''} onChange={(e) => setGame(e.target.value)} aria-label={t('Incluir un juego', 'Include a game')}>
            <option value="">{t('Sin gráficos de juego', 'Without game graphics')}</option>
            {ready.map((g) => <option key={g.id} value={g.id}>{t('Con los gráficos de', 'With the graphics of')} {g.name}</option>)}
          </select>}
        </div>
        <div className="row"><input readOnly className="code grow" value={config.code} aria-label={t('Tu código', 'Your code')} onFocus={(e) => e.target.select()} /><button className="btn primary" onClick={copy}><Icon name="copy" />{t('Copiar', 'Copy')}</button></div>
        <details><summary>{t(`Qué lleva (${config.tweaks.length} ajustes)`, `What it holds (${config.tweaks.length} settings)`)}</summary><Contents config={config} tweaks={tweaks} /></details>
      </div>
      <div className="card">
        <h3>{t('Publicarlo para todos', 'Publish it for everyone')}</h3>
        <p className="sub">{t('Se abre GitHub en tu navegador con el texto ya escrito y lo publicas con tu propia cuenta. Será público y lo verá cualquiera.', 'GitHub opens in your browser with the text already written and you publish it with your own account. It will be public and visible to anyone.')}</p>
        <div className="fields">
          <label>{t('Nombre', 'Name')}<input type="text" maxLength={80} value={title} placeholder={t('Fortnite a 144 FPS con una GTX 1650', 'Fortnite at 144 FPS with a GTX 1650')} onChange={(e) => setTitle(e.target.value)} /></label>
          <label>{t('Tu PC (puedes cambiarlo o borrarlo)', 'Your PC (you can change or delete it)')}<input type="text" maxLength={120} value={pc ?? parts ?? ''} onChange={(e) => setPc(e.target.value)} /></label>
        </div>
        <div className="act"><span className="grow" /><button className="btn go" disabled={!!busy || !title.trim()} onClick={publish}><Icon name="link" />{t('Abrir GitHub para publicarlo', 'Open GitHub to publish it')}</button></div>
      </div>
    </>
  )
}

function Card({ entry, tweaks, onApplied }) {
  const t = useT()
  const { prefs } = useApp()
  const [open, setOpen] = useState(false)
  const c = entry.preview
  const level = LEVELS[c.level]
  return (
    <div className={'card cfg' + (open ? ' open' : '')}>
      <div>
        <h3>{pick(prefs.language, entry.title)}</h3>
        <p className="sub">{t('por', 'by')} {entry.by}{entry.likes ? ` · ${entry.likes} ♥` : ''}{entry.pc ? ` · ${entry.pc}` : ''}</p>
      </div>
      <div className="row wrap">
        {c.game && <span className="pill info">{GAMES[c.game] ?? c.game}</span>}
        {level && <span className="pill">{t(level[0], level[1])}</span>}
        <span className="pill">{t(`${c.tweaks.length} ajustes`, `${c.tweaks.length} settings`)}</span>
      </div>
      {open && <><Contents config={c} tweaks={tweaks} /><Apply code={c.code} tweaks={tweaks} onApplied={onApplied} /></>}
      <div className="row">
        <button className="btn" aria-expanded={open} onClick={() => setOpen(!open)}>{open ? t('Cerrar', 'Close') : t('Ver qué hace', 'See what it does')}</button>
        {entry.number && <button className="btn ghost" onClick={() => call('community_open', { number: entry.number }).catch(() => undefined)}>{t('Ver en GitHub', 'See on GitHub')}</button>}
      </div>
    </div>
  )
}

export default function Community() {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const [tab, setTab] = useState('list')
  const list = useCommand('community', { again: false })
  const active = useCommand('code_active')
  const tweaks = useCommand('tweaks')
  const [busy, run] = useAction()
  const done = () => Promise.all([active.reload(), tweaks.reload()])
  const rows = tweaks.data?.tweaks

  const undo = () => run('undo', async () => {
    const r = await call('code_undo')
    if (r === false) return
    toast(r.failed.length ? r.failed.map((f) => failureText(f, rows, prefs.language, t)).join(' · ') : t('Lo que aplicó el código está deshecho.', 'What the code applied is undone.'), r.failed.length ? 'bad' : 'ok')
    await done()
  })
  const again = () => run('again', async () => list.setData(await call('community', { again: true })))

  const { starters = [], shared = [], error } = list.data ?? {}
  return (
    <div className="page">
      <PageHead />
      <div className="spread">
        <Seg value={tab} onChange={setTab} options={[['list', t('Configuraciones', 'Configurations')], ['use', t('Usar un código', 'Use a code')], ['share', t('Compartir la mía', 'Share mine')]]} />
        {active.data && <button className="btn" disabled={!!busy} onClick={undo}>{busy === 'undo' ? <Spinner /> : <Icon name="undo" />}{t('Deshacer el último código', 'Undo the last code')}</button>}
      </div>
      {tab === 'use' && <UseCode tweaks={rows} onApplied={done} />}
      {tab === 'share' && <Share tweaks={rows} />}
      {tab === 'list' && (
        <>
          <div className="group-title"><h4>{t('De la gente', 'From people')}</h4><span className="line" /><button className="link" disabled={!!busy} onClick={again}>{t('Actualizar', 'Refresh')}</button></div>
          {!list.data && !list.error ? <div className="card"><div className="skeleton" style={{ height: 120 }} /></div>
            : error || list.error ? <div className="notice">{errorText(error ?? list.error, t)}</div>
              : shared.length ? <div className="gridc">{shared.map((e) => <Card key={e.number} entry={e} tweaks={rows} onApplied={done} />)}</div>
                : <div className="card spread"><div><h3>{t('Aún no hay ninguna publicada', 'None published yet')}</h3><p className="sub">{t('Sé la primera persona en compartir la suya.', 'Be the first to share yours.')}</p></div><button className="btn" onClick={() => setTab('share')}>{t('Compartir la mía', 'Share mine')}</button></div>}
          <div className="group-title"><h4>{t('Hechas por Bear Performance', 'Made by Bear Performance')}</h4><span className="line" /></div>
          <p className="muted small" style={{ margin: 0 }}>{t('Son puntos de partida, no récords: mide tus FPS antes y después.', 'These are starting points, not records: measure your FPS before and after.')}</p>
          <div className="gridc">{starters.map((e) => <Card key={e.preview.code} entry={e} tweaks={rows} onApplied={done} />)}</div>
        </>
      )}
    </div>
  )
}

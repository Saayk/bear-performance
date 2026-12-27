// Bear Performance — by Bear Client · developed by Saayk · MIT License
// github.com/Saayk/bear-performance · discord.gg/bearclient
import { Component, StrictMode, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import './styles.css'
import { call, windowAction } from './api.js'
import { AppContext, Icon, Spinner, ToastHost, errorText, useToast } from './ui.jsx'
import Overview from './pages/Overview.jsx'
import Optimize from './pages/Optimize.jsx'
import Gaming from './pages/Gaming.jsx'
import Profiles from './pages/Profiles.jsx'
import Fps from './pages/Fps.jsx'
import Crosshair from './pages/Crosshair.jsx'
import Network from './pages/Network.jsx'
import Cleaner from './pages/Cleaner.jsx'
import Memory from './pages/Memory.jsx'
import Startup from './pages/Startup.jsx'
import Processes from './pages/Processes.jsx'
import System from './pages/System.jsx'
import Tools from './pages/Tools.jsx'
import Restore from './pages/Restore.jsx'
import Settings from './pages/Settings.jsx'
import Welcome from './Welcome.jsx'

// What the sidebar shows; everything else opens from one of these (its parent) with a way back.
const SECTIONS = [
  ['overview', 'Inicio', 'Home', Overview],
  ['gaming', 'Juegos', 'Games', Gaming],
  ['network', 'Internet', 'Internet', Network],
  ['tools', 'Herramientas', 'Tools', Tools],
  ['restore', 'Restaurar', 'Restore', Restore]
]
const SETTINGS = ['settings', 'Ajustes', 'Settings', Settings]
const INNER = [
  ['optimize', 'overview', Optimize],
  ['profiles', 'overview', Profiles],
  ['fps', 'tools', Fps],
  ['crosshair', 'tools', Crosshair],
  ['cleaner', 'tools', Cleaner],
  ['startup', 'tools', Startup],
  ['processes', 'tools', Processes],
  ['memory', 'tools', Memory],
  ['system', 'tools', System]
]

const DEFAULTS = { language: 'es', interval: 1500, motion: true, tray: false, notifications: true, startup: false, boost: false, boostPriority: true, boostBackground: true, boostTimer: true, boostStandby: false, boostPlan: true, boostServices: true, boostTimerMs: 5000, boostFreeMb: 1024, autoClean: false, restorePoint: true, transparency: true, autoUpdate: true, onboarded: true, autoDetect: true, gameDscp: false, crosshair: false, crosshairStyle: 'cross-gap', crosshairColor: '#00ff66', crosshairSize: 28, crosshairThickness: 2, crosshairGap: 4, crosshairOpacity: 100, crosshairOutline: true, crosshairFullscreenOnly: false, crosshairX: 0, crosshairY: 0, version: '', admin: null, effects: false }

/** Sections down the left side with a silver pill that slides to the active one; Settings sits at the bottom. */
function Tabs({ page, setPage, t, openLink }) {
  const bar = useRef(null)
  const [pill, setPill] = useState(null)
  const place = useCallback(() => {
    const el = bar.current?.querySelector('[aria-current="page"]')
    if (el) setPill({ y: el.offsetTop, h: el.offsetHeight })
  }, [])
  useLayoutEffect(place, [page, t, place])
  useEffect(() => {
    window.addEventListener('resize', place)
    return () => window.removeEventListener('resize', place)
  }, [place])
  const tab = ([id, es, en]) => (
    <button key={id} data-tab={id} className="tab" title={t(es, en)} aria-current={page === id ? 'page' : undefined} onClick={() => setPage(id)}>
      <Icon name={id} /><span>{t(es, en)}</span>
    </button>
  )
  return (
    <nav className="tabs" ref={bar} aria-label={t('Secciones', 'Sections')}>
      {pill && <span className="tab-indicator" style={{ height: pill.h, transform: `translateY(${pill.y}px)` }} />}
      {SECTIONS.map(tab)}
      <span className="tab-spacer" />
      <button className="side-promo" onClick={() => openLink('bearclient')} title="Bear Client">
        <img src="/bearclient.png" alt="" />
        <span><b>Bear Client</b>{t('Pruébalo en Minecraft', 'Try it in Minecraft')}</span>
      </button>
      {tab(SETTINGS)}
    </nav>
  )
}

/** Power menu in the title bar: close completely, or turn everything off (optionally undoing all changes) and exit. */
function PowerMenu({ t }) {
  const toast = useToast()
  const [open, setOpen] = useState(false)
  const box = useRef(null)
  useEffect(() => {
    if (!open) return undefined
    const away = (e) => { if (!box.current?.contains(e.target)) setOpen(false) }
    window.addEventListener('mousedown', away)
    return () => window.removeEventListener('mousedown', away)
  }, [open])
  const run = async (command, args) => {
    setOpen(false)
    try {
      const r = await call(command, args)
      if (r?.failed) toast(t(`${r.failed} cambios no se pudieron deshacer, así que Bear Performance sigue abierto. Míralos en Restaurar.`, `${r.failed} changes could not be undone, so Bear Performance stays open. See them in Restore.`), 'bad')
    } catch (e) { toast(errorText(e, t), 'bad') }
  }
  const items = [
    [t('Salir por completo', 'Exit completely'), t('Cierra Bear Performance y todo lo que hace en segundo plano.', 'Closes Bear Performance and everything it does in the background.'), () => run('quit_app')],
    [t('Apagar y salir', 'Turn off and exit'), t('Apaga Game Boost, la mira y el inicio con Windows. Tus optimizaciones se quedan.', 'Turns off Game Boost, the crosshair and start with Windows. Your optimizations stay.'), () => run('shutdown_app', { restore: false })],
    [t('Apagar, deshacer todo y salir', 'Turn off, undo everything and exit'), t('Además devuelve Windows a como estaba antes de Bear Performance.', 'Also puts Windows back as it was before Bear Performance.'), () => run('shutdown_app', { restore: true })]
  ]
  return (
    <div className="power" ref={box}>
      <button aria-label={t('Apagar o salir', 'Turn off or exit')} aria-expanded={open} title={t('Apagar o salir', 'Turn off or exit')} onClick={() => setOpen((v) => !v)}><Icon name="power" /></button>
      {open && (
        <div className="power-menu" role="menu">
          {items.map(([title, text, onClick]) => (
            <button key={title} role="menuitem" onClick={onClick}><strong>{title}</strong><span>{text}</span></button>
          ))}
        </div>
      )}
    </div>
  )
}

function UpdateBanner({ t }) {
  const toast = useToast()
  const [ready, setReady] = useState(null)
  const [busy, setBusy] = useState(false)
  useEffect(() => {
    const look = () => call('update_status').then((s) => setReady(s.ready)).catch(() => undefined)
    look()
    const id = setInterval(look, 5 * 60 * 1000)
    return () => clearInterval(id)
  }, [])
  if (!ready) return null
  return (
    <div className="banner">
      <Icon name="sparkle" width={16} height={16} />
      <span className="grow">{t(`Bear Performance ${ready} está listo. Se instalará al salir, o ahora mismo:`, `Bear Performance ${ready} is ready. It installs when you exit, or right now:`)}</span>
      <button className="btn primary" disabled={busy} onClick={async () => {
        setBusy(true)
        try { await call('install_update') } catch (e) { toast(errorText(e, t), 'bad'); setBusy(false) }
      }}>{busy && <Spinner />}{t('Reiniciar y actualizar', 'Restart and update')}</button>
    </div>
  )
}

function App() {
  const [page, setPage] = useState('overview')
  const [prefs, setPrefs] = useState(DEFAULTS)
  const [samples, setSamples] = useState([])
  const t = useCallback((es, en) => (prefs.language === 'en' ? en : es), [prefs.language])
  const toast = useToast()

  const [welcome, setWelcome] = useState(false)
  useEffect(() => { call('preferences').then((p) => { setPrefs(p); if (!p.onboarded) setWelcome(true) }).catch(() => undefined) }, [])
  useEffect(() => {
    const root = document.documentElement
    root.lang = prefs.language
    root.classList.toggle('no-motion', !prefs.motion)
    root.classList.toggle('glass', !!(prefs.effects && prefs.transparency))
  }, [prefs.language, prefs.motion, prefs.effects, prefs.transparency])
  // errorText() reads this: it only tells people to "run as administrator" when they are not.
  useEffect(() => { globalThis.__bearAdmin = prefs.admin }, [prefs.admin])

  // Live counters, only while the home page is on screen (slower when another window has the focus).
  useEffect(() => {
    if (page !== 'overview') return undefined
    let alive = true
    let timer
    const tick = async () => {
      if (document.visibilityState === 'visible') {
        try {
          const s = await call('snapshot')
          if (alive) setSamples((list) => [...list.slice(-59), s])
        } catch { /* keep the last values */ }
      }
      if (alive) timer = setTimeout(tick, document.hasFocus() ? prefs.interval : prefs.interval * 4)
    }
    tick()
    return () => { alive = false; clearTimeout(timer) }
  }, [prefs.interval, page])

  const savePrefs = useCallback(async (next) => {
    setPrefs(next)
    try { setPrefs(await call('save_preferences', { settings: next })) } catch { call('preferences').then(setPrefs).catch(() => undefined) }
  }, [])

  const openLink = useCallback((id) => call('open_link', { id }).catch(() => undefined), [])
  const inner = INNER.find((p) => p[0] === page)
  const section = [...SECTIONS, SETTINGS].find((p) => p[0] === (inner ? inner[1] : page)) ?? SECTIONS[0]
  const Page = inner ? inner[2] : section[3]
  const live = samples.at(-1)

  return (
    <AppContext.Provider value={{ prefs, savePrefs, samples, live, navigate: setPage, openLink, showWelcome: () => setWelcome(true) }}>
      <div className="shell">
        <header className="titlebar" data-tauri-drag-region>
          <div className="brand">
            <img src="/logo.svg" alt="" />
            <strong>Bear Performance</strong>
            <span>by Bear Client</span>
          </div>
          <div className="grow" data-tauri-drag-region />
          <div className="controls">
            <PowerMenu t={t} />
            <button aria-label={t('Minimizar', 'Minimize')} onClick={() => windowAction('minimize')}><Icon name="min" /></button>
            <button aria-label={t('Maximizar', 'Maximize')} onClick={() => windowAction('maximize')}><Icon name="max" /></button>
            <button className="close" aria-label={t('Cerrar', 'Close')} onClick={() => windowAction('close')}><Icon name="close" /></button>
          </div>
        </header>
        <Tabs page={section[0]} setPage={setPage} t={t} openLink={openLink} />
        <main className="content">
          {prefs.admin === false && (
            <div className="notice warn banner-admin">
              <span className="grow">{t('Sin permisos de administrador no se puede optimizar ni medir FPS.',
                'Without administrator rights it cannot optimize or measure FPS.')}</span>
              <button className="btn primary" onClick={() => call('relaunch_admin').catch((e) => toast(errorText(e, t), 'bad'))}>{t('Reiniciar como administrador', 'Restart as administrator')}</button>
            </div>
          )}
          <UpdateBanner t={t} />
          {inner && <button className="back" onClick={() => setPage(section[0])}><Icon name="arrow" style={{ transform: 'rotate(180deg)' }} />{t(section[1], section[2])}</button>}
          <Page key={page} />
        </main>
        <footer className="footer">
          <span className={'dot' + (prefs.boost ? ' on' : '')} />
          <span>{prefs.boost ? t('Game Boost activo', 'Game Boost on') : t('Game Boost apagado', 'Game Boost off')}</span>
          <span className="grow" />
          <span>v{prefs.version} · {t('por', 'by')} <b>Saayk</b></span>
          <button className="link heart" onClick={() => openLink('github')}><Icon name="heart" />{t('Apoyar', 'Support')}</button>
          <button className="link discord" onClick={() => openLink('discord')}><Icon name="discord" />Discord</button>
        </footer>
        {welcome && <Welcome onClose={() => setWelcome(false)} />}
      </div>
    </AppContext.Provider>
  )
}

/** A failing page must never leave a black window that cannot even be closed. */
class Guard extends Component {
  state = { error: null }
  static getDerivedStateFromError(error) { return { error } }
  render() {
    if (!this.state.error) return this.props.children
    return (
      <div className="crash">
        <h2>Algo ha fallado / Something went wrong</h2>
        <p className="muted small mono">{String(this.state.error?.message ?? this.state.error)}</p>
        <div className="row">
          <button className="btn primary" onClick={() => location.reload()}>Reintentar / Try again</button>
          <button className="btn" onClick={() => call('quit_app')}>Salir / Exit</button>
        </div>
      </div>
    )
  }
}

createRoot(document.getElementById('root')).render(
  <StrictMode>
    <Guard><ToastHost><App /></ToastHost></Guard>
  </StrictMode>
)

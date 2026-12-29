// Bear Performance — by Bear Client · developed by Saayk · MIT License
// github.com/Saayk/bear-performance · discord.gg/bearclient
import { Component, Fragment, StrictMode, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import './styles.css'
import { call, windowAction } from './api.js'
import { NAV, page as guide } from './guide.js'
import { AppContext, Icon, Spinner, ToastHost, errorText, pick, useToast } from './ui.jsx'
import Overview from './pages/Overview.jsx'
import Galactic from './pages/Galactic.jsx'
import GameSettings from './pages/GameSettings.jsx'
import Gpu from './pages/Gpu.jsx'
import Cpu from './pages/Cpu.jsx'
import Bios from './pages/Bios.jsx'
import Community from './pages/Community.jsx'
import Apps from './pages/Apps.jsx'
import Fixes from './pages/Fixes.jsx'
import Guide from './pages/Guide.jsx'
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
import Restore from './pages/Restore.jsx'
import Settings from './pages/Settings.jsx'
import Welcome from './Welcome.jsx'

// The names, order and explanations of the tabs live in guide.js.
const VIEWS = {
  overview: Overview, galactic: Galactic, gaming: Gaming, gamesettings: GameSettings, fps: Fps, crosshair: Crosshair, gpu: Gpu, cpu: Cpu, bios: Bios, memory: Memory,
  optimize: Optimize, network: Network, profiles: Profiles, community: Community, cleaner: Cleaner, startup: Startup, processes: Processes, apps: Apps, fixes: Fixes,
  system: System, guide: Guide, restore: Restore, settings: Settings
}

const DEFAULTS = { language: 'es', interval: 1500, motion: true, tray: false, notifications: true, startup: false, boost: false, boostPriority: true, boostBackground: true, boostTimer: true, boostStandby: false, boostPlan: true, boostServices: true, boostTimerMs: 5000, boostFreeMb: 1024, boostClose: [], autoClean: false, restorePoint: true, transparency: true, autoUpdate: true, onboarded: true, autoDetect: true, gameDscp: false, crosshair: false, crosshairStyle: 'cross-gap', crosshairColor: '#00ff66', crosshairSize: 28, crosshairThickness: 2, crosshairGap: 4, crosshairOpacity: 100, crosshairOutline: true, crosshairFullscreenOnly: false, crosshairX: 0, crosshairY: 0, version: '', admin: null, effects: false }

const groupOf = (id) => NAV.findIndex(([, , ids]) => ids.includes(id))

/** Groups down the left side; opening one shows its tabs and closes the rest. A pill slides to the active tab; Settings sits at the bottom. */
function Tabs({ page, setPage, t, lang, openLink }) {
  const bar = useRef(null)
  const [pill, setPill] = useState(null)
  const [open, setOpen] = useState(groupOf(page))
  useLayoutEffect(() => setOpen(groupOf(page)), [page])
  const place = useCallback(() => {
    const el = bar.current?.querySelector('[aria-current="page"]')
    setPill(el ? { y: el.offsetTop, h: el.offsetHeight } : null)
    return el
  }, [])
  useLayoutEffect(() => { place()?.scrollIntoView({ block: 'nearest' }) }, [page, lang, open, place])
  useEffect(() => {
    window.addEventListener('resize', place)
    return () => window.removeEventListener('resize', place)
  }, [place])
  const tab = (id) => {
    const g = guide(id)
    return (
      <button key={id} data-tab={id} className="tab" title={`${pick(lang, g.name)}: ${pick(lang, g.does)}`} aria-current={page === id ? 'page' : undefined} onClick={() => setPage(id)}>
        <Icon name={id} /><span>{pick(lang, g.name)}</span>
      </button>
    )
  }
  return (
    <nav className="tabs" aria-label={t('Secciones', 'Sections')}>
      <div className="tabs-scroll" ref={bar}>
        {pill && <span className="tab-indicator" style={{ height: pill.h, transform: `translateY(${pill.y}px)` }} />}
        {NAV.map(([title, icon, ids], i) => title ? (
          <Fragment key={icon}>
            <button className={ids.includes(page) ? 'tab tab-group here' : 'tab tab-group'} data-group={icon} title={`${pick(lang, title)}: ${ids.map((id) => pick(lang, guide(id).name)).join(', ')}`} aria-expanded={open === i} onClick={() => setOpen(open === i ? -1 : i)}>
              <Icon name={icon} /><span>{pick(lang, title)}</span><Icon name="chevron" className="chev" />
            </button>
            {open === i && <div className="tab-sub">{ids.map(tab)}</div>}
          </Fragment>
        ) : ids.map(tab))}
      </div>
      <div className="tabs-foot">
        <button className="side-promo" onClick={() => openLink('bearclient')} title="Bear Client">
          <img src="/bearclient.png" alt="" />
          <span><b>Bear Client</b>{t('Pruébalo en Minecraft', 'Try it in Minecraft')}</span>
        </button>
        {tab('settings')}
      </div>
    </nav>
  )
}

/** Without administrator rights nothing here works, so the app asks for them before anything else. */
function AdminGate({ t }) {
  const toast = useToast()
  const [busy, setBusy] = useState(false)
  return (
    <div className="welcome" role="dialog" aria-modal="true" aria-label={t('Hace falta ser administrador', 'Administrator rights needed')}>
      <div className="welcome-card">
        <img className="welcome-logo small" src="/logo.svg" alt="" />
        <h2>{t('Bear Performance necesita permisos de administrador', 'Bear Performance needs administrator rights')}</h2>
        <p>{t('Windows solo deja ajustar la gráfica, el procesador y el sistema a un administrador. Pulsa el botón y acepta el aviso con «Sí».', 'Windows only lets an administrator adjust the graphics card, the processor and the system. Press the button and accept the prompt with "Yes".')}</p>
        <div className="row" style={{ justifyContent: 'center' }}>
          <button className="btn ghost" onClick={() => call('quit_app')}>{t('Salir', 'Exit')}</button>
          <button className="btn go big" disabled={busy} onClick={async () => {
            setBusy(true)
            try { await call('relaunch_admin') } catch (e) { toast(errorText(e, t), 'bad'); setBusy(false) }
          }}>{busy ? <Spinner /> : <Icon name="shield" />}{t('Abrir como administrador', 'Open as administrator')}</button>
        </div>
      </div>
    </div>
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
  // The explanations under each title: shown until the user hides them (all pages at once).
  const [about, showAbout] = useState(() => localStorage.getItem('about') !== 'off')
  const setAbout = useCallback((on) => { showAbout(on); localStorage.setItem('about', on ? 'on' : 'off') }, [])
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
  const Page = VIEWS[page]
  const main = useRef(null)
  useLayoutEffect(() => { main.current?.scrollTo(0, 0) }, [page])
  const live = samples.at(-1)

  return (
    <AppContext.Provider value={{ page, about, setAbout, prefs, savePrefs, samples, live, navigate: setPage, openLink, showWelcome: () => setWelcome(true) }}>
      <div className="shell">
        <header className="titlebar" data-tauri-drag-region>
          <div className="brand">
            <img src="/logo.svg" alt="" />
            <strong>Bear Performance</strong>
            <span>by Bear Client</span>
          </div>
          <div className="grow" data-tauri-drag-region />
          {prefs.admin && <span className="admin"><Icon name="shield" />{t('Administrador', 'Administrator')}</span>}
          <div className="controls">
            <PowerMenu t={t} />
            <button aria-label={t('Minimizar', 'Minimize')} onClick={() => windowAction('minimize')}><Icon name="min" /></button>
            <button aria-label={t('Maximizar', 'Maximize')} onClick={() => windowAction('maximize')}><Icon name="max" /></button>
            <button className="close" aria-label={t('Cerrar', 'Close')} onClick={() => windowAction('close')}><Icon name="close" /></button>
          </div>
        </header>
        <Tabs page={page} setPage={setPage} t={t} lang={prefs.language} openLink={openLink} />
        <main className="content" ref={main}>
          {prefs.admin === false && !prefs.adminRequired && (
            <div className="notice warn banner-admin">
              <span className="grow">{t('Sin permisos de administrador no se puede optimizar ni medir FPS.',
                'Without administrator rights it cannot optimize or measure FPS.')}</span>
              <button className="btn primary" onClick={() => call('relaunch_admin').catch((e) => toast(errorText(e, t), 'bad'))}>{t('Reiniciar como administrador', 'Restart as administrator')}</button>
            </div>
          )}
          <UpdateBanner t={t} />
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
        {prefs.adminRequired && prefs.admin === false ? <AdminGate t={t} /> : welcome && <Welcome onClose={() => setWelcome(false)} />}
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

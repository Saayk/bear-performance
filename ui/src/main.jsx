// Bear Performance — by Bear Client · developed by Saayk · MIT License
// github.com/Saayk/bear-performance · discord.gg/bearclient
import { StrictMode, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import './styles.css'
import { call, windowAction } from './api.js'
import { AppContext, Icon, Spinner, ToastHost, errorText, useToast } from './ui.jsx'
import Overview from './pages/Overview.jsx'
import Optimize from './pages/Optimize.jsx'
import Gaming from './pages/Gaming.jsx'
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

const PAGES = [
  ['overview', 'Resumen', 'Overview', Overview],
  ['optimize', 'Optimizar', 'Optimize', Optimize],
  ['gaming', 'Juegos', 'Games', Gaming],
  ['fps', 'FPS', 'FPS', Fps],
  ['crosshair', 'Mira', 'Crosshair', Crosshair],
  ['network', 'Red', 'Network', Network],
  ['cleaner', 'Limpieza', 'Cleanup', Cleaner],
  ['memory', 'Memoria', 'Memory', Memory],
  ['startup', 'Inicio', 'Startup', Startup],
  ['processes', 'Procesos', 'Processes', Processes],
  ['system', 'Mi PC', 'My PC', System],
  ['restore', 'Restaurar', 'Restore', Restore]
]
const SETTINGS = ['settings', 'Ajustes', 'Settings', Settings]
const ALL = [...PAGES, SETTINGS]

const DEFAULTS = { language: 'es', interval: 1500, motion: true, tray: true, notifications: true, startup: false, boost: false, boostPriority: true, boostBackground: true, boostTimer: true, boostStandby: true, boostPlan: true, boostServices: true, boostTimerMs: 5000, boostFreeMb: 1024, autoClean: false, restorePoint: true, transparency: true, autoUpdate: true, onboarded: true, autoDetect: true, crosshair: false, crosshairStyle: 'cross-gap', crosshairColor: '#00ff66', crosshairSize: 28, crosshairThickness: 2, crosshairGap: 4, crosshairOpacity: 100, crosshairOutline: true, crosshairFullscreenOnly: false, crosshairX: 0, crosshairY: 0, version: '', admin: null, effects: false }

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
      {PAGES.map(tab)}
      <span className="tab-spacer" />
      <button className="side-promo" onClick={() => openLink('bearclient')} title="Bear Client">
        <img src="/bearclient.png" alt="" />
        <span><b>Bear Client</b>{t('Pruébalo en Minecraft', 'Try it in Minecraft')}</span>
      </button>
      {tab(SETTINGS)}
    </nav>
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

  const [welcome, setWelcome] = useState(false)
  useEffect(() => { call('preferences').then((p) => { setPrefs(p); if (!p.onboarded) setWelcome(true) }).catch(() => undefined) }, [])
  useEffect(() => {
    const root = document.documentElement
    root.lang = prefs.language
    root.classList.toggle('no-motion', !prefs.motion)
    root.classList.toggle('glass', !!(prefs.effects && prefs.transparency))
  }, [prefs.language, prefs.motion, prefs.effects, prefs.transparency])

  // Live counters for the overview (read straight from Windows by the backend).
  useEffect(() => {
    let alive = true
    let timer
    const tick = async () => {
      if (document.visibilityState === 'visible') {
        try {
          const s = await call('snapshot')
          if (alive) setSamples((list) => [...list.slice(-59), s])
        } catch { /* keep the last values */ }
      }
      if (alive) timer = setTimeout(tick, prefs.interval)
    }
    tick()
    return () => { alive = false; clearTimeout(timer) }
  }, [prefs.interval])

  const savePrefs = useCallback(async (next) => {
    setPrefs(next)
    try { setPrefs(await call('save_preferences', { settings: next })) } catch { call('preferences').then(setPrefs).catch(() => undefined) }
  }, [])

  const openLink = useCallback((id) => call('open_link', { id }).catch(() => undefined), [])
  const current = ALL.find((p) => p[0] === page) ?? ALL[0]
  const Page = current[3]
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
            <button aria-label={t('Minimizar', 'Minimize')} onClick={() => windowAction('minimize')}><Icon name="min" /></button>
            <button aria-label={t('Maximizar', 'Maximize')} onClick={() => windowAction('maximize')}><Icon name="max" /></button>
            <button className="close" aria-label={t('Cerrar', 'Close')} onClick={() => windowAction('close')}><Icon name="close" /></button>
          </div>
        </header>
        <Tabs page={page} setPage={setPage} t={t} openLink={openLink} />
        <main className="content">
          {prefs.admin === false && (
            <div className="notice warn" style={{ maxWidth: 1080, margin: '0 auto 16px' }}>
              {t('Bear Performance no se está ejecutando como administrador: las optimizaciones y el medidor de FPS fallarán. Ciérralo y ábrelo con «Ejecutar como administrador».',
                'Bear Performance is not running as administrator: optimizations and the FPS meter will fail. Reopen it with "Run as administrator".')}
            </div>
          )}
          <UpdateBanner t={t} />
          <Page key={page} live={live} />
        </main>
        <footer className="footer">
          <span className={'dot' + (prefs.boost ? ' on' : '')} />
          <span>{prefs.boost ? t('Game Boost activo', 'Game Boost on') : t('Game Boost apagado', 'Game Boost off')}</span>
          <span className="grow" />
          <span><b>Bear Performance</b> v{prefs.version} · by <b>Bear Client</b> · {t('desarrollado por', 'developed by')} <b>Saayk</b></span>
          <button className="link heart" onClick={() => openLink('github')}><Icon name="heart" />{t('Apoyar', 'Support')}</button>
          <button className="link discord" onClick={() => openLink('discord')}><Icon name="discord" />Discord</button>
        </footer>
        {welcome && <Welcome onClose={() => setWelcome(false)} />}
      </div>
    </AppContext.Provider>
  )
}

createRoot(document.getElementById('root')).render(
  <StrictMode>
    <ToastHost><App /></ToastHost>
  </StrictMode>
)

import { StrictMode, useCallback, useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import './styles.css'
import { call, windowAction } from './api.js'
import { AppContext, Icon, ToastHost } from './ui.jsx'
import Overview from './pages/Overview.jsx'
import Optimize from './pages/Optimize.jsx'
import Gaming from './pages/Gaming.jsx'
import Network from './pages/Network.jsx'
import Cleaner from './pages/Cleaner.jsx'
import Memory from './pages/Memory.jsx'
import Startup from './pages/Startup.jsx'
import Processes from './pages/Processes.jsx'
import System from './pages/System.jsx'
import Restore from './pages/Restore.jsx'
import Settings from './pages/Settings.jsx'

const PAGES = [
  ['overview', 'Resumen', 'Overview', Overview],
  ['optimize', 'Optimizar', 'Optimize', Optimize],
  ['gaming', 'Juegos', 'Games', Gaming],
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


const DEFAULTS = { language: 'es', interval: 1500, motion: true, tray: true, notifications: true, startup: false, boost: false, boostPriority: true, boostBackground: true, boostTimer: true, boostStandby: true, boostPlan: true, autoClean: false, restorePoint: true, version: '', admin: null }

function App() {
  const [page, setPage] = useState('overview')
  const [prefs, setPrefs] = useState(DEFAULTS)
  const [samples, setSamples] = useState([])
  const t = (es, en) => (prefs.language === 'en' ? en : es)

  useEffect(() => { call('preferences').then(setPrefs).catch(() => undefined) }, [])
  useEffect(() => {
    document.documentElement.lang = prefs.language
    document.documentElement.classList.toggle('no-motion', !prefs.motion)
  }, [prefs.language, prefs.motion])

  // Live counters for the overview (cheap: read straight from Windows by the backend).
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

  const current = ALL.find((p) => p[0] === page) ?? ALL[0]
  const Page = current[3]
  const live = samples.at(-1)

  return (
    <AppContext.Provider value={{ prefs, savePrefs, samples, live, navigate: setPage }}>
      <div className="shell">
        <aside className="sidebar">
          <div className="brand">
            <img src="/logo.png" alt="" />
            <strong>Bear Performance</strong>
          </div>
          <nav aria-label={t('Menú principal', 'Main navigation')} style={{ display: 'contents' }}>
            {PAGES.map((p) => (
              <button key={p[0]} className="nav-item" aria-current={page === p[0] ? 'page' : undefined} onClick={() => setPage(p[0])}>
                <Icon name={p[0]} />{t(p[1], p[2])}
              </button>
            ))}
            <div className="nav-spacer" />
            {[SETTINGS].map((p) => (
              <button key={p[0]} className="nav-item" aria-current={page === p[0] ? 'page' : undefined} onClick={() => setPage(p[0])}>
                <Icon name={p[0]} />{t(p[1], p[2])}
              </button>
            ))}
          </nav>
          <div className="sidebar-foot">
            <span className={'dot' + (prefs.boost ? ' on' : '')} />
            {prefs.boost ? 'Game Boost' : t('Boost apagado', 'Boost off')}
            <span style={{ marginLeft: 'auto' }}>v{prefs.version}</span>
          </div>
        </aside>
        <div className="main">
          <header className="titlebar" data-tauri-drag-region>
            <div className="controls">
              <button aria-label={t('Minimizar', 'Minimize')} onClick={() => windowAction('minimize')}><Icon name="min" /></button>
              <button aria-label={t('Maximizar', 'Maximize')} onClick={() => windowAction('maximize')}><Icon name="max" /></button>
              <button className="close" aria-label={t('Cerrar', 'Close')} onClick={() => windowAction('close')}><Icon name="close" /></button>
            </div>
          </header>
          <main className="content">
            {prefs.admin === false && (
              <div className="notice warn" style={{ maxWidth: 920, margin: '0 auto 20px' }}>
                {t('Bear Performance no se está ejecutando como administrador: las optimizaciones del sistema fallarán. Ciérralo y ábrelo con «Ejecutar como administrador».',
                  'Bear Performance is not running as administrator: system optimizations will fail. Reopen it with "Run as administrator".')}
              </div>
            )}
            <Page key={page} live={live} />
          </main>
        </div>
      </div>
    </AppContext.Provider>
  )
}

createRoot(document.getElementById('root')).render(
  <StrictMode>
    <ToastHost><App /></ToastHost>
  </StrictMode>
)

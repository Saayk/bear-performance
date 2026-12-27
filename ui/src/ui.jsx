// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Shared pieces: language, formatting, icons, small components and the toast system.
import { createContext, useCallback, useContext, useEffect, useRef, useState } from 'react'
import { call } from './api.js'

export const AppContext = createContext(null)
export const useApp = () => useContext(AppContext)

/** t('español', 'English') in the current language. */
export function useT() {
  const { prefs } = useApp()
  return useCallback((es, en) => (prefs.language === 'en' ? en : es), [prefs.language])
}

export const pick = (lang, pair) => (lang === 'en' ? pair?.[1] : pair?.[0]) ?? ''

export function bytes(n, digits = 1) {
  if (n == null || Number.isNaN(Number(n))) return '—'
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  let v = Number(n)
  let i = 0
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++ }
  return (i === 0 ? v.toFixed(0) : v.toFixed(digits)) + ' ' + units[i]
}

export const pct = (n) => (n == null ? '—' : Math.round(n) + '%')

export function uptime(s) {
  if (s == null) return '—'
  const d = Math.floor(s / 86400)
  const h = Math.floor((s % 86400) / 3600)
  const m = Math.floor((s % 3600) / 60)
  return (d ? d + ' d ' : '') + h + ' h ' + m + ' min'
}

export const date = (iso, lang) => (iso ? new Date(iso).toLocaleString(lang === 'en' ? 'en-GB' : 'es-ES', { dateStyle: 'medium', timeStyle: 'short' }) : '—')

/** Error codes from the backend in words. */
export function errorText(error, t) {
  const code = String(error?.message ?? error ?? '')
  const known = {
    'not-applicable': t('No aplica a este PC.', 'Not applicable to this PC.'),
    'not-verified': t('Windows no aceptó el cambio. ¿Bear Performance está como administrador?', 'Windows refused the change. Is Bear Performance running as administrator?'),
    'no-adapter': t('No hay ningún adaptador de red conectado.', 'No connected network adapter.'),
    'dns-unreachable': t('Ese DNS no responde desde tu conexión, así que no se ha cambiado nada.', 'That DNS does not answer from your connection, so nothing was changed.'),
    'no-performance-plan': t('Este PC no tiene un plan de alto rendimiento disponible.', 'This PC has no high performance plan available.'),
    'update-offline': t('No se pudo contactar con GitHub. Revisa tu conexión, el antivirus o el firewall, o descarga la versión desde la página de GitHub.', 'Could not reach GitHub. Check your connection, antivirus or firewall, or download the version from the GitHub page.'),
    'update-manual': t('Esta versión no se puede instalar sola desde aquí: descárgala desde la página de GitHub.', 'This version cannot be installed from here: download it from the GitHub page.'),
    'update-none': t('Ya tienes la última versión.', 'You already have the latest version.'),
    'update-download': t('La descarga falló. Inténtalo de nuevo.', 'The download failed. Try again.'),
    'update-corrupt': t('El instalador descargado no coincide con el publicado. No se ha ejecutado.', 'The downloaded installer does not match the published one. It was not run.'),
    'update-run': t('No se pudo iniciar el instalador.', 'Could not start the installer.'),
    'fps-admin': t('Medir FPS necesita que Bear Performance esté abierto como administrador.', 'Measuring FPS needs Bear Performance running as administrator.'),
    'fps-no-frames': t('El juego no dibujó fotogramas durante la medición. Juega con él en primer plano mientras mide.', 'The game drew no frames while measuring. Keep playing it in front while it measures.'),
    'fps-game-closed': t('El juego se cerró.', 'The game closed.'),
    'already-admin': t('Ya está abierto como administrador.', 'It is already running as administrator.'),
    'elevation-declined': t('Windows no dio permisos de administrador. Vuelve a intentarlo y pulsa «Sí» en el aviso.', 'Windows did not grant administrator rights. Try again and press "Yes" on the prompt.'),
    'unknown-profile': t('Ese perfil no existe.', 'That profile does not exist.'),
    'profile-not-applied': t('Este perfil no está aplicado.', 'This profile is not applied.'),
    'invalid-selection': t('Selección no válida.', 'Invalid selection.'),
    'invalid-link': t('Enlace no válido.', 'Invalid link.'),
    'open-failed': t('No se pudo abrir el enlace.', 'Could not open the link.'),
    'update-bad-asset': t('La versión publicada no tiene un instalador válido.', 'The published release has no valid installer.')
  }
  if (known[code]) return known[code]
  if (/access|denied|acceso|reg-write|reg-open|sc-config|5\)/i.test(code)) {
    // Only ask for administrator when the app really is not one: otherwise the cause is Windows
    // protecting that setting, and telling an administrator to "run as administrator" is wrong.
    if (globalThis.__bearAdmin === false) return t('Acceso denegado: abre Bear Performance como administrador.', 'Access denied: run Bear Performance as administrator.')
    return t('Windows protege este ajuste y no dejó cambiarlo (aunque seas administrador). Puede ser tu antivirus o una política de tu PC. El resto de optimizaciones no se ven afectadas.', 'Windows protects this setting and would not let it change (even as administrator). It may be your antivirus or a policy on your PC. The other optimizations are not affected.')
  }
  return code || t('Algo salió mal.', 'Something went wrong.')
}

/** One failed optimization in words: "Name: reason". */
export function failureText(entry, tweaks, lang, t) {
  const row = (tweaks ?? []).find((x) => x.id === entry?.id)
  const name = row ? pick(lang, [row.es?.[0], row.en?.[0]]) : ''
  const reason = errorText(entry?.error, t)
  return name ? `${name}: ${reason}` : reason
}

/** What is left to do for the changes to take effect. */
export function rebootText(reboot, t) {
  return reboot === 'restart' ? t(' Reinicia el PC para que todo tenga efecto.', ' Restart the PC for everything to take effect.')
    : reboot === 'relogin' ? t(' Cierra sesión y vuelve a entrar para terminar.', ' Sign out and back in to finish.') : ''
}

/** Tells the result of applying optimizations; false when the user said no. */
export function applyReport(report, tweaks, lang, t, toast) {
  if (report === false) return false
  const n = report.applied.length
  toast((n === 1 ? t('1 ajuste aplicado.', '1 setting applied.') : t(`${n} ajustes aplicados.`, `${n} settings applied.`)) + rebootText(report.reboot, t), n ? 'ok' : 'bad')
  report.failed.forEach((f) => toast(failureText(f, tweaks, lang, t), 'bad'))
  return true
}

const PATHS = {
  tools: 'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z',
  overview: 'M3 13h8V3H3v10zm0 8h8v-6H3v6zm10 0h8V11h-8v10zm0-18v6h8V3h-8z',
  optimize: 'M13 2 4.5 13.5H11L10 22l8.5-11.5H12L13 2z',
  gaming: 'M7.5 8h9a5 5 0 0 1 4.9 6l-.7 3.4a2.5 2.5 0 0 1-4.4 1.1L14.5 16h-5l-1.8 2.5a2.5 2.5 0 0 1-4.4-1.1L2.6 14a5 5 0 0 1 4.9-6zM7 11v3M5.5 12.5h3M15.5 12h.01M18 13.5h.01',
  network: 'M2 8.5a15 15 0 0 1 20 0M5 12a10.5 10.5 0 0 1 14 0M8.5 15.5a5.5 5.5 0 0 1 7 0M12 19h.01',
  cleaner: 'M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14M10 10v6M14 10v6',
  memory: 'M4 7h16v10H4zM8 7V4M12 7V4M16 7V4M8 20v-3M12 20v-3M16 20v-3M7.5 10.5h2v3h-2zM11 10.5h2v3h-2zM14.5 10.5h2v3h-2z',
  startup: 'M12 3v9M7.05 6.05a7 7 0 1 0 9.9 0',
  power: 'M12 3v9M7.05 6.05a7 7 0 1 0 9.9 0',
  processes: 'M4 6h16M4 12h16M4 18h10',
  system: 'M4 5h16v10H4zM9 19h6M12 15v4',
  restore: 'M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5',
  settings: 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z',
  cpu: 'M6 6h12v12H6zM9 9h6v6H9zM9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4',
  gpu: 'M2 7h20v10H2zM6 17v3M10 17v3M8 12a2 2 0 1 0 4 0 2 2 0 0 0-4 0zM15 10h4M15 13h4',
  ram: 'M3 8h18v8H3zM7 8v8M11 8v8M15 8v8M3 19h18',
  check: 'M20 6 9 17l-5-5',
  plus: 'M12 5v14M5 12h14',
  search: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM21 21l-4.3-4.3',
  refresh: 'M21 12a9 9 0 1 1-2.6-6.4L21 8M21 3v5h-5',
  download: 'M12 3v12M7 10l5 5 5-5M5 21h14',
  undo: 'M9 14 4 9l5-5M4 9h11a5 5 0 0 1 0 10h-3',
  trash: 'M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14',
  bolt: 'M13 2 4.5 13.5H11L10 22l8.5-11.5H12L13 2z',
  shield: 'M12 3 4 6v6c0 5 3.5 8 8 9 4.5-1 8-4 8-9V6l-8-3z',
  crosshair: 'M12 2v5M12 17v5M2 12h5M17 12h5M12 12h.01M19 12a7 7 0 1 1-14 0 7 7 0 0 1 14 0',
  play: 'M7 4.5v15l12.5-7.5L7 4.5z',
  fps: 'M12 14l4-5M3.5 18a10 10 0 1 1 17 0M12 14a1 1 0 1 0 0 .01',
  heart: 'M12 20s-7-4.4-9.2-9A5 5 0 0 1 12 6a5 5 0 0 1 9.2 5C19 15.6 12 20 12 20z',
  discord: 'M8.5 7.5a13 13 0 0 1 7 0M7 17c-1.6-.5-3-1.4-4-2.5.2-3.6 1.2-6.7 3-9.2A15 15 0 0 1 9.5 4l.5 1.2M17 17c1.6-.5 3-1.4 4-2.5-.2-3.6-1.2-6.7-3-9.2A15 15 0 0 0 14.5 4l-.5 1.2M8 16.2a12 12 0 0 0 8 0M9 12.5h.01M15 12.5h.01',
  star: 'M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1-4.4-4.3 6.1-.9L12 3z',
  sparkle: 'M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5 18 18M6 18l2.5-2.5M15.5 8.5 18 6',
  min: 'M2 6h8',
  max: 'M2 2h8v8H2z',
  close: 'M2 2l8 8M10 2l-8 8',
  arrow: 'M5 12h14M13 6l6 6-6 6',
  clock: 'M12 7v5l3 2M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z',
  profiles: 'M4 5h16M4 12h16M4 19h16M8 3v4M15 10v4M10 17v4',
  info: 'M12 8h.01M11 12h1v5h1M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0z',
  chevron: 'M6 9l6 6 6-6',
}

export function Icon({ name, ...props }) {
  const small = ['min', 'max', 'close'].includes(name)
  return (
    <svg viewBox={small ? '0 0 12 12' : '0 0 24 24'} fill="none" stroke="currentColor" strokeWidth={small ? 1.2 : 1.8} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" {...props}>
      <path d={PATHS[name]} />
    </svg>
  )
}

export function Switch({ checked, onChange, disabled, label }) {
  return (
    <label className="switch">
      <input type="checkbox" role="switch" aria-label={label} checked={!!checked} disabled={disabled} onChange={(e) => onChange(e.target.checked)} />
      <span />
    </label>
  )
}

const EFFECTS = {
  fps: ['Más FPS', 'More FPS'], latency: ['Menos input lag', 'Less input lag'], ping: ['Mejor ping', 'Better ping'], smooth: ['Más fluidez', 'Smoother'],
  ram: ['Libera RAM', 'Frees RAM'], disk: ['Menos disco', 'Less disk use'], cpu: ['Libera CPU', 'Frees CPU'], stability: ['Más estable', 'More stable']
}

/** What an optimization aims at, as small labels. */
export function Effects({ list }) {
  const { prefs } = useApp()
  return <>{(list ?? []).filter((e) => EFFECTS[e]).map((e) => <span key={e} className={'pill effect ' + e}>{pick(prefs.language, EFFECTS[e])}</span>)}</>
}

export function Spinner() {
  return <span className="spinner" role="status" />
}

/** Line sparkline of 0–100 values (or any values with `max`). */
export function Spark({ values, max = 100 }) {
  const w = 240
  const h = 40
  const pts = values.length > 1 ? values : [0, 0]
  const step = w / Math.max(1, pts.length - 1)
  const y = (v) => h - 3 - (Math.max(0, Math.min(max, v ?? 0)) / max) * (h - 6)
  const line = pts.map((v, i) => `${(i * step).toFixed(1)},${y(v).toFixed(1)}`).join(' ')
  return (
    <svg className="spark" viewBox={`0 0 ${w} ${h}`} preserveAspectRatio="none" aria-hidden="true">
      <defs>
        <linearGradient id="sparkLine" x1="0" x2="1"><stop offset="0" stopColor="#8a95a8" /><stop offset="1" stopColor="#f4f6f8" /></linearGradient>
        <linearGradient id="sparkFill" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="#c3cbd8" stopOpacity="0.22" /><stop offset="1" stopColor="#c3cbd8" stopOpacity="0" /></linearGradient>
      </defs>
      <polygon points={`0,${h} ${line} ${w},${h}`} fill="url(#sparkFill)" />
      <polyline points={line} fill="none" stroke="url(#sparkLine)" strokeWidth="1.8" strokeLinejoin="round" vectorEffect="non-scaling-stroke" />
    </svg>
  )
}

/** Animates a number towards its new value. */
export function useCountUp(target, ms = 900) {
  const [value, setValue] = useState(target ?? 0)
  const from = useRef(target ?? 0)
  useEffect(() => {
    if (target == null) return
    const start = performance.now()
    const a = from.current
    let raf
    const tick = (now) => {
      const k = Math.min(1, (now - start) / ms)
      const eased = 1 - Math.pow(1 - k, 3)
      const v = a + (target - a) * eased
      setValue(v)
      from.current = v
      if (k < 1) raf = requestAnimationFrame(tick)
    }
    raf = requestAnimationFrame(tick)
    return () => cancelAnimationFrame(raf)
  }, [target, ms])
  return target == null ? null : value
}

/** Score ring 0–100 in brushed silver. */
export function Ring({ value, label }) {
  const r = 58
  const c = 2 * Math.PI * r
  const shown = useCountUp(value)
  const v = Math.max(0, Math.min(100, shown ?? 0))
  return (
    <div className="ring">
      <svg viewBox="0 0 136 136">
        <defs><linearGradient id="ring" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stopColor="#ffffff" /><stop offset="0.45" stopColor="#c9d0dc" /><stop offset="1" stopColor="#677287" /></linearGradient></defs>
        <circle cx="68" cy="68" r={r} stroke="rgba(255,255,255,0.07)" strokeWidth="10" fill="none" />
        <circle cx="68" cy="68" r={r} stroke="url(#ring)" strokeWidth="10" fill="none" strokeLinecap="round" strokeDasharray={c} strokeDashoffset={c * (1 - v / 100)} />
      </svg>
      <div className="value"><div><strong className="metal">{value == null ? '—' : Math.round(v)}</strong><span>{label}</span></div></div>
    </div>
  )
}

export function PageHead({ title, text, children }) {
  return (
    <div className="page-head">
      <div><h2>{title}</h2>{text && <p>{text}</p>}</div>
      {children && <div className="row">{children}</div>}
    </div>
  )
}

/** Loads data from a backend command; reload() runs it again. */
export function useCommand(command, args, deps = []) {
  const [data, setData] = useState()
  const [error, setError] = useState()
  const [loading, setLoading] = useState(true)
  const alive = useRef(true)
  const load = useCallback(async () => {
    setLoading(true)
    try {
      const value = await call(command, args)
      if (alive.current) { setData(value); setError(undefined) }
    } catch (e) {
      if (alive.current) setError(e)
    } finally {
      if (alive.current) setLoading(false)
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps)
  useEffect(() => {
    alive.current = true
    load()
    return () => { alive.current = false }
  }, [load])
  return { data, setData, error, loading, reload: load }
}

export const ToastContext = createContext(() => {})
export const useToast = () => useContext(ToastContext)

export function ToastHost({ children }) {
  const [items, setItems] = useState([])
  const push = useCallback((text, kind = 'info') => {
    const id = Math.random()
    setItems((list) => [...list, { id, text, kind }])
    setTimeout(() => setItems((list) => list.filter((i) => i.id !== id)), Math.max(4800, text.length * 70))
  }, [])
  return (
    <ToastContext.Provider value={push}>
      {children}
      <div className="toast-wrap" aria-live="polite">
        {items.map((i) => <div key={i.id} className={'toast ' + i.kind}>{i.text}</div>)}
      </div>
    </ToastContext.Provider>
  )
}

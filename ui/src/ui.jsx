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
    'no-performance-plan': t('Este PC no tiene un plan de alto rendimiento disponible.', 'This PC has no high performance plan available.'),
    'update-offline': t('No se pudo contactar con GitHub. Revisa tu conexión.', 'Could not reach GitHub. Check your connection.'),
    'update-none': t('Ya tienes la última versión.', 'You already have the latest version.'),
    'update-download': t('La descarga falló. Inténtalo de nuevo.', 'The download failed. Try again.'),
    'update-corrupt': t('El instalador descargado no coincide con el publicado. No se ha ejecutado.', 'The downloaded installer does not match the published one. It was not run.'),
    'update-bad-asset': t('La versión publicada no tiene un instalador válido.', 'The published release has no valid installer.')
  }
  if (known[code]) return known[code]
  if (/access|denied|acceso|reg-write|5\)/i.test(code)) return t('Acceso denegado: abre Bear Performance como administrador.', 'Access denied: run Bear Performance as administrator.')
  return code || t('Algo salió mal.', 'Something went wrong.')
}

const PATHS = {
  overview: 'M3 13h8V3H3v10zm0 8h8v-6H3v6zm10 0h8V11h-8v10zm0-18v6h8V3h-8z',
  optimize: 'M13 2 4.5 13.5H11L10 22l8.5-11.5H12L13 2z',
  gaming: 'M7.5 8h9a5 5 0 0 1 4.9 6l-.7 3.4a2.5 2.5 0 0 1-4.4 1.1L14.5 16h-5l-1.8 2.5a2.5 2.5 0 0 1-4.4-1.1L2.6 14a5 5 0 0 1 4.9-6zM7 11v3M5.5 12.5h3M15.5 12h.01M18 13.5h.01',
  network: 'M2 8.5a15 15 0 0 1 20 0M5 12a10.5 10.5 0 0 1 14 0M8.5 15.5a5.5 5.5 0 0 1 7 0M12 19h.01',
  cleaner: 'M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14M10 10v6M14 10v6',
  memory: 'M4 7h16v10H4zM8 7V4M12 7V4M16 7V4M8 20v-3M12 20v-3M16 20v-3M7.5 10.5h2v3h-2zM11 10.5h2v3h-2zM14.5 10.5h2v3h-2z',
  startup: 'M12 3v9M7.05 6.05a7 7 0 1 0 9.9 0',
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
  min: 'M2 6h8',
  max: 'M2 2h8v8H2z',
  close: 'M2 2l8 8M10 2l-8 8'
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

export function Spinner() {
  return <span className="spinner" role="status" />
}

/** Thin line sparkline of 0–100 values. */
export function Spark({ values }) {
  const w = 240
  const h = 28
  const pts = values.length > 1 ? values : [0, 0]
  const step = w / Math.max(1, pts.length - 1)
  const y = (v) => h - 2 - (Math.max(0, Math.min(100, v ?? 0)) / 100) * (h - 4)
  const line = pts.map((v, i) => `${(i * step).toFixed(1)},${y(v).toFixed(1)}`).join(' ')
  return (
    <svg className="spark" viewBox={`0 0 ${w} ${h}`} preserveAspectRatio="none" aria-hidden="true">
      <polyline points={line} fill="none" stroke="#a8efde" strokeOpacity="0.8" strokeWidth="1.25" strokeLinejoin="round" vectorEffect="non-scaling-stroke" />
    </svg>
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
    setTimeout(() => setItems((list) => list.filter((i) => i.id !== id)), 4800)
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

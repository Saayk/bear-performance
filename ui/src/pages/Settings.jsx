import { useState } from 'react'
import { call } from '../api.js'
import { PageHead, Spinner, Switch, errorText, useApp, useT, useToast } from '../ui.jsx'

function Updates() {
  const t = useT()
  const toast = useToast()
  const [info, setInfo] = useState()
  const [busy, setBusy] = useState('')

  async function check() {
    setBusy('check')
    try {
      const r = await call('check_update')
      setInfo(r)
      if (!r.newer) toast(t('Ya tienes la última versión.', 'You already have the latest version.'), 'ok')
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }
  async function install() {
    setBusy('install')
    try { await call('install_update') } catch (e) { toast(errorText(e, t), 'bad'); setBusy('') }
  }

  return (
    <div className="card">
      <div className="spread">
        <div>
          <h3>{t('Actualizaciones', 'Updates')}</h3>
          <p className="sub">{info?.newer ? t(`Versión ${info.latest} disponible.`, `Version ${info.latest} available.`) : t('Solo se comprueba cuando pulsas el botón. Se descarga de GitHub Releases.', 'Only checked when you press the button. Downloaded from GitHub Releases.')}</p>
        </div>
        {info?.newer
          ? <button className="btn primary" disabled={!!busy} onClick={install}>{busy === 'install' && <Spinner />}{busy === 'install' ? t('Descargando…', 'Downloading…') : t('Descargar e instalar', 'Download and install')}</button>
          : <button className="btn" disabled={!!busy} onClick={check}>{busy === 'check' && <Spinner />}{t('Buscar actualizaciones', 'Check for updates')}</button>}
      </div>
      {info?.newer && info.notes && <pre className="muted small" style={{ whiteSpace: 'pre-wrap', fontFamily: 'inherit', margin: '12px 0 0' }}>{info.notes}</pre>}
    </div>
  )
}

export default function Settings() {
  const t = useT()
  const { prefs, savePrefs } = useApp()
  const set = (key, value) => savePrefs({ ...prefs, [key]: value })

  const toggles = [
    ['startup', 'Iniciar con Windows', 'Start with Windows', 'Arranca minimizado en la bandeja al iniciar sesión, para que Game Boost esté listo.', 'Starts minimized in the tray at sign-in so Game Boost is ready.'],
    ['tray', 'Seguir en la bandeja al cerrar', 'Keep running in the tray when closed', 'Necesario para Game Boost y la limpieza automática.', 'Needed for Game Boost and automatic cleanup.'],
    ['notifications', 'Notificaciones', 'Notifications', 'Avisos de Game Boost y de la limpieza automática.', 'Game Boost and automatic cleanup alerts.'],
    ['restorePoint', 'Punto de restauración antes de optimizar', 'Restore point before optimizing', 'Crea un punto de restauración de Windows antes de aplicar optimizaciones.', 'Creates a Windows restore point before applying optimizations.'],
    ['autoClean', 'Limpieza automática semanal', 'Weekly automatic cleanup', 'Temporales, volcados y descargas de Windows Update, una vez por semana.', 'Temp files, crash dumps and Windows Update downloads, once a week.'],
    ['motion', 'Animaciones', 'Animations', 'Desactívalas si prefieres una interfaz sin movimiento.', 'Turn them off for a still interface.']
  ]

  return (
    <div className="page">
      <PageHead title={t('Ajustes', 'Settings')} />
      <div className="card">
        <div className="settings-row">
          <div><strong>{t('Idioma', 'Language')}</strong></div>
          <select value={prefs.language} onChange={(e) => set('language', e.target.value)}>
            <option value="es">Español</option>
            <option value="en">English</option>
          </select>
        </div>
        <div className="settings-row">
          <div><strong>{t('Frecuencia del monitor', 'Monitor refresh')}</strong><span>{t('Cada cuánto se actualizan CPU, GPU y RAM en el resumen.', 'How often CPU, GPU and RAM update on the overview.')}</span></div>
          <select value={prefs.interval} onChange={(e) => set('interval', Number(e.target.value))}>
            {[1000, 1500, 3000, 5000].map((ms) => <option key={ms} value={ms}>{ms / 1000} s</option>)}
          </select>
        </div>
        {toggles.map(([key, es, en, des, den]) => (
          <div className="settings-row" key={key}>
            <div><strong>{t(es, en)}</strong><span>{t(des, den)}</span></div>
            <Switch label={t(es, en)} checked={prefs[key]} onChange={(v) => set(key, v)} />
          </div>
        ))}
      </div>
      <Updates />
      <div className="card about">
        <img src="/logo.png" alt="" />
        <div>
          <h3>Bear Performance {prefs.version}</h3>
          <p className="sub">{t('por Bear Client · Software libre bajo licencia MIT. Sin cuentas, sin anuncios y sin telemetría.', 'by Bear Client · Free software under the MIT license. No accounts, no ads and no telemetry.')}</p>
        </div>
      </div>
    </div>
  )
}

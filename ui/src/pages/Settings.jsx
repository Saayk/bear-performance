// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, Switch, errorText, useApp, useT, useToast } from '../ui.jsx'

function Updates() {
  const t = useT()
  const toast = useToast()
  const { prefs, savePrefs, openLink } = useApp()
  const [info, setInfo] = useState()
  const [busy, setBusy] = useState('')

  async function check() {
    setBusy('check')
    try {
      const r = await call('check_update')
      setInfo(r)
      if (!r.newer) toast(t('Ya tienes la última versión.', 'You already have the latest version.'), 'ok')
      else if (r.manual) toast(t('Hay una versión nueva, pero hay que descargarla desde GitHub.', 'There is a new version, but it has to be downloaded from GitHub.'), 'info')
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }
  async function install() {
    setBusy('install')
    try { await call('install_update') } catch (e) {
      toast(errorText(e, t), 'bad')
      if (String(e?.message ?? e) === 'update-manual') openLink('releases')
      setBusy('')
    }
  }

  return (
    <div className="card">
      <div className="settings-row">
        <div>
          <strong>{t('Actualizar automáticamente', 'Update automatically')}</strong>
          <span>{t('Busca versiones nuevas en GitHub al abrir y cada 6 horas. Se instalan solas cuando no estás jugando y Bear Performance vuelve a abrirse.', 'Looks for new versions on GitHub at start and every 6 hours. They install on their own when you are not playing and Bear Performance opens again.')}</span>
        </div>
        <Switch label={t('Actualizar automáticamente', 'Update automatically')} checked={prefs.autoUpdate} onChange={(v) => savePrefs({ ...prefs, autoUpdate: v })} />
      </div>
      <div className="settings-row">
        <div>
          <strong>{info?.newer ? t(`Versión ${info.latest} disponible`, `Version ${info.latest} available`) : t(`Versión ${prefs.version}`, `Version ${prefs.version}`)}</strong>
          <span>{t('Cada instalador se comprueba con la huella SHA-256 que publica GitHub antes de ejecutarse.', 'Every installer is checked against the SHA-256 digest GitHub publishes before it runs.')}</span>
        </div>
        {info?.newer && info.manual
          ? <button className="btn primary" onClick={() => openLink('releases')}><Icon name="download" />{t('Descargar desde GitHub', 'Download from GitHub')}</button>
          : info?.newer
          ? <button className="btn primary" disabled={!!busy} onClick={install}>{busy === 'install' ? <Spinner /> : <Icon name="download" />}{busy === 'install' ? t('Descargando…', 'Downloading…') : t('Actualizar ahora', 'Update now')}</button>
          : <button className="btn" disabled={!!busy} onClick={check}>{busy === 'check' ? <Spinner /> : <Icon name="refresh" />}{t('Buscar actualizaciones', 'Check for updates')}</button>}
      </div>
      {info?.newer && info.notes && <pre className="muted small" style={{ whiteSpace: 'pre-wrap', fontFamily: 'inherit', margin: '4px 0 0' }}>{info.notes}</pre>}
    </div>
  )
}

export default function Settings() {
  const t = useT()
  const { prefs, savePrefs, openLink, showWelcome } = useApp()
  const toast = useToast()
  const set = (key, value) => savePrefs({ ...prefs, [key]: value })
  async function reanalyze() {
    try { const r = await call('analyze_pc'); toast(r.changed ? t('Tu hardware cambió desde el último análisis. Mira Resumen > Tu PC.', 'Your hardware changed since the last analysis. See Overview > Your PC.') : t('Análisis actualizado. Mira Resumen > Tu PC.', 'Analysis updated. See Overview > Your PC.'), 'ok') } catch (e) { toast(errorText(e, t), 'bad') }
  }

  const toggles = [
    ['startup', 'Iniciar con Windows', 'Start with Windows', 'Arranca minimizado en la bandeja al iniciar sesión, para que Game Boost esté listo.', 'Starts minimized in the tray at sign-in so Game Boost is ready.'],
    ['tray', 'Seguir en la bandeja al cerrar', 'Keep running in the tray when closed', 'Si lo apagas, cerrar la ventana cierra Bear Performance del todo (sin procesos en segundo plano). Game Boost, la limpieza y las actualizaciones automáticas solo funcionan mientras está abierto.', 'If off, closing the window quits Bear Performance completely (no background processes). Game Boost, cleanup and automatic updates only work while it is open.'],
    ['notifications', 'Notificaciones', 'Notifications', 'Avisos de Game Boost, limpieza automática y actualizaciones.', 'Game Boost, automatic cleanup and update alerts.'],
    ['restorePoint', 'Punto de restauración antes de optimizar', 'Restore point before optimizing', 'Crea un punto de restauración de Windows antes de aplicar optimizaciones.', 'Creates a Windows restore point before applying optimizations.'],
    ['gameDscp', 'Prioridad de red por juego (DSCP)', 'Network priority per game (DSCP)', 'Marca el tráfico de cada juego optimizado como prioritario. Solo ayuda si tu router o Wi-Fi lo respeta; en algunas redes Wi-Fi puede empeorar el ping, por eso viene apagado. Se aplica al optimizar un juego.', 'Marks each optimized game\'s traffic as priority. It only helps if your router or Wi-Fi honours it; on some Wi-Fi networks it can worsen ping, so it is off by default. Applied when you optimize a game.'],
    ['autoClean', 'Limpieza automática semanal', 'Weekly automatic cleanup', 'Temporales, volcados y descargas de Windows Update, una vez por semana.', 'Temp files, crash dumps and Windows Update downloads, once a week.']
  ]
  const looks = [
    ['transparency', 'Transparencias', 'Transparency', prefs.effects ? 'La ventana deja ver tu fondo de escritorio con el efecto Mica de Windows 11.' : 'Necesita Windows 11.', prefs.effects ? 'The window lets your desktop show through with the Windows 11 Mica effect.' : 'Needs Windows 11.', !prefs.effects],
    ['motion', 'Animaciones', 'Animations', 'Desactívalas si prefieres una interfaz sin movimiento.', 'Turn them off for a still interface.']
  ]

  return (
    <div className="page">
      <PageHead title={t('Ajustes', 'Settings')} />
      <div className="card promo">
        <img src="/bearclient.png" alt="" />
        <div style={{ flex: 1 }}>
          <h3 className="metal">{t('¿Te gustó Bear Performance? Prueba Bear Client', 'Like Bear Performance? Try Bear Client')}</h3>
          <p>{t('Nuestro propio cliente de Minecraft, hecho para ir junto a Bear Performance: el PC optimizado por fuera y Minecraft optimizado por dentro. Game Boost reconoce Minecraft solo y le da prioridad en cuanto lo abres. Los dos juntos: el máximo rendimiento.',
            'Our own Minecraft client, made to run alongside Bear Performance: your PC optimized on the outside and Minecraft optimized on the inside. Game Boost recognizes Minecraft by itself and gives it priority as soon as you open it. Both together: maximum performance.')}</p>
          <div className="tags">
            <span>{t('Gratis', 'Free')}</span><span>1.8.9 – 26</span><span>{t('Compatible con Bear Performance', 'Works with Bear Performance')}</span>
          </div>
        </div>
        <button className="btn primary" onClick={() => openLink('bearclient')}><Icon name="download" />{t('Descargar Bear Client', 'Get Bear Client')}</button>
      </div>
      <div className="card">
        <div className="settings-row">
          <div><strong>{t('Idioma', 'Language')}</strong></div>
          <select value={prefs.language} onChange={(e) => set('language', e.target.value)}>
            <option value="es">Español</option>
            <option value="en">English</option>
          </select>
        </div>
        {toggles.map(([key, es, en, des, den]) => (
          <div className="settings-row" key={key}>
            <div><strong>{t(es, en)}</strong><span>{t(des, den)}</span></div>
            <Switch label={t(es, en)} checked={prefs[key]} onChange={(v) => set(key, v)} />
          </div>
        ))}
      </div>

      <div className="card">
        {looks.map(([key, es, en, des, den, disabled]) => (
          <div className="settings-row" key={key}>
            <div><strong>{t(es, en)}</strong><span>{t(des, den)}</span></div>
            <Switch label={t(es, en)} checked={prefs[key] && !disabled} disabled={disabled} onChange={(v) => set(key, v)} />
          </div>
        ))}
        <div className="settings-row">
          <div><strong>{t('Frecuencia del monitor', 'Monitor refresh')}</strong><span>{t('Cada cuánto se actualizan CPU, GPU y RAM en el resumen.', 'How often CPU, GPU and RAM update on the overview.')}</span></div>
          <select value={prefs.interval} onChange={(e) => set('interval', Number(e.target.value))}>
            {[1000, 1500, 3000, 5000].map((ms) => <option key={ms} value={ms}>{ms / 1000} s</option>)}
          </select>
        </div>
      </div>

      <div className="card">
        <div className="settings-row">
          <div><strong>{t('Apagar y cerrar Bear Performance', 'Turn off and close Bear Performance')}</strong><span>{t('El botón de apagado de arriba a la derecha: «Salir por completo» cierra la app; «Apagar y salir» además quita Game Boost, mira e inicio con Windows; «Apagar, deshacer todo y salir» además restaura todas las optimizaciones. Para desinstalar: Configuración de Windows > Aplicaciones; el desinstalador te ofrece restaurar tu PC.', 'The power button at the top right: "Quit completely" closes the app; "Turn off and quit" also removes Game Boost, the crosshair and start with Windows; "Turn off, undo everything and quit" also restores every optimization. To uninstall: Windows Settings > Apps; the uninstaller offers to restore your PC.')}</span></div>
        </div>
        <div className="settings-row">
          <div><strong>{t('Analizar mi PC de nuevo', 'Analyze my PC again')}</strong><span>{t('Vuelve a leer tu hardware, actualiza la memoria de Bear Performance y recomienda un perfil.', 'Reads your hardware again, updates Bear Performance\'s memory of your PC and recommends a profile.')}</span></div>
          <button className="btn" onClick={reanalyze}><Icon name="search" />{t('Analizar', 'Analyze')}</button>
        </div>
      </div>

      <Updates />

      <div className="card about">
        <img src="/logo.svg" alt="" />
        <div style={{ flex: 1 }}>
          <h3 className="metal" style={{ fontSize: 18 }}>Bear Performance {prefs.version}</h3>
          <p className="sub">{t('por Bear Client · desarrollado por Saayk', 'by Bear Client · developed by Saayk')}</p>
          <p className="sub">{t('Software libre bajo licencia MIT. Sin cuentas, sin publicidad de terceros y sin telemetría.', 'Free software under the MIT license. No accounts, no third-party ads and no telemetry.')}</p>
        </div>
        <div className="row">
          <button className="btn ghost" onClick={showWelcome}><Icon name="sparkle" />{t('Repetir bienvenida', 'Replay welcome')}</button>
          <button className="btn" onClick={() => openLink('github')}><Icon name="star" />{t('Apoyar en GitHub', 'Support on GitHub')}</button>
          <button className="btn primary" onClick={() => openLink('discord')}><Icon name="discord" />{t('Únete al Discord', 'Join the Discord')}</button>
        </div>
      </div>
    </div>
  )
}

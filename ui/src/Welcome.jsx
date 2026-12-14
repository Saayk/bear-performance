// Bear Performance — by Bear Client · developed by Saayk · MIT License
// First run: welcome, personalization (profile + preferences) and a guided tour of the tabs.
import { useEffect, useLayoutEffect, useState } from 'react'
import { call } from './api.js'
import { Icon, Spinner, Switch, errorText, useApp } from './ui.jsx'

const PROFILES = [
  ['recommended', 'Recomendado', 'Recommended', 'Todo lo seguro y probado. Ideal para cualquier PC.', 'Everything safe and proven. Right for any PC.', 'bolt'],
  ['extreme', 'Extremo', 'Extreme', 'Lo recomendado más los ajustes avanzados. Máximos FPS; algo más de consumo.', 'Recommended plus the advanced tweaks. Maximum FPS; a little more power draw.', 'sparkle'],
  ['boost', 'Solo Game Boost', 'Game Boost only', 'No toca Windows: solo prepara el PC mientras juegas.', 'Leaves Windows alone: only gets the PC ready while you play.', 'gaming'],
  ['none', 'Ahora no', 'Not now', 'Lo eliges tú más tarde desde Optimizar.', 'Pick things yourself later from Optimize.', 'clock']
]

const TOUR = [
  ['overview', 'Resumen', 'Overview', 'Tu PC de un vistazo: cuánto está optimizado, CPU, GPU y RAM en vivo.', 'Your PC at a glance: how optimized it is, live CPU, GPU and RAM.'],
  ['optimize', 'Optimizar', 'Optimize', '33 optimizaciones de Windows. Cada una dice qué hace, si es avanzada y si necesita reiniciar.', '33 Windows optimizations. Each says what it does, whether it is advanced and if it needs a restart.'],
  ['gaming', 'Juegos', 'Games', 'Tus juegos se detectan solos. Pulsa «Jugar» y se abren en modo extremo con Game Boost al máximo; al cerrarlos todo vuelve a como estaba.', 'Your games are spotted by themselves. Press "Play" and they open in extreme mode with full Game Boost; when they close everything goes back.'],
  ['fps', 'FPS', 'FPS', 'Mide tus FPS y compáralos con y sin Bear Performance para ver la diferencia de verdad.', 'Measure your FPS and compare with and without Bear Performance to see the real difference.'],
  ['crosshair', 'Mira', 'Crosshair', '42 miras para poner en el centro exacto de la pantalla, encima de cualquier juego, con el color y tamaño que quieras.', '42 crosshairs to put in the exact centre of the screen, above any game, in the colour and size you want.'],
  ['cleaner', 'Limpieza', 'Cleanup', 'Libera espacio: temporales, volcados y caché de Windows Update.', 'Free up space: temp files, crash dumps and the Windows Update cache.'],
  ['restore', 'Restaurar', 'Restore', '¿Algo no te convence? Desde aquí deshaces cualquier cambio, uno o todos.', 'Not convinced by something? Undo any change here, one or all of them.'],
  ['settings', 'Ajustes', 'Settings', 'Idioma, transparencias, actualizaciones y los enlaces a Discord y GitHub.', 'Language, transparency, updates and the Discord and GitHub links.']
]

function Spotlight({ id }) {
  const [box, setBox] = useState(null)
  useLayoutEffect(() => {
    const place = () => {
      const el = document.querySelector(`.tab[data-tab="${id}"]`)
      if (el) { const r = el.getBoundingClientRect(); setBox({ x: r.left, y: r.top, w: r.width, h: r.height }) }
    }
    place()
    const late = setTimeout(place, 350)
    window.addEventListener('resize', place)
    return () => { clearTimeout(late); window.removeEventListener('resize', place) }
  }, [id])
  if (!box) return null
  return <div className="spot" style={{ left: box.x - 6, top: box.y - 6, width: box.w + 12, height: box.h + 12 }} />
}

export default function Welcome({ onClose }) {
  const { prefs, savePrefs, navigate } = useApp()
  const t = (es, en) => (prefs.language === 'en' ? en : es)
  const [step, setStep] = useState('hello') // hello → setup → apply → tour
  const [profile, setProfile] = useState('recommended')
  const [opts, setOpts] = useState({ boost: true, startup: true, autoUpdate: prefs.autoUpdate, transparency: prefs.transparency, motion: prefs.motion })
  const [result, setResult] = useState(null)
  const [stop, setStop] = useState(0)

  useEffect(() => { if (step === 'tour') navigate(TOUR[stop][0]) }, [step, stop, navigate])

  async function finish() {
    await savePrefs({ ...prefs, onboarded: true })
    navigate('overview')
    onClose()
  }

  async function start() {
    await savePrefs({ ...prefs, ...opts, boost: opts.boost || profile === 'boost' })
    if (profile === 'none' || profile === 'boost') { setStep('tour'); return }
    setStep('apply')
    try {
      const list = (await call('tweaks')).tweaks.filter((x) => x.state === 'off' && (profile === 'extreme' || x.recommended)).map((x) => x.id)
      const report = list.length ? await call('apply_tweaks', { ids: list }) : { applied: [], failed: [], reboot: 'none' }
      setResult(report === false ? { applied: [], failed: [], reboot: 'none' } : report)
    } catch (e) {
      setResult({ error: errorText(e, t) })
    }
  }

  if (step === 'tour') {
    const [id, es, en, des, den] = TOUR[stop]
    const last = stop === TOUR.length - 1
    return (
      <div className="tour" role="dialog" aria-label={t('Tour', 'Tour')}>
        <Spotlight id={id} />
        <div className="tour-card" key={id}>
          <div className="tour-head"><span className="tag">{stop + 1} / {TOUR.length}</span><button className="link" onClick={finish}>{t('Saltar tour', 'Skip tour')}</button></div>
          <h3>{t(es, en)}</h3>
          <p>{t(des, den)}</p>
          <div className="tour-dots">{TOUR.map((x, i) => <i key={x[0]} className={i === stop ? 'on' : ''} />)}</div>
          <div className="row" style={{ justifyContent: 'flex-end' }}>
            {stop > 0 && <button className="btn ghost" onClick={() => setStop(stop - 1)}>{t('Atrás', 'Back')}</button>}
            <button className="btn primary" onClick={() => (last ? finish() : setStop(stop + 1))}>{last ? t('¡A jugar!', "Let's play!") : t('Siguiente', 'Next')}</button>
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="welcome" role="dialog" aria-modal="true" aria-label={t('Bienvenida', 'Welcome')}>
      <div className="welcome-card" key={step}>
        {step === 'hello' && (
          <>
            <img className="welcome-logo" src="/logo.svg" alt="" />
            <h1 className="metal">{t('Bienvenido a Bear Performance', 'Welcome to Bear Performance')}</h1>
            <p className="sub">{t('by Bear Client · desarrollado por Saayk', 'by Bear Client · developed by Saayk')}</p>
            <p>{t('En un minuto dejamos tu PC listo para jugar. Todo lo que cambiemos se puede deshacer.', "In a minute we'll get your PC ready to play. Everything we change can be undone.")}</p>
            <div className="lang">
              {[['es', 'Español'], ['en', 'English']].map(([code, name]) => (
                <button key={code} className={'choice small' + (prefs.language === code ? ' on' : '')} onClick={() => savePrefs({ ...prefs, language: code })}>{name}</button>
              ))}
            </div>
            <div className="row" style={{ justifyContent: 'center', marginTop: 8 }}>
              <button className="btn ghost" onClick={finish}>{t('Saltar', 'Skip')}</button>
              <button className="btn primary big" onClick={() => setStep('setup')}>{t('Empezar', 'Get started')}<Icon name="arrow" /></button>
            </div>
          </>
        )}

        {step === 'setup' && (
          <>
            <h2>{t('¿Cómo quieres optimizar?', 'How do you want to optimize?')}</h2>
            <div className="choices">
              {PROFILES.map(([id, es, en, des, den, icon]) => (
                <button key={id} className={'choice' + (profile === id ? ' on' : '')} onClick={() => setProfile(id)}>
                  <Icon name={icon} />
                  <strong>{t(es, en)}</strong>
                  <span>{t(des, den)}</span>
                </button>
              ))}
            </div>
            <div className="welcome-opts">
              {[
                ['boost', 'Game Boost al abrir juegos', 'Game Boost when games open'],
                ['startup', 'Iniciar con Windows', 'Start with Windows'],
                ['autoUpdate', 'Actualizar automáticamente', 'Update automatically'],
                ...(prefs.effects ? [['transparency', 'Transparencias', 'Transparency']] : []),
                ['motion', 'Animaciones', 'Animations']
              ].map(([key, es, en]) => (
                <label key={key} className="opt">
                  <span>{t(es, en)}</span>
                  <Switch label={t(es, en)} checked={key === 'boost' ? opts.boost || profile === 'boost' : opts[key]} disabled={key === 'boost' && profile === 'boost'} onChange={(v) => setOpts({ ...opts, [key]: v })} />
                </label>
              ))}
            </div>
            <div className="row" style={{ justifyContent: 'space-between' }}>
              <button className="btn ghost" onClick={() => setStep('hello')}>{t('Atrás', 'Back')}</button>
              <button className="btn primary big" onClick={start}>{profile === 'recommended' || profile === 'extreme' ? t('Optimizar y continuar', 'Optimize and continue') : t('Continuar', 'Continue')}<Icon name="arrow" /></button>
            </div>
          </>
        )}

        {step === 'apply' && (
          <>
            {!result ? (
              <>
                <div className="welcome-spin"><Spinner /></div>
                <h2>{t('Optimizando tu PC…', 'Optimizing your PC…')}</h2>
                <p className="sub">{t('Guardamos cada valor anterior para poder deshacerlo.', 'Every previous value is saved so it can be undone.')}</p>
              </>
            ) : (
              <>
                <img className="welcome-logo small" src="/logo.svg" alt="" />
                <h2>{result.error ? t('No se pudo terminar', 'Could not finish') : t('¡Listo!', 'Done!')}</h2>
                {result.error ? <p className="sub">{result.error}</p> : (
                  <p className="sub">
                    {t(`${result.applied.length} optimizaciones aplicadas.`, `${result.applied.length} optimizations applied.`)}
                    {result.failed.length ? t(` ${result.failed.length} no se pudieron aplicar.`, ` ${result.failed.length} could not be applied.`) : ''}
                    {result.reboot === 'restart' ? t(' Reinicia el PC cuando puedas para que todo tenga efecto.', ' Restart the PC when you can for everything to take effect.') : result.reboot === 'relogin' ? t(' Cierra sesión y vuelve a entrar para terminar.', ' Sign out and back in to finish.') : ''}
                  </p>
                )}
                <div className="row" style={{ justifyContent: 'center' }}>
                  <button className="btn primary big" onClick={() => setStep('tour')}>{t('Ver el tour', 'Take the tour')}<Icon name="arrow" /></button>
                </div>
              </>
            )}
          </>
        )}
      </div>
    </div>
  )
}

// Bear Performance — by Bear Client · developed by Saayk · MIT License
// First run: welcome, personalization (profile + preferences) and a guided tour of the tabs.
import { useEffect, useLayoutEffect, useState } from 'react'
import { call } from './api.js'
import { Icon, Spinner, Switch, errorText, useApp } from './ui.jsx'

const PROFILES = [
  ['mypc', 'Perfil para mi PC', 'Profile for my PC', 'El perfil que mejor le sienta a tu hardware, según el análisis. Se explica todo y se puede deshacer.', 'The profile that best suits your hardware, based on the analysis. Everything is explained and can be undone.', 'profiles'],
  ['recommended', 'Recomendado', 'Recommended', 'Todo lo seguro y probado. Ideal para cualquier PC.', 'Everything safe and proven. Right for any PC.', 'bolt'],
  ['extreme', 'Extremo', 'Extreme', 'Lo recomendado más los ajustes avanzados. Máximos FPS; algo más de consumo.', 'Recommended plus the advanced tweaks. Maximum FPS; a little more power draw.', 'sparkle'],
  ['boost', 'Solo Game Boost', 'Game Boost only', 'No toca Windows: solo prepara el PC mientras juegas.', 'Leaves Windows alone: only gets the PC ready while you play.', 'gaming'],
  ['none', 'Ahora no', 'Not now', 'Lo eliges tú más tarde desde Optimizar.', 'Pick things yourself later from Optimize.', 'clock']
]

// [page, es title, en title, es text, en text, optional CSS selector to highlight]
const TOUR = [
  ['overview', 'Resumen y «Tu PC»', 'Overview and "Your PC"', 'Tu PC de un vistazo: qué tan optimizado está y CPU, GPU y RAM en vivo. Debajo está «Tu PC»: la memoria de Bear Performance con tu hardware, qué perfil te conviene y por qué.', 'Your PC at a glance: how optimized it is and live CPU, GPU and RAM. Below is "Your PC": Bear Performance\'s memory of your hardware, which profile suits it and why.'],
  ['profiles', 'Perfiles', 'Profiles', 'Perfiles generales y uno por juego (Fortnite, VALORANT, CS2, Apex…). Cada uno te explica, optimización por optimización, qué hace en tu PC, y se deshace con un clic. Los consejos de dentro del juego citan su fuente.', 'General profiles and one per game (Fortnite, VALORANT, CS2, Apex…). Each explains, optimization by optimization, what it does to your PC, and undoes in one click. In-game tips cite their source.'],
  ['optimize', 'Optimizar', 'Optimize', 'Todas las optimizaciones de Windows, cada una con «¿Qué hace exactamente?»: qué cambia, a quién ayuda y qué cuesta. Nada se aplica sin que lo elijas.', 'Every Windows optimization, each with "What exactly does it do?": what it changes, who it helps and what it costs. Nothing is applied unless you choose it.'],
  ['gaming', 'Juegos y Game Boost', 'Games and Game Boost', 'Añade juegos con un .exe, un acceso directo, su carpeta, arrastrándolos o eligiendo una app abierta. «Jugar» los abre con Game Boost; al cerrarlos todo vuelve a como estaba.', 'Add games with an .exe, a shortcut, its folder, by dragging or by picking an open app. "Play" opens them with Game Boost; when they close everything goes back.'],
  ['fps', 'FPS', 'FPS', 'Mide tus FPS y compáralos con y sin Bear Performance para ver la diferencia de verdad, sin fiarte de promesas.', 'Measure your FPS and compare with and without Bear Performance to see the real difference, not promises.'],
  ['crosshair', 'Mira', 'Crosshair', '42 miras para poner en el centro exacto de la pantalla, encima de cualquier juego.', '42 crosshairs to put at the exact centre of the screen, above any game.'],
  ['restore', 'Restaurar', 'Restore', '¿Algo no te convence? Desde aquí deshaces cualquier cambio, uno o todos.', 'Not convinced by something? Undo any change here, one or all of them.'],
  ['settings', 'Ajustes', 'Settings', 'Idioma, bandeja, prioridad de red por juego, actualizaciones y volver a analizar tu PC.', 'Language, tray, network priority per game, updates and re-analyzing your PC.'],
  ['overview', 'Apagar y cerrar', 'Turn off and quit', 'Este botón apaga Bear Performance cuando quieras: solo cerrar la app, apagar Game Boost y el inicio con Windows, o deshacer todo y salir. También puedes desinstalarlo desde Windows y te ofrece restaurar tu PC.', 'This button turns Bear Performance off whenever you want: just close the app, turn off Game Boost and start with Windows, or undo everything and quit. You can also uninstall it from Windows and it offers to restore your PC.', '.power']
]

function Spotlight({ id, selector }) {
  const [box, setBox] = useState(null)
  useLayoutEffect(() => {
    const place = () => {
      const el = document.querySelector(selector ?? `.tab[data-tab="${id}"]`)
      if (el) { const r = el.getBoundingClientRect(); setBox({ x: r.left, y: r.top, w: r.width, h: r.height }) }
    }
    place()
    const late = setTimeout(place, 350)
    window.addEventListener('resize', place)
    return () => { clearTimeout(late); window.removeEventListener('resize', place) }
  }, [id, selector])
  if (!box) return null
  return <div className="spot" style={{ left: box.x - 6, top: box.y - 6, width: box.w + 12, height: box.h + 12 }} />
}

export default function Welcome({ onClose }) {
  const { prefs, savePrefs, navigate } = useApp()
  const t = (es, en) => (prefs.language === 'en' ? en : es)
  const [step, setStep] = useState('hello') // hello → analyze → setup → apply → tour
  const [profile, setProfile] = useState('mypc')
  const [analysis, setAnalysis] = useState(null)
  const [analysisError, setAnalysisError] = useState('')
  const [opts, setOpts] = useState({ boost: true, startup: true, autoUpdate: prefs.autoUpdate, transparency: prefs.transparency, motion: prefs.motion })
  const [result, setResult] = useState(null)
  const [stop, setStop] = useState(0)

  useEffect(() => { if (step === 'tour') navigate(TOUR[stop][0]) }, [step, stop, navigate])

  useEffect(() => {
    if (step !== 'analyze' || analysis) return
    let alive = true
    call('analyze_pc').then((a) => { if (alive) setAnalysis(a) }).catch((e) => { if (alive) setAnalysisError(errorText(e, t)) })
    return () => { alive = false }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [step])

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
      if (profile === 'mypc') {
        const report = await call('apply_profile', { id: analysis?.profile ?? 'seguro', extra: [] })
        setResult(report === false ? { applied: [], failed: [], reboot: 'none' } : report)
        return
      }
      const list = (await call('tweaks')).tweaks.filter((x) => x.state === 'off' && (profile === 'extreme' || x.recommended)).map((x) => x.id)
      const report = list.length ? await call('apply_tweaks', { ids: list }) : { applied: [], failed: [], reboot: 'none' }
      setResult(report === false ? { applied: [], failed: [], reboot: 'none' } : report)
    } catch (e) {
      setResult({ error: errorText(e, t) })
    }
  }

  if (step === 'tour') {
    const [id, es, en, des, den, selector] = TOUR[stop]
    const last = stop === TOUR.length - 1
    return (
      <div className="tour" role="dialog" aria-label={t('Tour', 'Tour')}>
        <Spotlight id={id} selector={selector} />
        <div className="tour-card" key={stop}>
          <div className="tour-head"><span className="tag">{stop + 1} / {TOUR.length}</span><button className="link" onClick={finish}>{t('Saltar tour', 'Skip tour')}</button></div>
          <h3>{t(es, en)}</h3>
          <p>{t(des, den)}</p>
          <div className="tour-dots">{TOUR.map((x, i) => <i key={i} className={i === stop ? 'on' : ''} />)}</div>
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
              <button className="btn primary big" onClick={() => setStep('analyze')}>{t('Empezar', 'Get started')}<Icon name="arrow" /></button>
            </div>
          </>
        )}

        {step === 'analyze' && (
          <>
            {!analysis && !analysisError ? (
              <>
                <div className="welcome-spin"><Spinner /></div>
                <h2>{t('Analizando tu PC…', 'Analyzing your PC…')}</h2>
                <p className="sub">{t('Leemos procesador, gráfica, RAM, discos y red. No sale nada de tu PC.', 'We read processor, graphics, RAM, disks and network. Nothing leaves your PC.')}</p>
              </>
            ) : analysisError ? (
              <>
                <h2>{t('No pude analizar tu PC', 'I could not analyze your PC')}</h2>
                <p className="sub">{analysisError}</p>
                <div className="row" style={{ justifyContent: 'center' }}><button className="btn primary big" onClick={() => { setProfile('recommended'); setStep('setup') }}>{t('Continuar sin análisis', 'Continue without analysis')}<Icon name="arrow" /></button></div>
              </>
            ) : (
              <>
                <h2>{t('Así es tu PC', 'This is your PC')}</h2>
                <div className="specs">
                  {[
                    [t('Procesador', 'Processor'), `${analysis.specs.cpu || '—'} · ${analysis.specs.cores} ${t('hilos', 'threads')}`],
                    [t('Gráfica', 'Graphics'), analysis.specs.gpus.join(' + ') || '—'],
                    ['RAM', `${analysis.specs.ramGb} GB`],
                    [t('Almacenamiento', 'Storage'), [analysis.specs.ssd && 'SSD', analysis.specs.hdd && 'HDD'].filter(Boolean).join(' + ') || '—'],
                    [t('Tipo', 'Type'), analysis.specs.laptop ? t('Portátil', 'Laptop') : t('Sobremesa', 'Desktop')],
                    [t('Red', 'Network'), analysis.specs.wifiOnly ? 'Wi-Fi' : t('Cable / mixta', 'Cable / mixed')]
                  ].map(([k, v]) => <div key={k}><span>{k}</span><strong title={v}>{v}</strong></div>)}
                </div>
                <div className="notice ok" style={{ textAlign: 'left' }}>
                  <strong>{t('Te conviene el perfil «', 'The profile for you is "')}{{ seguro: 'Seguro', competitivo: 'Competitivo', maximo: 'Máximo', portatil: t('Portátil', 'Laptop') }[analysis.profile]}{t('».', '".')}</strong>
                </div>
                <ul className="reasons">{analysis.reasons.slice(0, 4).map((r, i) => <li key={i}>{t(r.es, r.en)}</li>)}</ul>
                <p className="sub">{t('Guardamos este análisis como la memoria de tu PC; si cambias de hardware te lo avisaremos.', 'We save this analysis as your PC\'s memory; if your hardware changes we will tell you.')}</p>
                <div className="row" style={{ justifyContent: 'space-between' }}>
                  <button className="btn ghost" onClick={() => setStep('hello')}>{t('Atrás', 'Back')}</button>
                  <button className="btn primary big" onClick={() => setStep('setup')}>{t('Continuar', 'Continue')}<Icon name="arrow" /></button>
                </div>
              </>
            )}
          </>
        )}

        {step === 'setup' && (
          <>
            <h2>{t('¿Cómo quieres optimizar?', 'How do you want to optimize?')}</h2>
            <div className="choices">
              {PROFILES.filter(([id]) => id !== 'mypc' || analysis).map(([id, es, en, des, den, icon]) => (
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
              <button className="btn ghost" onClick={() => setStep(analysis ? 'analyze' : 'hello')}>{t('Atrás', 'Back')}</button>
              <button className="btn primary big" onClick={start}>{profile === 'mypc' || profile === 'recommended' || profile === 'extreme' ? t('Optimizar y continuar', 'Optimize and continue') : t('Continuar', 'Continue')}<Icon name="arrow" /></button>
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

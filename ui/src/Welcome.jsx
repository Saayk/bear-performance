// Bear Performance — by Bear Client · developed by Saayk · MIT License
// First run: language, two choices and one button.
import { useState } from 'react'
import { call } from './api.js'
import { Icon, Spinner, Switch, errorText, failureText, rebootText, useApp } from './ui.jsx'

export default function Welcome({ onClose }) {
  const { prefs, savePrefs, navigate } = useApp()
  const t = (es, en) => (prefs.language === 'en' ? en : es)
  const [step, setStep] = useState('hello') // hello → apply → done
  const [opts, setOpts] = useState({ boost: true, startup: !!prefs.startup })
  const [result, setResult] = useState(null)

  async function enter(extra = {}) {
    await savePrefs({ ...prefs, ...extra, onboarded: true })
    navigate('overview')
    onClose()
  }

  async function start() {
    setStep('apply')
    await savePrefs({ ...prefs, ...opts })
    try {
      // The analysis only adds tips: not being able to read the hardware must not stop anything.
      await call('analyze_pc').catch(() => undefined)
      const { tweaks } = await call('tweaks')
      const ids = tweaks.filter((x) => x.state === 'off' && x.recommended).map((x) => x.id)
      const report = ids.length ? await call('apply_tweaks', { ids }) : { applied: [], failed: [], reboot: 'none' }
      setResult({ report, tweaks })
    } catch (e) {
      setResult({ error: errorText(e, t) })
    }
    setStep('done')
  }

  const report = result?.report
  return (
    <div className="welcome" role="dialog" aria-modal="true" aria-label={t('Bienvenida', 'Welcome')}>
      <div className="welcome-card" key={step}>
        {step === 'hello' && (
          <>
            <img className="welcome-logo" src="/logo.svg" alt="" />
            <h1 className="metal">Bear Performance</h1>
            <p>{t('Prepara Windows para jugar con los ajustes seguros para tu PC. Todo se puede deshacer.', 'Gets Windows ready to play with the settings that are safe for your PC. Everything can be undone.')}</p>
            <div className="lang">
              {[['es', 'Español'], ['en', 'English']].map(([code, name]) => (
                <button key={code} className={'choice small' + (prefs.language === code ? ' on' : '')} aria-pressed={prefs.language === code} onClick={() => savePrefs({ ...prefs, language: code })}>{name}</button>
              ))}
            </div>
            <div className="welcome-opts">
              {[
                ['boost', 'Activar Game Boost al abrir un juego', 'Turn on Game Boost when a game opens'],
                ['startup', 'Abrir con Windows', 'Open with Windows']
              ].map(([key, es, en]) => (
                <label key={key} className="opt"><span>{t(es, en)}</span><Switch label={t(es, en)} checked={opts[key]} onChange={(v) => setOpts({ ...opts, [key]: v })} /></label>
              ))}
            </div>
            <div className="row" style={{ justifyContent: 'center', marginTop: 8 }}>
              <button className="btn ghost" onClick={() => enter()}>{t('Ahora no', 'Not now')}</button>
              <button className="btn primary big" onClick={start}><Icon name="bolt" />{t('Optimizar mi PC', 'Optimize my PC')}</button>
            </div>
          </>
        )}

        {step === 'apply' && (
          <>
            <div className="welcome-spin"><Spinner /></div>
            <h2>{t('Preparando tu PC…', 'Getting your PC ready…')}</h2>
            <p className="sub">{t('Puede tardar un minuto. Se guarda cada valor anterior.', 'It can take a minute. Every previous value is saved.')}</p>
          </>
        )}

        {step === 'done' && (
          <>
            <h2>{result.error ? t('No se pudo terminar', 'Could not finish') : report === false ? t('No se cambió nada', 'Nothing was changed') : t('¡Listo!', 'Done!')}</h2>
            <p className="sub">{result.error ?? (report === false ? t('Puedes hacerlo cuando quieras desde Inicio.', 'You can do it whenever you want from Home.')
              : t(`${report.applied.length} ajustes aplicados.`, `${report.applied.length} settings applied.`) + rebootText(report.reboot, t))}</p>
            {report?.failed?.map((f) => <p className="sub" key={f.id}>{failureText(f, result.tweaks, prefs.language, t)}</p>)}
            <div className="row" style={{ justifyContent: 'center' }}>
              <button className="btn primary big" onClick={() => enter()}>{t('Entrar', 'Open')}<Icon name="arrow" /></button>
            </div>
          </>
        )}
      </div>
    </div>
  )
}

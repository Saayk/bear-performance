// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useEffect, useRef, useState } from 'react'
import { PageHead, Switch, useApp, useT } from '../ui.jsx'
import { COLORS, RETICLES, Reticle, fromPrefs } from '../Reticle.jsx'

const SLIDERS = [
  ['crosshairSize', 'Tamaño', 'Size', 6, 128, 'px'],
  ['crosshairThickness', 'Grosor', 'Thickness', 1, 8, 'px'],
  ['crosshairGap', 'Hueco central', 'Centre gap', 0, 24, 'px'],
  ['crosshairOpacity', 'Opacidad', 'Opacity', 20, 100, '%'],
  ['crosshairX', 'Mover horizontal', 'Move sideways', -60, 60, 'px'],
  ['crosshairY', 'Mover vertical', 'Move up/down', -60, 60, 'px']
]

export default function Crosshair() {
  const t = useT()
  const { prefs, savePrefs } = useApp()
  // Sliders change a local copy at once and save a moment after you stop moving them.
  const [draft, setDraft] = useState(prefs)
  const timer = useRef(0)
  useEffect(() => setDraft(prefs), [prefs])
  useEffect(() => () => clearTimeout(timer.current), [])
  const set = (patch, now = true) => {
    const next = { ...draft, ...patch }
    setDraft(next)
    clearTimeout(timer.current)
    timer.current = setTimeout(() => savePrefs(next), now ? 0 : 180)
  }
  const cfg = fromPrefs(draft)

  return (
    <div className="page">
      <PageHead title={t('Mira', 'Crosshair')} text={t('Una mira fija en el centro exacto de la pantalla, encima de todo. No toca el juego: es una capa de Windows, así que funciona en cualquier juego en ventana o pantalla completa sin bordes.', 'A crosshair fixed to the exact centre of the screen, above everything. It does not touch the game: it is a Windows layer, so it works with any game in windowed or borderless full screen.')} />

      <div className="cross-layout">
        <div className="card cross-preview-card">
          <div className="spread">
            <div>
              <h3>{t('Mostrar mira', 'Show crosshair')}</h3>
              <p className="sub">{draft.crosshair ? t('Activa: la ves encima de todo ahora mismo.', 'On: you can see it above everything right now.') : t('Apagada.', 'Off.')}</p>
            </div>
            <Switch label={t('Mostrar mira', 'Show crosshair')} checked={draft.crosshair} onChange={(v) => set({ crosshair: v })} />
          </div>
          <div className="cross-preview">
            <Reticle cfg={cfg} box={200} scale={1.2} />
          </div>
          <div className="settings-row">
            <div><strong>{t('Borde negro', 'Black outline')}</strong><span>{t('Se ve sobre fondos claros y oscuros.', 'Stays visible on light and dark backgrounds.')}</span></div>
            <Switch label={t('Borde negro', 'Black outline')} checked={draft.crosshairOutline} onChange={(v) => set({ crosshairOutline: v })} />
          </div>
          <div className="settings-row">
            <div><strong>{t('Solo en pantalla completa', 'Full screen only')}</strong><span>{t('Se oculta en el escritorio y en ventanas normales; aparece al jugar a pantalla completa.', 'Hides on the desktop and normal windows; shows when you play full screen.')}</span></div>
            <Switch label={t('Solo en pantalla completa', 'Full screen only')} checked={draft.crosshairFullscreenOnly} onChange={(v) => set({ crosshairFullscreenOnly: v })} />
          </div>
          <p className="sub cross-note">{t('En «pantalla completa exclusiva» Windows le da toda la pantalla al juego y nada puede dibujarse encima. Elige «ventana sin bordes» o «pantalla completa sin bordes» en los gráficos del juego.', 'In "exclusive full screen" Windows hands the whole screen to the game and nothing can be drawn over it. Pick "borderless window" or "borderless full screen" in the game\'s graphics settings.')}</p>
        </div>

        <div className="card">
          <h3>{t('Color', 'Colour')}</h3>
          <div className="swatches">
            {COLORS.map(([hex, es, en]) => (
              <button key={hex} className="swatch" style={{ '--c': hex }} aria-pressed={draft.crosshairColor === hex} title={t(es, en)} aria-label={t(es, en)} onClick={() => set({ crosshairColor: hex })} />
            ))}
            <label className="swatch custom" title={t('Color personalizado', 'Custom colour')}>
              <input type="color" value={draft.crosshairColor} onChange={(e) => set({ crosshairColor: e.target.value.toLowerCase() }, false)} />
            </label>
          </div>
          <div className="cross-sliders">
            {SLIDERS.map(([key, es, en, min, max, unit]) => (
              <label key={key} className="slider">
                <span>{t(es, en)}<b>{draft[key]}{unit}</b></span>
                <input type="range" min={min} max={max} value={draft[key]} onChange={(e) => set({ [key]: Number(e.target.value) }, false)} />
              </label>
            ))}
          </div>
          <button className="btn ghost" onClick={() => set({ crosshairX: 0, crosshairY: 0 })} disabled={!draft.crosshairX && !draft.crosshairY}>{t('Centrar de nuevo', 'Re-centre')}</button>
        </div>
      </div>

      <div className="card">
        <h3>{t(`Formas (${RETICLES.length})`, `Shapes (${RETICLES.length})`)}</h3>
        <div className="shapes">
          {RETICLES.map((r) => (
            <button key={r.id} className="shape" aria-pressed={draft.crosshairStyle === r.id} title={t(r.es, r.en)} onClick={() => set({ crosshairStyle: r.id })}>
              <Reticle cfg={{ ...cfg, style: r.id, size: 34, gap: Math.min(cfg.gap, 6), thickness: Math.min(cfg.thickness, 3), opacity: 100 }} box={56} />
              <span>{t(r.es, r.en)}</span>
            </button>
          ))}
        </div>
      </div>
    </div>
  )
}

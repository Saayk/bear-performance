// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useEffect, useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, bytes, date, errorText, pick, useApp, useCommand, useT, useToast } from '../ui.jsx'

export default function Cleaner() {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const scan = useCommand('clean_scan')
  const [chosen, setChosen] = useState(() => new Set())
  const [busy, setBusy] = useState(false)

  const categories = scan.data?.categories ?? []
  useEffect(() => {
    if (scan.data) setChosen(new Set(scan.data.categories.filter((c) => c.risk === 'safe' && c.bytes > 0).map((c) => c.id)))
  }, [scan.data])

  const total = categories.filter((c) => chosen.has(c.id)).reduce((a, c) => a + c.bytes, 0)
  const toggle = (id) => setChosen((s) => { const n = new Set(s); n.has(id) ? n.delete(id) : n.add(id); return n })

  async function clean() {
    setBusy(true)
    try {
      const result = await call('clean', { ids: [...chosen] })
      if (result === false) return
      toast(t(`Liberados ${bytes(result.freed)}.`, `${bytes(result.freed)} freed.`), 'ok')
      await scan.reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy(false) }
  }

  return (
    <div className="page">
      <PageHead title={t('Limpieza', 'Cleanup')} text={t('Borra temporales, cachés y restos que Windows y los programas no necesitan. Lo que esté en uso se salta.', 'Removes temp files, caches and leftovers Windows and programs no longer need. Anything in use is skipped.')}>
        <button className="btn ghost" disabled={scan.loading || busy} onClick={scan.reload}><Icon name="refresh" />{t('Volver a analizar', 'Scan again')}</button>
      </PageHead>

      <div className="card hero" style={{ gridTemplateColumns: '1fr auto' }}>
        <div>
          <span className="muted small">{t('Espacio que puedes recuperar', 'Space you can recover')}</span>
          <div style={{ fontSize: 40, fontWeight: 700, letterSpacing: -1 }}>{scan.loading && !scan.data ? '…' : bytes(total)}</div>
          <p className="sub">{t(`${chosen.size} categorías seleccionadas`, `${chosen.size} categories selected`)}</p>
        </div>
        <button className="btn primary big" disabled={busy || scan.loading || !chosen.size} onClick={clean}>{busy ? <Spinner /> : <Icon name="cleaner" />}{t('Limpiar ahora', 'Clean now')}</button>
      </div>

      <div className="card">
        {scan.loading && !scan.data ? <div className="skeleton" style={{ height: 240 }} /> : (
          <div className="list">
            {categories.map((c) => (
              <label className="list-row" key={c.id} style={{ cursor: 'pointer' }}>
                <input type="checkbox" className="check" checked={chosen.has(c.id)} onChange={() => toggle(c.id)} />
                <div className="grow">
                  <strong>{pick(prefs.language, [c.es[0], c.en[0]])} {c.risk === 'advanced' && <span className="pill warn" style={{ marginLeft: 6 }}>{t('Avanzado', 'Advanced')}</span>}</strong>
                  <span>{pick(prefs.language, [c.es[1], c.en[1]])}</span>
                </div>
                <span className="mono" style={{ minWidth: 90, textAlign: 'right' }}>{bytes(c.bytes)}</span>
              </label>
            ))}
          </div>
        )}
      </div>

      {scan.data?.history?.length > 0 && (
        <div className="card">
          <h3 style={{ marginBottom: 10 }}>{t('Historial', 'History')}</h3>
          <div className="list">
            {scan.data.history.map((h) => (
              <div className="list-row" key={h.id}>
                <div className="grow"><strong>{date(h.created, prefs.language)}</strong><span>{h.automatic ? t('Automática', 'Automatic') : t('Manual', 'Manual')} · {h.categories.length} {t('categorías', 'categories')}</span></div>
                <span className="mono">{bytes(h.bytes)}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  )
}

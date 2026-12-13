// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, bytes, errorText, useCommand, useT, useToast } from '../ui.jsx'

export default function Memory() {
  const t = useT()
  const toast = useToast()
  const { data, loading, reload } = useCommand('memory')
  const [busy, setBusy] = useState(false)

  async function purge() {
    setBusy(true)
    try {
      const r = await call('purge_standby')
      toast(r.status === 0 ? t(`Memoria en espera vaciada: ${bytes(r.freed)} más libres.`, `Standby memory purged: ${bytes(r.freed)} more free.`) : t('Windows no dejó vaciar la memoria (¿administrador?).', 'Windows refused to purge memory (administrator?).'), r.status === 0 ? 'ok' : 'bad')
      await reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy(false) }
  }

  const total = data?.total ?? 0
  const used = data ? Math.max(0, total - data.free - data.standby - data.modified) : 0
  const w = (n) => (total ? (100 * n) / total : 0) + '%'

  return (
    <div className="page">
      <PageHead title={t('Memoria', 'Memory')} text={t('Windows guarda en «memoria en espera» archivos que ya no usa por si los vuelve a necesitar. En juegos largos puede dejar poca RAM libre y provocar tirones.', 'Windows keeps files it no longer uses in "standby memory" in case it needs them again. In long sessions that can leave little free RAM and cause stutter.')}>
        <button className="btn ghost" onClick={reload}><Icon name="refresh" />{t('Actualizar', 'Refresh')}</button>
      </PageHead>
      <div className="card">
        {loading && !data ? <div className="skeleton" style={{ height: 90 }} /> : !data ? (
          <div className="notice warn">{t('Leer las listas de memoria necesita permisos de administrador.', 'Reading the memory lists needs administrator rights.')}</div>
        ) : (
          <>
            <div className="mem-stack" aria-hidden="true">
              <i style={{ width: w(used), background: '#5868d6' }} />
              <i style={{ width: w(data.modified), background: '#f2c26b' }} />
              <i style={{ width: w(data.standby), background: '#4fb5cb' }} />
              <i style={{ width: w(data.free), background: '#a8efde' }} />
            </div>
            <div className="legend" style={{ marginTop: 12 }}>
              <span><b style={{ background: '#5868d6' }} />{t('En uso', 'In use')} {bytes(used)}</span>
              <span><b style={{ background: '#f2c26b' }} />{t('Modificada', 'Modified')} {bytes(data.modified)}</span>
              <span><b style={{ background: '#4fb5cb' }} />{t('En espera', 'Standby')} {bytes(data.standby)}</span>
              <span><b style={{ background: '#a8efde' }} />{t('Libre', 'Free')} {bytes(data.free)}</span>
            </div>
          </>
        )}
      </div>
      <div className="card spread">
        <div>
          <h3>{t('Vaciar memoria en espera', 'Purge standby memory')}</h3>
          <p className="sub">{t('Lo mismo que ISLC o RAMMap. Es seguro: Windows vuelve a leer del disco lo que necesite. Game Boost puede hacerlo solo durante las partidas.', 'Same as ISLC or RAMMap. It is safe: Windows reads back from disk whatever it needs. Game Boost can do it on its own during matches.')}</p>
        </div>
        <button className="btn primary" disabled={busy || !data} onClick={purge}>{busy ? <Spinner /> : <Icon name="memory" />}{t('Vaciar ahora', 'Purge now')}</button>
      </div>
    </div>
  )
}

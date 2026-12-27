// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, errorText, useApp, useCommand, useT, useToast } from '../ui.jsx'

export default function Network() {
  const t = useT()
  const toast = useToast()
  const { savePrefs } = useApp()
  const gateway = useCommand('gateway')
  const [bench, setBench] = useState()
  const [busy, setBusy] = useState('')

  const latency = gateway.data?.latency ?? []
  const lost = gateway.data ? gateway.data.sent - latency.length : 0
  const avg = latency.length ? latency.reduce((a, b) => a + b, 0) / latency.length : null
  const jitter = latency.length > 1 ? latency.slice(1).reduce((a, v, i) => a + Math.abs(v - latency[i]), 0) / (latency.length - 1) : null

  async function runBench() {
    setBusy('bench')
    try { setBench(await call('dns_benchmark')) } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  async function use(id) {
    setBusy(id)
    try {
      const ok = await call('dns_apply', { id })
      if (ok !== false) toast(t('DNS cambiados. Puedes volver a los anteriores desde Restaurar.', 'DNS changed. You can go back from Restore.'), 'ok')
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  async function repair() {
    setBusy('repair')
    try {
      const r = await call('repair_network')
      if (r === false) return
      savePrefs(r.prefs)
      if (r.failed.length) toast(t(`${r.failed.length} cambios de red no se pudieron deshacer. Míralos en Restaurar.`, `${r.failed.length} network changes could not be undone. See them in Restore.`), 'bad')
      else toast(r.restored ? t('Red como estaba antes. Reinicia el PC para terminar.', 'Network back to how it was. Restart the PC to finish.') : t('Bear Performance no tenía cambios de red. Caché de DNS vaciada.', 'Bear Performance had no network changes. DNS cache cleared.'), 'ok')
      setBench(undefined)
      gateway.reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  const rows = bench?.rows ?? []
  const worst = Math.max(1, ...rows.map((r) => r.median ?? 0))

  return (
    <div className="page">
      <PageHead title="Internet" />

      <div className="card spread">
        <div>
          <h3>{t('¿Te va mal el internet?', 'Internet not working well?')}</h3>
          <p className="sub">{t('Deshace todo lo que Bear Performance cambió en tu red y vacía la caché de DNS.', 'Undoes everything Bear Performance changed in your network and clears the DNS cache.')}</p>
        </div>
        <button className="btn" disabled={!!busy} onClick={repair}>{busy === 'repair' ? <Spinner /> : <Icon name="undo" />}{t('Reparar internet', 'Repair internet')}</button>
      </div>

      <div className="grid four">
        <div className="card metric"><span className="label">{t('Router', 'Router')}</span><div className="num" style={{ fontSize: 20 }}>{gateway.loading ? '…' : gateway.data?.gateway ?? '—'}</div></div>
        <div className="card metric"><span className="label">{t('Latencia media', 'Average latency')}</span><div className="num">{avg == null ? '—' : avg.toFixed(1)}<small>ms</small></div></div>
        <div className="card metric"><span className="label">Jitter</span><div className="num">{jitter == null ? '—' : jitter.toFixed(1)}<small>ms</small></div></div>
        <div className="card metric"><span className="label">{t('Paquetes perdidos', 'Packet loss')}</span><div className="num">{gateway.data ? lost : '—'}<small>/ {gateway.data?.sent ?? 8}</small></div></div>
      </div>

      <div className="card">
        <div className="card-head">
          <div>
            <h3>{t('DNS más rápido', 'Fastest DNS')}</h3>
            <p className="sub">{t('Abre antes las webs y los launchers. No cambia el ping dentro de la partida.', 'Sites and launchers open sooner. It does not change in-match ping.')}</p>
          </div>
          <div className="row">
            <button className="btn ghost" onClick={gateway.reload}><Icon name="refresh" />{t('Medir router', 'Test router')}</button>
            <button className="btn primary" disabled={!!busy} onClick={runBench}>{busy === 'bench' ? <Spinner /> : <Icon name="network" />}{bench ? t('Repetir prueba', 'Run again') : t('Probar DNS', 'Test DNS')}</button>
          </div>
        </div>
        {busy === 'bench' && !bench && <div className="skeleton" style={{ height: 160 }} />}
        {!bench && busy !== 'bench' && <div className="empty">{t('La prueba tarda unos 20 segundos.', 'The test takes about 20 seconds.')}</div>}
        {rows.map((r) => (
          <div className="dns-row" key={r.id}>
            <div><strong>{r.id === 'current' ? t('Tus DNS actuales', 'Your current DNS') : r.name}</strong><div className="muted small mono">{r.servers.join(', ')}</div></div>
            <div className="bar"><i style={{ width: r.median == null ? 0 : Math.max(4, (100 * r.median) / worst) + '%' }} /></div>
            <div className="mono" style={{ textAlign: 'right' }}>{r.median == null ? '—' : r.median.toFixed(1) + ' ms'}</div>
            <div className="row" style={{ justifyContent: 'flex-end' }}>
              {r.id === bench.best && <span className="pill grad">{t('Mejor', 'Best')}</span>}
              {r.id !== 'current' && <button className="btn" disabled={!!busy} onClick={() => use(r.id)}>{busy === r.id ? <Spinner /> : t('Usar', 'Use')}</button>}
            </div>
          </div>
        ))}
        {bench?.adapters?.length > 0 && <p className="muted small" style={{ marginTop: 12 }}>{t('Se cambia en: ', 'Applies to: ')}{bench.adapters.map((a) => a.name).join(', ')}</p>}
      </div>
    </div>
  )
}

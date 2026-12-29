// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, bytes, errorText, useCommand, useT, useToast } from '../ui.jsx'

const list = (v) => (Array.isArray(v) ? v : v ? [v] : [])

export default function System() {
  const t = useT()
  const toast = useToast()
  const hw = useCommand('hardware')
  const issues = useCommand('device_issues')
  const mine = useCommand('pc_profile').data
  const [drivers, setDrivers] = useState()
  const [busy, setBusy] = useState('')

  const h = hw.data
  const os = list(h?.system)[0]
  const board = list(h?.boards)[0]
  const bios = list(h?.bios)[0]
  const sticks = list(h?.memory)

  async function loadDrivers() {
    setBusy('drivers')
    try { setDrivers(list(await call('drivers'))) } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }
  async function exportReport() {
    setBusy('export')
    try { if (await call('export_report')) toast(t('Informe guardado.', 'Report saved.'), 'ok') } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  const problems = list(issues.data)
  return (
    <div className="page">
      <PageHead>
        <button className="btn" disabled={!!busy} onClick={exportReport}>{busy === 'export' ? <Spinner /> : <Icon name="download" />}{t('Exportar informe', 'Export report')}</button>
      </PageHead>

      {hw.loading && !h ? <div className="card"><div className="skeleton" style={{ height: 220 }} /></div> : (
        <div className="grid two">
          <div className="card">
            <h3 style={{ marginBottom: 14 }}>{t('Equipo', 'Computer')}</h3>
            <dl className="kv">
              <dt>{t('Procesador', 'Processor')}</dt><dd>{h?.cpuModel ?? '—'}{h?.cores ? ` · ${h.cores} ${t('hilos', 'threads')}` : ''}</dd>
              <dt>RAM</dt><dd>{bytes(h?.ramBytes)}{sticks.length ? ` · ${sticks.length} × ${bytes(sticks[0].Capacity, 0)}${sticks[0].ConfiguredClockSpeed ? ' @ ' + sticks[0].ConfiguredClockSpeed + ' MT/s' : ''}` : ''}</dd>
              <dt>{t('Gráficas', 'Graphics')}</dt><dd>{list(h?.gpus).map((g) => g.Name).join(' · ') || '—'}</dd>
              <dt>{t('Placa base', 'Motherboard')}</dt><dd>{board ? `${board.Manufacturer} ${board.Product}` : '—'}</dd>
              <dt>BIOS</dt><dd>{bios ? `${bios.Manufacturer} ${bios.SMBIOSBIOSVersion}` : '—'}</dd>
              <dt>Windows</dt><dd>{os ? `${os.Caption} (${os.Version})` : '—'}</dd>
            </dl>
          </div>
          <div className="card">
            <h3 style={{ marginBottom: 14 }}>{t('Almacenamiento y red', 'Storage and network')}</h3>
            <div className="list">
              {list(h?.volumes).map((v) => (
                <div className="list-row" key={v.DeviceID}>
                  <div className="grow"><strong>{v.DeviceID}</strong><span>{t(`${bytes(v.FreeSpace)} libres de ${bytes(v.Size)}`, `${bytes(v.FreeSpace)} free of ${bytes(v.Size)}`)}</span></div>
                  <div className="bar" style={{ width: 140 }}><i style={{ width: (v.Size ? 100 * (1 - v.FreeSpace / v.Size) : 0) + '%' }} /></div>
                </div>
              ))}
              {list(h?.disks).map((d) => (
                <div className="list-row" key={d.FriendlyName}>
                  <div className="grow"><strong>{d.FriendlyName}</strong><span>{d.MediaType} · {bytes(d.Size)}</span></div>
                  <span className={'pill ' + (d.HealthStatus === 'Healthy' ? 'ok' : 'warn')}>{d.HealthStatus === 'Healthy' ? t('Sano', 'Healthy') : d.HealthStatus}</span>
                </div>
              ))}
              {list(h?.adapters).filter((a) => a.Status === 'Up').map((a) => (
                <div className="list-row" key={a.Name}>
                  <div className="grow"><strong>{a.Name}</strong><span>{a.InterfaceDescription}</span></div>
                  <span className="pill info">{a.LinkSpeed}</span>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      <div className="card">
        <div className="card-head">
          <h3>{t('Dispositivos con problemas', 'Devices with problems')}</h3>
          {problems.length === 0 && !issues.loading && <span className="pill ok">{t('Todo correcto', 'All good')}</span>}
        </div>
        {issues.loading ? <div className="skeleton" style={{ height: 40 }} /> : problems.length === 0 ? <p className="sub">{t('Windows no informa de ningún dispositivo con errores.', 'Windows reports no devices with errors.')}</p> : (
          <div className="list">
            {problems.map((d, i) => (
              <div className="list-row" key={i}><div className="grow"><strong>{d.Name}</strong><span>{d.PNPClass} · {t('código de error', 'error code')} {d.ConfigManagerErrorCode}</span></div></div>
            ))}
          </div>
        )}
      </div>

      <div className="card">
        <div className="card-head">
          <h3>{t('Drivers', 'Drivers')}</h3>
          {!drivers && <button className="btn" disabled={!!busy} onClick={loadDrivers}>{busy === 'drivers' ? <Spinner /> : <Icon name="search" />}{t('Ver drivers', 'Show drivers')}</button>}
        </div>
        {drivers && (
          <div className="table-wrap">
            <table>
              <thead><tr><th>{t('Dispositivo', 'Device')}</th><th>{t('Fabricante', 'Provider')}</th><th>{t('Versión', 'Version')}</th></tr></thead>
              <tbody>{drivers.filter((d) => d.DeviceName).map((d, i) => <tr key={i}><td>{d.DeviceName}</td><td className="muted">{d.DriverProviderName}</td><td className="mono">{d.DriverVersion}</td></tr>)}</tbody>
            </table>
          </div>
        )}
      </div>

      {mine?.reasons?.length > 0 && (
        <div className="card mypc">
          <h3>{t('Consejos para tu PC', 'Tips for your PC')}</h3>
          {mine.changed && <div className="notice warn" style={{ margin: '8px 0' }}>{t('Tu hardware cambió desde el último análisis. Vuelve a analizarlo en Ajustes.', 'Your hardware changed since the last analysis. Analyze it again in Settings.')}</div>}
          <ul className="reasons">{mine.reasons.slice(0, 3).map((r, i) => <li key={i}>{t(r.es, r.en)}</li>)}</ul>
        </div>
      )}
    </div>
  )
}

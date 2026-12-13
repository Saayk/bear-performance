// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useState } from 'react'
import { call } from '../api.js'
import { PageHead, Switch, errorText, useCommand, useT, useToast } from '../ui.jsx'

export default function Startup() {
  const t = useT()
  const toast = useToast()
  const { data, setData, loading } = useCommand('startup_list')
  const [busy, setBusy] = useState('')

  async function toggle(row, enabled) {
    setBusy(row.id)
    try { setData(await call('startup_toggle', { id: row.id, enabled })) } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  const on = data?.filter((r) => r.enabled).length ?? 0
  return (
    <div className="page">
      <PageHead title={t('Inicio de Windows', 'Startup apps')} text={t('Programas que arrancan al encender y consumen RAM y CPU desde el primer minuto. Es el mismo interruptor del Administrador de tareas: puedes reactivarlos desde allí también.', 'Programs that start with Windows and use RAM and CPU from boot. Same switch as Task Manager: you can turn them back on there too.')} />
      <div className="card">
        <div className="card-head"><h3>{t(`${on} de ${data?.length ?? 0} activas`, `${on} of ${data?.length ?? 0} enabled`)}</h3></div>
        {loading && !data ? <div className="skeleton" style={{ height: 160 }} /> : !data?.length ? <div className="empty">{t('No hay apps de inicio.', 'No startup apps.')}</div> : (
          <div className="list">
            {data.map((r) => (
              <div className="list-row" key={r.id}>
                <div className="grow"><strong>{r.name}</strong><span className="mono" title={r.command}>{r.command}</span></div>
                <span className="pill">{r.scope.includes('folder') ? t('Carpeta Inicio', 'Startup folder') : r.scope.startsWith('HKCU') ? t('Tu usuario', 'Your user') : t('Todos los usuarios', 'All users')}</span>
                <Switch label={r.name} checked={r.enabled} disabled={busy === r.id} onChange={(v) => toggle(r, v)} />
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  )
}

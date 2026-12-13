// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useMemo, useState } from 'react'
import { Icon, PageHead, bytes, useCommand, useT } from '../ui.jsx'

const PRIORITY = { 4: ['Baja', 'Low'], 6: ['Inferior a lo normal', 'Below normal'], 8: ['Normal', 'Normal'], 10: ['Superior a lo normal', 'Above normal'], 13: ['Alta', 'High'], 24: ['Tiempo real', 'Realtime'] }

export default function Processes() {
  const t = useT()
  const { data, loading, reload } = useCommand('processes')
  const [query, setQuery] = useState('')
  const [sort, setSort] = useState('Cpu')

  const rows = useMemo(() => {
    const q = query.trim().toLowerCase()
    return (data ?? [])
      .filter((r) => !q || String(r.Name).toLowerCase().includes(q))
      .sort((a, b) => (sort === 'Name' ? String(a.Name).localeCompare(String(b.Name)) : (Number(b[sort]) || 0) - (Number(a[sort]) || 0)))
      .slice(0, 300)
  }, [data, query, sort])

  const head = (key, es, en, num) => (
    <th className={'sort' + (num ? ' num' : '')} onClick={() => setSort(key)} aria-sort={sort === key ? 'descending' : undefined}>{t(es, en)}{sort === key ? ' ↓' : ''}</th>
  )

  return (
    <div className="page">
      <PageHead title={t('Procesos', 'Processes')} text={t('Lo que se está ejecutando ahora, ordenado por consumo.', 'What is running right now, sorted by usage.')}>
        <input type="search" placeholder={t('Buscar…', 'Search…')} value={query} onChange={(e) => setQuery(e.target.value)} />
        <button className="btn ghost" disabled={loading} onClick={reload}><Icon name="refresh" />{t('Actualizar', 'Refresh')}</button>
      </PageHead>
      <div className="card">
        {loading && !data ? <div className="skeleton" style={{ height: 300 }} /> : (
          <div className="table-wrap">
            <table>
              <thead><tr>{head('Name', 'Nombre', 'Name')}{head('ProcessId', 'PID', 'PID', true)}{head('Cpu', 'CPU', 'CPU', true)}{head('WorkingSetSize', 'Memoria', 'Memory', true)}<th>{t('Prioridad', 'Priority')}</th></tr></thead>
              <tbody>
                {rows.map((r) => (
                  <tr key={r.ProcessId}>
                    <td title={r.ExecutablePath ?? ''}>{r.Name}</td>
                    <td className="num mono">{r.ProcessId}</td>
                    <td className="num">{r.Cpu == null ? '—' : r.Cpu.toFixed(1) + '%'}</td>
                    <td className="num">{bytes(r.WorkingSetSize)}</td>
                    <td className="muted">{PRIORITY[r.Priority] ? t(...PRIORITY[r.Priority]) : r.Priority ?? '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  )
}

// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, date, errorText, pick, useApp, useCommand, useT, useToast } from '../ui.jsx'

export default function Restore() {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const { data, loading, reload } = useCommand('tweaks')
  const [busy, setBusy] = useState('')

  const name = (id) => {
    if (id === 'dns') return t('DNS personalizados', 'Custom DNS')
    if (id.startsWith('game:')) return t('Juego: ', 'Game: ') + id.slice(5).split('\\').pop()
    const tw = data?.tweaks.find((x) => x.id === id)
    return tw ? pick(prefs.language, [tw.es[0], tw.en[0]]) : id
  }

  async function restore(id) {
    setBusy(id)
    try {
      const ok = id.startsWith('game:') ? await call('restore_game', { path: id.slice(5) }) : await call('restore_tweak', { id })
      if (ok !== false) toast(t('Valores anteriores restaurados.', 'Previous values restored.'), 'ok')
      await reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  async function restoreAll() {
    setBusy('all')
    try {
      const r = await call('restore_all')
      if (r !== false) toast(r.failed.length ? t(`${r.failed.length} cambios no se pudieron deshacer.`, `${r.failed.length} changes could not be undone.`) : t('Todo vuelve a estar como antes de Bear Performance.', 'Everything is back to how it was before Bear Performance.'), r.failed.length ? 'bad' : 'ok')
      await reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  const changes = data?.changes ?? []
  return (
    <div className="page">
      <PageHead title={t('Restauración', 'Restore')} text={t('Cada cambio guarda el valor exacto que había antes. Deshazlo uno a uno o todos a la vez.', 'Every change keeps the exact value that was there before. Undo them one by one or all at once.')}>
        <button className="btn danger" disabled={!!busy || !changes.length} onClick={restoreAll}>{busy === 'all' ? <Spinner /> : <Icon name="undo" />}{t('Deshacer todo', 'Undo everything')}</button>
      </PageHead>
      <div className="card">
        {loading && !data ? <div className="skeleton" style={{ height: 160 }} /> : !changes.length ? <div className="empty">{t('No hay cambios hechos por Bear Performance.', 'No changes made by Bear Performance.')}</div> : (
          <div className="list">
            {changes.map((c) => (
              <div className="list-row" key={c.id}>
                <span className="dot on" />
                <div className="grow"><strong>{name(c.id)}</strong><span>{date(c.applied_at, prefs.language)} · {t(`${c.count} valores guardados`, `${c.count} values saved`)}</span></div>
                <button className="btn" disabled={!!busy} onClick={() => restore(c.id)}>{busy === c.id ? <Spinner /> : <Icon name="undo" />}{t('Restaurar', 'Restore')}</button>
              </div>
            ))}
          </div>
        )}
      </div>
      <div className="notice">{t('Consejo: en Ajustes puedes pedir un punto de restauración de Windows antes de cada optimización, como red de seguridad extra.', 'Tip: in Settings you can ask for a Windows restore point before each optimization, as an extra safety net.')}</div>
    </div>
  )
}

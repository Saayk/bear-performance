// Bear Performance — by Bear Client · developed by Saayk · MIT License
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, changeName, date, errorText, failureText, useApp, useCommand, useT, useToast } from '../ui.jsx'

export default function Restore() {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const { data, loading, reload } = useCommand('tweaks')
  const [busy, setBusy] = useState('')

  const name = (id) => changeName(id, data?.tweaks, prefs.language, t) || id

  async function restore(id) {
    setBusy(id)
    try {
      const ok = id.startsWith('game:') ? await call('restore_game', { path: id.slice(5) }) : id.startsWith('cfg:') ? await call('restore_game_settings', { id: id.slice(4) }) : id === 'cpu:mode' ? await call('cpu_restore') : await call('restore_tweak', { id })
      if (ok !== false) toast(t('Valores anteriores restaurados.', 'Previous values restored.'), 'ok')
      await reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  async function restoreAll() {
    setBusy('all')
    try {
      const r = await call('restore_all')
      if (r !== false) toast(r.failed.length ? t(`${r.failed.length} cambios no se pudieron deshacer.`, `${r.failed.length} changes could not be undone.`) : t('Todo vuelve a estar como antes de Bear Performance.', 'Everything is back to how it was before Bear Performance.'), r.failed.length ? 'bad' : 'ok')
      if (r !== false) r.failed.forEach((f) => toast(failureText(f, data?.tweaks, prefs.language, t), 'bad'))
      await reload()
    } catch (e) { toast(errorText(e, t), 'bad') } finally { setBusy('') }
  }

  const changes = data?.changes ?? []
  return (
    <div className="page">
      <PageHead>
        <button className="btn danger" disabled={!!busy || !changes.length} onClick={restoreAll}>{busy === 'all' ? <Spinner /> : <Icon name="undo" />}{t('Deshacer todo', 'Undo everything')}</button>
      </PageHead>
      <div className="card">
        {loading && !data ? <div className="skeleton" style={{ height: 160 }} /> : !changes.length ? <div className="empty">{t('Bear Performance no ha cambiado nada todavía.', 'Bear Performance has not changed anything yet.')}</div> : (
          <div className="list">
            {changes.map((c) => (
              <div className="list-row" key={c.id}>
                <span className="dot on" />
                <div className="grow"><strong>{name(c.id)}</strong><span>{date(c.applied_at, prefs.language)} · {t(c.count === 1 ? '1 valor guardado' : `${c.count} valores guardados`, c.count === 1 ? '1 value saved' : `${c.count} values saved`)}</span></div>
                <button className="btn" disabled={!!busy} onClick={() => restore(c.id)}>{busy === c.id ? <Spinner /> : <Icon name="undo" />}{t('Restaurar', 'Restore')}</button>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  )
}

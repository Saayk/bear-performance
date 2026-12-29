// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Apps that come with Windows: choose which to remove and bring them back.
import { useState } from 'react'
import { call } from '../api.js'
import { Icon, PageHead, Spinner, errorText, pick, useAction, useApp, useCommand, useT, useToast } from '../ui.jsx'

export default function Apps() {
  const t = useT()
  const toast = useToast()
  const { prefs } = useApp()
  const { data, setData, error, reload } = useCommand('builtin_apps')
  const [chosen, setChosen] = useState(() => new Set())
  const [busy, run] = useAction()
  const say = (pair) => pick(prefs.language, pair)
  const flip = (id) => setChosen((s) => { const n = new Set(s); n.has(id) ? n.delete(id) : n.add(id); return n })

  const remove = () => run('remove', async () => {
    const all = data.installed
    const r = await call('remove_apps', { ids: [...chosen] })
    if (r === false) return
    setData(r)
    r.failed.forEach((f) => toast(`${say(all.find((a) => a.id === f.id)?.name)}: ${errorText(f.error, t)}`, 'bad'))
    const n = chosen.size - r.failed.length
    if (n) toast(n === 1 ? t('1 app quitada.', '1 app removed.') : t(`${n} apps quitadas.`, `${n} apps removed.`), 'ok')
    setChosen(new Set())
  })
  const back = (a) => run(a.id, async () => {
    const here = await call('bring_back_app', { id: a.id })
    toast(here ? t(`${say(a.name)} vuelve a estar instalada.`, `${say(a.name)} is installed again.`) : t('Se abrió la Microsoft Store: pulsa «Obtener» allí.', 'The Microsoft Store opened: press "Get" there.'), here ? 'ok' : 'info')
    if (here) await reload()
  })

  return (
    <div className="page">
      <PageHead />
      {error && <div className="notice warn">{errorText(error, t)}</div>}
      <div className="card">
        <h3>{t('Instaladas', 'Installed')}</h3>
        <p className="sub">{t('Marca solo las que no uses. No hay ninguna obligatoria.', 'Tick only the ones you do not use. None is required.')}</p>
        {!data && !error ? <div className="skeleton" style={{ height: 240, marginTop: 12 }} />
          : data && !data.installed.length ? <div className="empty">{t('Tu Windows ya está limpio: no queda ninguna app de fábrica de la lista.', 'Your Windows is already clean: none of the listed built-in apps is left.')}</div>
            : <div className="pick-list">{data?.installed.map((a) => (
              <label key={a.id} className={'pick' + (chosen.has(a.id) ? ' on' : '')}>
                <input type="checkbox" className="check" checked={chosen.has(a.id)} onChange={() => flip(a.id)} />
                <span><strong>{say(a.name)}</strong>{say(a.what)}</span>
              </label>
            ))}</div>}
      </div>
      {data?.removed.length > 0 && (
        <div className="card">
          <h3>{t('Quitadas por ti', 'Removed by you')}</h3>
          <div className="list">{data.removed.map((a) => (
            <div className="list-row" key={a.id}>
              <div className="grow"><strong>{say(a.name)}</strong><span>{say(a.what)}</span></div>
              <button className="btn" disabled={!!busy} onClick={() => back(a)}>{busy === a.id ? <Spinner /> : <Icon name="download" />}{t('Volver a instalar', 'Install again')}</button>
            </div>
          ))}</div>
        </div>
      )}
      {chosen.size > 0 && (
        <div className="actionbar">
          <span className="count">{chosen.size === 1 ? t('1 marcada', '1 ticked') : t(`${chosen.size} marcadas`, `${chosen.size} ticked`)}</span>
          <button className="btn ghost" onClick={() => setChosen(new Set())}>{t('Quitar marcas', 'Clear')}</button>
          <button className="btn go" disabled={!!busy} onClick={remove}>{busy === 'remove' ? <Spinner /> : <Icon name="trash" />}{busy === 'remove' ? t('Quitando…', 'Removing…') : t('Quitar del PC', 'Remove from the PC')}</button>
        </div>
      )}
    </div>
  )
}
